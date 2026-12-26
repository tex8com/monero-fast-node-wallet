import test from 'node:test';
import assert from 'node:assert/strict';
import { ledgerBalanceIsVerified } from '../../../packages/wallet-shared/src/walletSync.ts';

test('only a valid zero and a complete verification allow a verified label', () => {
  for (const pendingOutputKeyImageCount of [false, null, undefined, '', ' ', '0x0', '0.0', -1, 1, '1']) {
    assert.equal(ledgerBalanceIsVerified({pendingOutputKeyImageCount}, true), false);
  }
  for (const pendingOutputKeyImageCount of [0, '0']) {
    assert.equal(ledgerBalanceIsVerified({pendingOutputKeyImageCount}, true), true);
    assert.equal(ledgerBalanceIsVerified({pendingOutputKeyImageCount}, false), false);
  }
});

test('desktop rechecks require a full node pass even with no pending key images', async () => {
  const { readFile } = await import('node:fs/promises');
  const read = file => readFile(new URL('../../../native/' + file, import.meta.url), 'utf8');
  const bridge = await read('desktop-bridge/cpp/DesktopWalletCore.cpp');
  const engine = await read('monero-bridge/cpp/WalletEngine.cpp');
  const call = bridge.match(/core->engine\.syncLedgerKeyImagesToViewWallet\([^;]+;/)?.[0];
  assert.match(call, /\/\*fullSpendOutputScan=\*\/true/);
  assert.match(engine, /fullSpendOutputScan && destination->pendingOutputKeyImageCount\(\) == 0/);
  assert.match(engine, /result\.importHeight = useCached\s*\? destination->reconcileCachedKeyImagesWithStats/);
});

test('desktop labels require the new paired proof and all recheck screens show elapsed time', async () => {
  const { readFile } = await import('node:fs/promises');
  const app = await readFile(new URL('../src/App.tsx', import.meta.url), 'utf8');
  assert.match(app, /ledgerBalanceIsVerified\(displayBalanceSnapshot, Boolean\(wallet\.ledgerKeyImagesVerifiedAt && wallet\.ledgerSpendVerified\)\)/);
  assert.equal(app.match(/<LedgerVerificationStatus \/>/g)?.length, 3);
});
