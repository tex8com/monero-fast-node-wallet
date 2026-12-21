# Offline MFN storage and wallet interoperability

This test exercises the existing MFN storage service and an isolated build of
[Cuprate 5020a45a](https://github.com/Cuprate/cuprate/commit/5020a45ad577c0eb3d6b1dd6efb64e2536505b7f).
It uses public Mainnet, Stagenet and Testnet genesis blocks. The runner downloads
source and build dependencies. All blockchain data is generated in temporary
directories. The test takes no wallet, daemon or database path as input.

For each network it performs these checks.

1. Create a fresh legacy MFN database, initialize genesis through the normal
   node code and fetch it by height using the existing TEX8 request.
2. Encode a one-block fixture with the MFN protobuf and Epee types. Decode it
   with the wallet's generated protobuf, Monero portable storage and actual
   RPC response type. Compare block bytes, status, height and the output index.
   Reject the same message truncated by one byte.
3. Parse the exported block with upstream Monero Oxide. Check serialization
   and identity, then write through the pinned upstream blockchain writer
   with synchronous persistence. Verify the stored bytes, height and hash
   index after writing, reopening with a full Fjall index rebuild, and reopening
   a second time.

## Run locally

Use an authenticated wallet checkout and its matching local wallet API build.
The bridge uses the same protobuf SDK as the wallet. The upstream toolchain
can be selected with `MFN_UPSTREAM_TOOLCHAIN`. The tested nightly is
`rustc 1.98.0-nightly (f428d123a 2026-06-19)`. The production MFN build
continues to use the repository toolchain.

```sh
export MONERO_SOURCE_DIR=/path/to/verified-wallet
export MONERO_BUILD_DIR=/path/to/matching-wallet-build
export BRIDGE_BUILD_DIR="$PWD/build/storage-proof"
bash native/monero-bridge/scripts/configure-local-monero-bridge.sh
cmake -S native/monero-bridge -B "$BRIDGE_BUILD_DIR" -DMFW_STORAGE_PROOF=ON
cmake --build "$BRIDGE_BUILD_DIR" --target mfn_storage_chunk
python3 -B tools/mfn-storage/test-storage-transition.py --decoder "$BRIDGE_BUILD_DIR/mfn_storage_chunk"
```

## Deployment boundary

Only genesis is covered. The synthetic response uses a known output index
and never opens a live network connection. This test does not switch MFN's
storage backend. Before replacing an existing node, validate a separate full
chain copy or resync, including non-miner transactions, spent outputs, pruning,
reorgs, restart and rollback. Compare wallet RPC and streaming results from
both nodes at identical block hashes. Preserve the original database and binary.

### macOS loopback verification

Build the current cuprated binary and the C++ decoder described above. From the repository root run

```sh
python3 -B tools/mfn-storage/test-loopback.py --daemon /path/to/cuprated --decoder /path/to/mfn_storage_chunk
```

This runs a new temporary daemon for each network with outbound traffic confined to loopback by macOS sandbox-exec. It checks the restricted RPC handshake and aliases, compares the genesis hash from JSON-RPC and get_info, and decodes both gRPC streams with the wallet decoder. It requires the system curl with HTTP/2 support. It covers genesis only. It does not establish full-chain compatibility or exercise signing.

Pass `--public-history` to additionally query xmr.tex8.com on ports 18089 and 18091.
For Mainnet heights 3000001 and 3000002, the decoder checks the block bytes
against JSON-RPC, recomputes the block and transaction hashes and checks the
output index counts. Every stream also has a negative test with a truncated
frame. Both protocols use the same server. This is an interoperability test,
not independent chain validation.

## ScanPack restart and scanner compatibility

Run `bash tools/mfn-storage/test-scanpack.sh` with Cargo and jq. The MFN writer
publishes four synthetic blocks in a temporary directory. A new writer instance
publishes three more. The scanner-core test binary then opens the signed
directory read-only and decodes the final two blocks across a pack boundary.
This uses an isolated test key. It does not check a deployed node's storage.
