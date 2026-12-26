// Compile with -I <authenticated Monero checkout>/src/wallet.
#include "ledger_history_cache.h"
#include <stdexcept>
#include <iostream>

struct Chain : std::vector<unsigned> {
  size_t trimmed = 0;
  size_t offset() const { return trimmed; }
};

struct Row {
  bool in_pool = false;
  std::string as_hex, prunable_as_hex, pruned_as_hex, prunable_hash;
  uint64_t block_height = 1, block_timestamp = 42;
};

void require(bool ok) {
  if (!ok) throw std::runtime_error("Unexpected Ledger history cache result");
}

int main() {
  using namespace std::chrono;
  const auto start = steady_clock::now();
  tools::ledger_history_cache<unsigned, Row> cache;
  Chain chain;
  chain.assign({1, 2, 3});
  Row row;
  row.pruned_as_hex = "02abcd";
  row.prunable_hash = std::string(64, 'a');
  std::vector<Row> out;
  const auto hit = [&] { return cache.lookup({42}, chain, "A", out, start); };
  require(!hit());
  cache.remember({42}, chain, "A", {row}, start);
  require(hit() && out.size() == 1 && out[0].pruned_as_hex == row.pruned_as_hex);
  chain.push_back(4);
  require(hit());
  require(!cache.lookup({42, 43}, chain, "A", out));
  require(!cache.lookup({43}, chain, "A", out));
  require(!cache.lookup({42}, chain, "B", out));
  require(!cache.lookup({42}, chain, "A", out, start + minutes(10)));
  chain.trimmed = 3;
  require(!hit());
  chain.trimmed = 0;
  chain[2] = 30;
  require(!hit());
  chain.resize(2);
  require(!hit());
  for (int i = 0; i < 6; ++i) {
    Row bad = row;
    if (i == 0) bad.in_pool = true;
    if (i == 1) bad.pruned_as_hex = "01abcd";
    if (i == 2) bad.block_height = chain.size();
    if (i == 3) bad.prunable_hash.clear();
    if (i == 4) bad.as_hex = "full";
    if (i == 5) bad.pruned_as_hex.resize(8 * 1024 * 1024 + 1, 'a');
    cache.remember({42}, chain, "A", {bad}, start);
    require(!hit());
  }
  std::cout << "Ledger history cache checks passed\n";
}
