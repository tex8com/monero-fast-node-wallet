"""Guard the TEX8 route registrations and the wallet's v1 streaming contract."""
from pathlib import Path
import re
import sys
import unittest

daemon = Path(__file__).resolve().parents[1] / "binaries/cuprated"
wallet = Path(sys.argv.pop()) if len(sys.argv) == 2 else None


def source(path):
    return re.sub(r"//[^\n]*", "", path.read_text())


class Endpoints(unittest.TestCase):
    def test_http(self):
        server = source(daemon / "src/rpc/server.rs")
        methods = """
            json_rpc other_get_height other_getheight other_get_transactions
            other_gettransactions other_is_key_image_spent other_send_raw_transaction
            other_sendrawtransaction other_get_transaction_pool other_get_transaction_pool_hashes
            other_get_transaction_pool_stats other_get_outs other_get_peer_list other_get_net_stats
            bin_get_blocks bin_getblocks bin_get_blocks_by_height bin_getblocks_by_height
            bin_get_hashes bin_gethashes bin_get_o_indexes bin_get_outs
            bin_get_transaction_pool_hashes bin_get_output_distribution
        """
        for method in methods.split():
            self.assertIn(f".{method}()", server)
        for route in ["/get_info", "/getinfo", "/get_version", "/getversion",
                      "/v1/mfw/names/{name}", "/v1/mfw/addresses/{address}/names",
                      "/v1/mfw/name-suggestions/{prefix}"]:
            self.assertRegex(server, r'\.route\(\s*"' + re.escape(route) + '"')
        self.assertIn("merge(mfw_claim_relay::router(", server)

    def test_grpc(self):
        server = source(daemon / "proto/cuprate_stream.proto")
        self.assertIn("rpc ResolveMfwName(ResolveMfwNameRequest) returns (ResolveMfwNameResponse);", server)
        schemas = [server]
        if wallet:
            schemas.append(source(wallet / "src/wallet/grpc_stream/cuprate_stream.proto"))
        for schema in schemas:
            self.assertIn("package cuprate.stream.v1;", schema)
            self.assertIn("service BlockStream", schema)
            for method in ["StreamBlocks", "StreamBlockLane"]:
                self.assertIn(f"rpc {method}(StreamBlocksRequest) returns (stream BlockChunk);", schema)
            for name, fields in {
                "StreamBlocksRequest": ["uint64 start_height", "uint64 stop_height", "bool prune",
                    "uint32 chunk_blocks_hint", "bool no_miner_tx", "string client_request_id",
                    "repeated bytes chain_locator", "uint32 stripe_span_blocks", "uint32 lane_index",
                    "uint32 lane_count"],
                "BlockChunk": ["uint64 start_height", "uint64 chunk_seq", "uint64 chain_tip",
                    "string server_request_id", "bytes payload", "uint32 n_blocks", "uint32 payload_bytes"],
            }.items():
                body = re.search(r"message\s+" + name + r"\s*\{([^}]*)\}", schema).group(1)
                declarations = {" ".join(field.split()) for field in body.split(";")}
                for tag, field in enumerate(fields, 1):
                    self.assertIn(f"{field} = {tag}", declarations)


if __name__ == "__main__":
    unittest.main()
