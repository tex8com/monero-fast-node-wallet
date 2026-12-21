#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
scanner="$(cargo test --locked --no-run --lib --message-format=json \
  --manifest-path backend/fast-wallet-worker/scanner-core/Cargo.toml |
  jq -er 'select(.reason == "compiler-artifact" and .target.name == "fast_wallet_scanner_core" and .profile.test) | .executable // empty')"
test -x "$scanner"
cd node/mfn-monero-fast-node
MFW_SCANNER_TEST_BIN="$scanner" cargo --config 'profile.dev.package."*".opt-level=0' test --locked -p cuprated --bin cuprated \
  scanner_reads_published_tail_after_restart -- --ignored
