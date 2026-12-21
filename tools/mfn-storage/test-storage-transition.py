"""Exercise both real database implementations with public genesis blocks only."""
from pathlib import Path
import argparse
import os
import re
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--decoder", required=True, type=Path, help="Path to mfn_storage_chunk")
decoder = parser.parse_args().decoder.resolve(strict=True)
here = Path(__file__).resolve().parent
legacy = here.parents[1] / "node/mfn-monero-fast-node"
upstream = "5020a45ad577c0eb3d6b1dd6efb64e2536505b7f"
env = dict(os.environ, CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_DEV_OPT_LEVEL="0")
flags = ["--config", 'profile.dev.package."*".opt-level=0', "test", "--locked", "-j", "2"]
with tempfile.TemporaryDirectory(prefix="mfn-storage-") as tmp:
    fixtures = Path(tmp)
    checkout = fixtures / "cuprate"
    subprocess.run(["git", "clone", "--single-branch", "--branch", "main", "--no-checkout", "https://github.com/Cuprate/cuprate.git", checkout], check=True)
    subprocess.run(["git", "checkout", "--detach", upstream], cwd=checkout, check=True)
    output = subprocess.check_output(
        ["cargo", *flags, "-p", "cuprated", "legacy_storage_genesis_roundtrip", "--", "--nocapture"],
        cwd=legacy, env=env, text=True, timeout=1800)
    for network in ("Mainnet", "Stagenet", "Testnet"):
        rows = re.findall(r"^MFN_GENESIS " + network + r" ([a-f0-9]{64} [a-f0-9]{64} [a-f0-9]+)$", output, re.M)
        if len(rows) != 1:
            raise RuntimeError("Missing or ambiguous genesis fixture for " + network)
        reference = fixtures / network
        reference.write_bytes(bytes.fromhex(rows[0]))
        chunks = re.findall(r"^MFN_CHUNK " + network + r" ([a-f0-9]+)$", output, re.M)
        if len(chunks) != 1:
            raise RuntimeError("Missing or ambiguous wire fixture for " + network)
        chunk = fixtures / (network + ".pb")
        encoded = bytes.fromhex(chunks[0])
        chunk.write_bytes(encoded)
        subprocess.run([decoder, reference, chunk], check=True, timeout=30)
        chunk.write_bytes(encoded[:-1])
        if subprocess.run([decoder, reference, chunk], timeout=30).returncode != 3:
            raise RuntimeError("Truncated chunk did not fail framing validation")
    writer = checkout / "storage/blockchain/src/service/write.rs"
    with writer.open("a") as out:
        out.write((here / "tapes_roundtrip.rs").read_text())
    result = subprocess.check_output(
        ["cargo", "+" + os.environ.get("MFN_UPSTREAM_TOOLCHAIN", "nightly"), *flags,
         "-p", "cuprate-blockchain", "--lib", "tex8_storage_roundtrip"],
        cwd=checkout, env=dict(env, MFN_FIXTURES=tmp), text=True, timeout=1800)
    if "1 passed; 0 failed" not in result:
        raise RuntimeError(result)
    print("Verified LMDB genesis export, Tapes import, Fjall rebuild and reopen on all three networks.")
