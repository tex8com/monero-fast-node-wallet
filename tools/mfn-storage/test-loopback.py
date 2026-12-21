#!/usr/bin/env python3
"""macOS smoke test of a real isolated MFN daemon and the wallet's C++ decoder."""
import argparse
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import urllib.request

PROFILE = '(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))'


def local_ports():
    with socket.socket() as a, socket.socket() as b:
        for sock in (a, b):
            sock.bind(("127.0.0.1", 0))
        return a.getsockname()[1], b.getsockname()[1]


def check_stream(root, port, decoder, method, request):
    # One uncompressed gRPC frame. Ask for genesis through height 1, capped at tip.
    frame = bytes(1) + len(request).to_bytes(4, "big") + request
    headers = root / "headers"
    chunk = root / "chunk"
    result = subprocess.run([
        "/usr/bin/curl", "-q", "-fsS", "--noproxy", "*", "--max-time", "15",
        "--http2-prior-knowledge", "-H", "content-type: application/grpc",
        "-H", "te: trailers", "-D", headers, "--data-binary", "@-",
        f"http://127.0.0.1:{port}/cuprate.stream.v1.BlockStream/{method}",
    ], input=frame, stdout=subprocess.PIPE, check=True)
    data = result.stdout
    if "grpc-status: 0" not in headers.read_text().splitlines():
        raise RuntimeError(headers.read_text())
    if len(data) <= 5 or data[0] or len(data) != int.from_bytes(data[1:5], "big") + 5:
        raise ValueError("Expected exactly one uncompressed gRPC response")
    chunk.write_bytes(data[5:])
    subprocess.run([decoder, root / "ref", chunk], check=True, timeout=15)


def exercise(network, daemon, decoder, root):
    rpc, grpc = local_ports()
    config = root / "config.toml"
    config.write_text(f'''network="{network.capitalize()}"
[fs]
data_directory="{root}/data"
cache_directory="{root}/cache"
[p2p.clear_net]
outbound_connections=0
extra_outbound_connections=0
enable_inbound=false
enable_inbound_v6=false
[rpc.restricted]
enable=true
address="127.0.0.1"
port={rpc}
[rpc.unrestricted]
enable=false
[rpc.grpc]
enable=true
address="127.0.0.1"
port={grpc}
''')
    client = urllib.request.build_opener(urllib.request.ProxyHandler({}))

    def post(path, **body):
        req = urllib.request.Request(
            f"http://127.0.0.1:{rpc}/{path}", data=json.dumps(body).encode(),
            headers={"Content-Type": "application/json"})
        with client.open(req, timeout=5) as response:
            return json.load(response)

    with (root / "daemon.log").open("w") as log:
        proc = subprocess.Popen(
            ["/usr/bin/sandbox-exec", "-p", PROFILE, daemon, "--config-file", config],
            stdin=subprocess.PIPE, stdout=log, stderr=log, cwd=root,
            env={"HOME": str(root), "PATH": os.environ["PATH"]})
        try:
            deadline = time.monotonic() + 120
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    raise RuntimeError((root / "daemon.log").read_text()[-1200:])
                try:
                    info = post("get_info")
                    break
                except OSError:
                    time.sleep(0.5)
            else:
                raise TimeoutError("MFN did not start")
            if info["height"] != 1 or not info["restricted"] or info["nettype"] != network:
                raise ValueError("Unexpected isolated node state")
            version = post("get_version")
            if version["status"] != "OK" or version["version"] != post("getversion")["version"]:
                raise ValueError("Version handshake failed")
            block = post("json_rpc", jsonrpc="2.0", id="0", method="get_block",
                         params={"height": 0})["result"]
            tip = info["top_block_hash"]
            if post("getinfo")["top_block_hash"] != tip or block["block_header"]["hash"] != tip:
                raise ValueError("Genesis hash mismatch")
            # Decoder fixture layout is hash, unused PoW hash, raw block.
            (root / "ref").write_bytes(bytes.fromhex(tip) + bytes(32) + bytes.fromhex(block["blob"]))
            check_stream(root, grpc, decoder, "StreamBlocks", bytes([16, 1]))
            # stop_height=1, stripe_span_blocks=16, lane_count=1
            check_stream(root, grpc, decoder, "StreamBlockLane", bytes([16, 1, 64, 16, 80, 1]))
            print(network, "RPC, StreamBlocks and StreamBlockLane passed", flush=True)
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(10)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()
            proc.stdin.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--daemon", type=Path, required=True)
    parser.add_argument("--decoder", type=Path, required=True)
    args = parser.parse_args()
    for net in ("stagenet", "testnet", "mainnet"):
        with tempfile.TemporaryDirectory() as directory:
            exercise(net, args.daemon.resolve(), args.decoder.resolve(), Path(directory))
