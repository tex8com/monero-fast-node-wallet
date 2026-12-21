// Decode a public MFN unpruned block with the generated wallet protobuf
// and the same portable-storage reader used by wallet2.
#include <charconv>
#include <cstring>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
#include "cuprate_stream.pb.h"
#include "rpc/core_rpc_server_commands_defs.h"
#include "cryptonote_basic/cryptonote_format_utils.h"
#include "storages/portable_storage_template_helper.h"

static std::string read_file(const char* path) {
  std::ifstream input(path, std::ios::binary);
  return {std::istreambuf_iterator<char>(input), std::istreambuf_iterator<char>()};
}

int main(int argc, char** argv) {
  if (argc != 3 && argc != 4) return 2;
  uint64_t height = 0;
  if (argc == 4) {
    const char* end = argv[3] + std::strlen(argv[3]);
    const auto parsed = std::from_chars(argv[3], end, height);
    if (parsed.ec != std::errc{} || parsed.ptr != end) return 2;
  }
  const auto reference = read_file(argv[1]);
  cuprate::stream::v1::BlockChunk chunk;
  if (reference.size() <= 64 || !chunk.ParseFromString(read_file(argv[2])) ||
      chunk.start_height() != height || chunk.chain_tip() < height ||
      (height == 0 && chunk.chain_tip() != 0) || chunk.n_blocks() != 1 ||
      chunk.payload().size() != chunk.payload_bytes()) return 3;
  cryptonote::COMMAND_RPC_GET_BLOCKS_FAST::response response{};
  if (!epee::serialization::load_t_from_binary(response, epee::strspan<uint8_t>(chunk.payload())))
    return 4;
  if (response.status != "OK" || response.start_height != height ||
      response.current_height <= height || response.current_height - 1 != chunk.chain_tip() ||
      response.blocks.size() != 1 || response.blocks.front().block != reference.substr(64) ||
      response.output_indices.size() != 1) return 5;

  const auto& entry = response.blocks.front();
  const auto& indices = response.output_indices.front().indices;
  cryptonote::block block;
  crypto::hash hash{};
  if (entry.pruned ||
      !cryptonote::parse_and_validate_block_from_blob(entry.block, block, hash) ||
      std::memcmp(&hash, reference.data(), sizeof(hash)) != 0 ||
      cryptonote::get_block_height(block) != height ||
      block.tx_hashes.size() != entry.txs.size() || indices.size() != entry.txs.size() + 1 ||
      indices.front().indices.size() != block.miner_tx.vout.size()) return 6;
  if (height == 0 && (!entry.txs.empty() ||
                      indices.front().indices != std::vector<uint64_t>{0})) return 7;
  for (size_t i = 0; i < entry.txs.size(); ++i) {
    cryptonote::transaction tx;
    crypto::hash tx_hash{};
    if (!cryptonote::parse_and_validate_tx_from_blob(entry.txs[i].blob, tx, tx_hash) ||
        tx_hash != block.tx_hashes[i] || indices[i + 1].indices.size() != tx.vout.size())
      return 8;
  }
  std::cout << "Wallet decoded the MFN block and output index, height=" << height
            << ", transactions=" << entry.txs.size() << '\n';
}
