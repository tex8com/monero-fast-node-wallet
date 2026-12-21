# MFN server dependencies

The node keeps the Arti 0.44 server and onion-service features. Its local
tor-llcrypto, tor-key-forge and tor-keymgr packages come from the matching
crates.io archives. See tor-server-0.44.0.json for archive checksums, changed
files and hashes of all included files. Cargo metadata files, the original
unnormalized manifests and upstream lockfiles are omitted. The MFN lockfile
selects the dependency graph. The desktop client keeps its own separate stack.

* Use RustCrypto RSA 0.10.0 with PKCS#1 support and its native rand_core 0.10
  API. The public key encoder delegates to the library DER implementation.
  The existing Tor format for signatures is preserved.
* Use ssh-key 0.7.1 for both key management and conversion. Both sides must
  use the same types. The original SSH test fixtures and dummy key names
  flagged by Gitleaks are upstream test inputs. The eight listed paths are
  verified separately by the source pin check.
* The MFN lockfile pins upstream crypto-bigint 0.7.11 as required by RSA.
  The shared dependency adapters still accept 0.7.10 for other products.

Run `python3 -B scripts/verify-security-source-pins.py` before building. For
upstream unit tests, copy all three packages to a temporary Cargo workspace,
use the MFN lockfile as the starting point, and set local crates.io patches
for those three packages as in the MFN manifest. Run
`cargo test --workspace --lib --tests` there. Upstream test dependencies are
resolved separately from MFN production builds.
