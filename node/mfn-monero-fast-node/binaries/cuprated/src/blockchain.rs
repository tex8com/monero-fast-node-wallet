//! Blockchain
//!
//! Contains the blockchain manager, syncer and an interface to mutate the blockchain.
use std::sync::Arc;

use futures::FutureExt;
use tokio::sync::{mpsc, Notify};
use tower::{BoxError, Service, ServiceExt};

use cuprate_blockchain::service::{BlockchainReadHandle, BlockchainWriteHandle};
use cuprate_consensus::{generate_genesis_block, BlockchainContextService, ContextConfig};
use cuprate_cryptonight::cryptonight_hash_v0;
use cuprate_p2p::{block_downloader::BlockDownloaderConfig, NetworkInterface};
use cuprate_p2p_core::{ClearNet, Network};
use cuprate_types::{
    blockchain::{BlockchainReadRequest, BlockchainWriteRequest},
    VerifiedBlockInformation,
};

use crate::constants::PANIC_CRITICAL_SERVICE_ERROR;

mod chain_service;
mod fast_sync;
pub mod interface;
mod manager;
mod syncer;
mod types;

pub use fast_sync::set_fast_sync_hashes;
pub use manager::init_blockchain_manager;
pub use syncer::SyncNotify;
pub use types::ConsensusBlockchainReadHandle;

/// Checks if the genesis block is in the blockchain and adds it if not.
pub async fn check_add_genesis(
    blockchain_read_handle: &mut BlockchainReadHandle,
    blockchain_write_handle: &mut BlockchainWriteHandle,
    network: Network,
) {
    // Try to get the chain height, will fail if the genesis block is not in the DB.
    if blockchain_read_handle
        .ready()
        .await
        .expect(PANIC_CRITICAL_SERVICE_ERROR)
        .call(BlockchainReadRequest::ChainHeight)
        .await
        .is_ok()
    {
        return;
    }

    let genesis = generate_genesis_block(network);

    assert_eq!(genesis.miner_transaction().prefix().outputs.len(), 1);
    assert!(genesis.transactions.is_empty());

    blockchain_write_handle
        .ready()
        .await
        .expect(PANIC_CRITICAL_SERVICE_ERROR)
        .call(BlockchainWriteRequest::WriteBlock(
            VerifiedBlockInformation {
                block_blob: genesis.serialize(),
                txs: vec![],
                block_hash: genesis.hash(),
                pow_hash: cryptonight_hash_v0(&genesis.serialize_pow_hash()),
                height: 0,
                generated_coins: genesis.miner_transaction().prefix().outputs[0]
                    .amount
                    .unwrap(),
                weight: genesis.miner_transaction().weight(),
                long_term_weight: genesis.miner_transaction().weight(),
                cumulative_difficulty: 1,
                block: genesis,
            },
        ))
        .await
        .expect(PANIC_CRITICAL_SERVICE_ERROR);
}

/// Initializes the consensus services.
pub async fn init_consensus(
    blockchain_read_handle: BlockchainReadHandle,
    context_config: ContextConfig,
) -> Result<BlockchainContextService, BoxError> {
    let read_handle = ConsensusBlockchainReadHandle::new(blockchain_read_handle, BoxError::from);

    let ctx_service =
        cuprate_consensus::initialize_blockchain_context(context_config, read_handle.clone())
            .await?;

    Ok(ctx_service)
}

/// Public test fixtures for the offline LMDB to Tapes compatibility test.
#[cfg(test)]
#[tokio::test]
async fn legacy_storage_genesis_roundtrip() {
    use cuprate_blockchain::{config::ConfigBuilder, service::init};
    use cuprate_types::blockchain::BlockchainResponse;

    for network in [Network::Mainnet, Network::Stagenet, Network::Testnet] {
        let root = tempfile::tempdir().unwrap();
        let cfg = ConfigBuilder::new()
            .data_directory(root.path().into())
            .low_power()
            .build();
        let (mut reader, mut writer, _env) = init(cfg).unwrap();
        check_add_genesis(&mut reader, &mut writer, network).await;
        let response = reader
            .ready()
            .await
            .unwrap()
            .call(BlockchainReadRequest::BlockCompleteEntriesByHeight(vec![0]))
            .await
            .unwrap();
        let BlockchainResponse::BlockCompleteEntriesByHeight(entries) = response else {
            panic!("unexpected genesis response");
        };
        let block = generate_genesis_block(network);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].block.as_ref(), block.serialize().as_slice());
        let chunk = crate::rpc::storage_fixture::genesis_chunk(entries.clone());
        println!("MFN_CHUNK {network:?} {}", hex::encode(chunk));
        println!(
            "MFN_GENESIS {network:?} {} {} {}",
            hex::encode(block.hash()),
            hex::encode(cryptonight_hash_v0(&block.serialize_pow_hash())),
            hex::encode(&entries[0].block)
        );
    }
}
