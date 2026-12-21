# Cuprate production fork patch series

This directory preserves the complete custom Cuprate production history used
by the wallet project without replacing the separately updateable
`tex8com/cuprate` fork.

```text
upstream remote: https://github.com/tex8com/cuprate.git
upstream base:   3147170485c82baec4b5a5f10bdac67316c5923d
production head: cd1ec57ab44301b93a21e9b504b9d913b88fc871
branch:          agent/wallet-scan-range-1b-production
patches:         41
```

The series includes wallet-compatible RPC, gRPC block streaming, range reads,
the persistent scan-pack cache and the final production scan-pack node. Apply
the numbered patches in lexical order to the recorded upstream base.

The product snapshot under `node/mfn-monero-fast-node` may contain additional integration
work. Do not overwrite that snapshot blindly with this series; reconcile it
through Git and validate the combined node.

## Integrated MFN updates on 2026-12-21

The original 41 patches above describe the historical fork. The authoritative
node lives in `node/mfn-monero-fast-node`. Compare subsequent changes there
against product commit `a4ea8ae2`. The upstream comparison point is
[Cuprate 5020a45a](https://github.com/Cuprate/cuprate/commit/5020a45ad577c0eb3d6b1dd6efb64e2536505b7f).
It contains 91 commits beyond the fork base. The following changes were
backported separately to preserve the existing database and wallet endpoints.

| Upstream commit | Integrated change |
| --- | --- |
| d47046e6 | Broadcast the block before notifying the pool |
| 15bbcc82 | Remove a promoted peer from the gray list, keep TEX8 defaults |
| 142bef9c | Block and miner transaction consensus parity |
| 297f7422 | Epee and Levin decoding fixes |
| 3ac61f52 | Minimum relay fee |
| 396d2cb6 | Epee decoding limits, adapted to the TEX8 distribution builder |
| 45bf8fd9 | Timestamp window for time locks |
| 6e2a9589 | Alternate branch seed selection and rollback |
| e0dfabc0 | Correct cached unlock time, adapted to the existing verifier API |
| 5020a45a | Hard forks, handshake limits, peer chain search and private pool filtering |

The `get_miner_data` response excludes private entries. The RPC registrations,
binary handlers, gRPC service, ScanPack writer and protobuf schema are unchanged.
The new upstream Tapes database, pruning, node startup and RPC middleware still
need a separate migration. Test database import and recovery on a copy before
considering deployment. Keep the previous node and data available for rollback.

Run the following checks from the integrated node directory. Pass the verified
wallet checkout to compare the two sides of the streaming protocol.

```sh
python3 -B scripts/test-wallet-endpoints.py "$MONERO_SOURCE_DIR"
python3 -B scripts/test-get-version-height.py
cargo test --locked -p cuprated rpc::
cargo test --locked -p cuprated scanpack_writer::tests
cargo test --locked -p cuprate-consensus --test verify_correct_txs
cargo test --locked -p cuprate-consensus --lib -- time_lock_uses_maximum_timestamp_in_last_60_blocks rx_vm_rollback_to_seed_height alt_rx_vm_looks_up_seed_on_branch_being_extended hard_fork_set_depends_on_top_block --test-threads=1
cargo test --locked -p cuprate-p2p --lib initial_search_rechecks_work_when_all_blocks_are_known
cargo test --locked -p cuprate-levin --test fragmented_message only_a_decoded_handshake
cargo test --locked -p cuprate-epee-encoding --test rpc
cargo test --locked -p cuprate-rpc-types --lib -- misc::distribution misc::status
```
