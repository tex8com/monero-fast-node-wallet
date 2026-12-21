
// Injected only into a disposable copy of the pinned Cuprate writer.
#[cfg(test)]
#[test]
fn tex8_storage_roundtrip() {
    use crate::config::Config;
    use crate::ops::{block, blockchain};
    use monero_oxide::block::Block;

    let root = std::path::PathBuf::from(std::env::var_os("MFN_FIXTURES").unwrap());
    for net in ["Mainnet", "Stagenet", "Testnet"] {
        let fixture = std::fs::read(root.join(net)).unwrap();
        let hash: [u8; 32] = fixture[..32].try_into().unwrap();
        let pow_hash = fixture[32..64].try_into().unwrap();
        let blob = &fixture[64..];
        let genesis = Block::read(&mut &blob[..]).unwrap();
        assert_eq!(genesis.serialize(), blob);
        assert_eq!(genesis.hash(), hash);
        assert!(genesis.transactions.is_empty());
        let dir = root.join(format!("{net}-database"));
        std::fs::create_dir(&dir).unwrap();
        let cfg = Config {
            blob_dir: dir.clone(),
            index_dir: dir.clone(),
            persistence: Persistence::Sync,
            ..Config::default()
        };
        for step in 0..3 {
            let fjall = fjall::Database::builder(dir.join("fjall")).open().unwrap();
            let mut db = BlockchainDatabase::open_with_fjall_database(&cfg, fjall).unwrap();
            db.make_consistent().unwrap();
            if step == 0 {
                let info = VerifiedBlockInformation {
                    block: genesis.clone(),
                    block_blob: blob.to_vec(),
                    txs: vec![],
                    block_hash: hash,
                    pow_hash,
                    height: 0,
                    generated_coins: genesis.miner_transaction().prefix().outputs[0].amount.unwrap(),
                    weight: genesis.miner_transaction().weight(),
                    long_term_weight: genesis.miner_transaction().weight(),
                    cumulative_difficulty: 1,
                };
                write_block(&db, &info).unwrap();
            } else if step == 1 {
                db.rebuild_fjall_database().unwrap();
            }
            let (snapshot, tapes) = db.read_transactions().unwrap();
            assert_eq!(blockchain::chain_height(&db, &tapes).unwrap(), 1);
            assert_eq!(block::get_block_height(&db, &hash, &snapshot).unwrap(), 0);
            let saved = block::get_block_complete_entry_from_height(0, false, &tapes, &db).unwrap();
            assert_eq!(saved.block.as_ref(), blob);
        }
    }
}
