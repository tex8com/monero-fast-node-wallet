// Decode a public MFN genesis fixture with the generated wallet protobuf
// and the same portable-storage reader used by wallet2.
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
#include "cuprate_stream.pb.h"
#include "rpc/core_rpc_server_commands_defs.h"
#include "storages/portable_storage_template_helper.h"

static std::string read_file(const char* path) {
  std::ifstream input(path, std::ios::binary);
  return {std::istreambuf_iterator<char>(input), std::istreambuf_iterator<char>()};
}

int main(int argc, char** argv) {
  if (argc != 3) return 2;
  const auto reference = read_file(argv[1]);
  cuprate::stream::v1::BlockChunk chunk;
  if (reference.size() <= 64 || !chunk.ParseFromString(read_file(argv[2])) ||
      chunk.start_height() != 0 || chunk.chain_tip() != 0 || chunk.n_blocks() != 1 ||
      chunk.payload().size() != chunk.payload_bytes()) return 3;
  cryptonote::COMMAND_RPC_GET_BLOCKS_FAST::response response{};
  if (!epee::serialization::load_t_from_binary(response, epee::strspan<uint8_t>(chunk.payload())))
    return 4;
  if (response.status != "OK" || response.start_height != 0 || response.current_height != 1 ||
      response.blocks.size() != 1 || response.blocks.front().block != reference.substr(64) ||
      response.output_indices.size() != 1 || response.output_indices.front().indices.size() != 1 ||
      response.output_indices.front().indices.front().indices != std::vector<uint64_t>{0}) return 5;
  std::cout << "Wallet decoded the MFN block and output index\n";
}
