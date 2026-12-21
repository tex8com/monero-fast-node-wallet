import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const desktopRoot = resolve(here, '..');
const repoRoot = resolve(desktopRoot, '..', '..');
const host = readFileSync(resolve(desktopRoot, 'src-tauri', 'src', 'lib.rs'), 'utf8');
const nativeWallet = readFileSync(
  resolve(desktopRoot, 'src-tauri', 'src', 'native_wallet.rs'),
  'utf8',
);
const bridgeHeader = readFileSync(
  resolve(repoRoot, 'native', 'desktop-bridge', 'include', 'DesktopWalletCore.h'),
  'utf8',
);
const bridgeSource = readFileSync(
  resolve(repoRoot, 'native', 'desktop-bridge', 'cpp', 'DesktopWalletCore.cpp'),
  'utf8',
);
const windowsProxy = readFileSync(
  resolve(repoRoot, 'native', 'desktop-bridge', 'cpp', 'DesktopWalletCoreWindowsProxy.cpp'),
  'utf8',
);
const windowsExports = readFileSync(
  resolve(desktopRoot, 'windows', 'tex8_wallet_core.def'),
  'utf8',
);

function rustFunction(name) {
  const start = host.indexOf(`fn ${name}(`);
  assert.notEqual(start, -1, `missing Rust function ${name}`);
  const next = host.indexOf('\nfn ', start + 4);
  return host.slice(start, next === -1 ? host.length : next);
}

function asyncRustCommand(name) {
  const start = host.indexOf(`async fn ${name}(`);
  assert.notEqual(start, -1, `missing async Rust command ${name}`);
  const next = host.indexOf('\n#[tauri::command]', start + 9);
  return host.slice(start, next === -1 ? host.length : next);
}

test('desktop exposes native companion priming on every ABI path and the bounded Rust rebuild wrapper', () => {
  const symbol = 'tex8_desktop_wallet_prime_hardware_from_view_only';
  for (const source of [bridgeHeader, bridgeSource, windowsProxy, windowsExports, nativeWallet]) {
    assert.match(source, new RegExp(symbol));
  }
  const rebuildSymbol =
    'tex8_desktop_wallet_rebuild_hardware_wallet_cache_from_view_only';
  for (const source of [bridgeHeader, bridgeSource, windowsProxy, windowsExports, nativeWallet]) {
    assert.match(source, new RegExp(rebuildSymbol));
  }
  assert.match(bridgeSource, /primeHardwareWalletFromViewOnly/);
  assert.match(bridgeSource, /rebuildHardwareWalletCacheFromViewOnly/);
  assert.match(bridgeHeader, /unsigned long long restore_height/);
  assert.match(nativeWallet, /pub fn prime_hardware_from_view_only/);
  assert.match(nativeWallet, /pub fn rebuild_hardware_wallet_cache_from_view_only/);
  assert.match(nativeWallet, /restore_height: u64/);
});

test('Ledger signing rejects mismatches without rebuilding or retrying', () => {
  const signing = rustFunction('synchronize_and_verify_ledger_signing_session');
  assert.match(signing, /LedgerSigningAccountComparison::IdentityMismatch => Err/);
  assert.match(signing, /LedgerSigningAccountComparison::SpendStateMismatch => Err/);
  assert.match(signing, /if viewing != signing \{\s*return Err/);
  assert.match(signing, /pendingOutputKeyImageCount[\s\S]*?!= Some\(0\) \{\s*return Err/);
  assert.doesNotMatch(signing, /rebuild_hardware_wallet_cache_from_view_only/);
});

test('Ledger compares all accounts at the frozen companion height before resuming', () => {
  const signing = rustFunction('synchronize_and_verify_ledger_signing_session');
  let previous = -1;
  for (const marker of [
    '.stop_refresh(&companion_wallet_id)?',
    'prime_ledger_hardware_from_open_companion(',
    'if hardware_height != companion_height',
    'ledger_signing_account_states(',
    'compare_ledger_signing_account_state(',
    'if viewing != signing',
    'pendingOutputKeyImageCount',
    'Ok(companion_height)',
    '.start_refresh(&companion_wallet_id)',
    'match verification',
    'resume?;',
    'Ok(verified_height)',
  ]) {
    const position = signing.indexOf(marker);
    assert.ok(position > previous, marker);
    previous = position;
  }
  assert.match(signing, /if hardware_height != companion_height \{\s*return Err/);
});

test('registered and legacy companion absence both fail closed before signing', () => {
  const resolver = rustFunction('ledger_view_only_companion_session_id');
  assert.match(resolver, /return Ok\(None\)/);
  assert.match(resolver, /encrypted Ledger viewing wallet is not open/);

  const signing = rustFunction('synchronize_and_verify_ledger_signing_session');
  assert.match(signing, /no open encrypted viewing companion/);

  const prepare = rustFunction('prepare_transaction');
  assert.match(prepare, /if registration\.kind == "hardware"/);
  assert.match(prepare, /ledger_signing_source_registration/);
  assert.match(prepare, /verified_registration_account_index/);
  assert.match(prepare, /synchronize_and_verify_ledger_signing_session/);
});

test('Ledger Fast uses its standard hardware source for preparation and commit', () => {
  const physical = rustFunction('physical_registration_id');
  assert.match(physical, /registration.kind == "hardware" && registration.role.as_deref\(\) == Some\("fast"\)/);
  assert.match(physical, /\.source_wallet_id/);
  const source = rustFunction('ledger_signing_source_registration');
  assert.match(source, /physical_registration_id\(registration\)/);
  assert.match(source, /wallet.id == source_id\s*&& wallet.kind == "hardware"\s*&& wallet.role.as_deref\(\).unwrap_or\("standard"\) == "standard"/);
  assert.match(rustFunction('verified_registration_account_index'), /requested_account_index != expected_account_index \{\s*return Err/);
  const commit = asyncRustCommand('commit_transaction');
  assert.match(commit, /signing_source = ledger_signing_source_registration[\s\S]*ledger_hardware_session_key\(&signing_source.id\)/);
});

test('Ledger-backed MFW preparation never waits on the WebView IPC thread', () => {
  for (const name of [
    'prepare_mfw_name_registration',
    'prepare_mfw_name_claim',
    'prepare_mfw_name_transition',
  ]) {
    const command = asyncRustCommand(name);
    assert.match(command, /tauri::async_runtime::spawn_blocking/);
    assert.match(command, /mfw_transaction_wallet_id/);
    assert.match(command, /require_app_unlocked\(&protection\)/);
  }
});
