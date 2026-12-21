/// Produce a single-block wire fixture for the wallet's native decoder.
pub(crate) fn genesis_chunk(blocks: Vec<cuprate_types::BlockCompleteEntry>) -> Vec<u8> {
    use super::{grpc::proto::BlockChunk, handlers::helper as bin_helper};
    use cuprate_epee_encoding::to_bytes;
    use cuprate_fixed_bytes::ByteArrayVec;
    use cuprate_rpc_types::bin::GetBlocksResponse;
    use cuprate_types::rpc::PoolInfoExtent;
    use cuprate_types::rpc::{BlockOutputIndices, TxOutputIndices};
    use prost::Message;

    assert_eq!(blocks.len(), 1);
    let response = GetBlocksResponse {
        base: bin_helper::access_response_base(false),
        blocks,
        start_height: 0,
        current_height: 1,
        output_indices: vec![BlockOutputIndices {
            indices: vec![TxOutputIndices { indices: vec![0] }],
        }],
        daemon_time: 0,
        pool_info_extent: PoolInfoExtent::None.to_u8(),
        added_pool_txs: vec![],
        remaining_added_pool_txids: ByteArrayVec::default(),
        removed_pool_txids: ByteArrayVec::default(),
    };
    let payload = to_bytes(response).unwrap().to_vec();
    BlockChunk {
        start_height: 0,
        chunk_seq: 0,
        chain_tip: 0,
        server_request_id: "offline-genesis".into(),
        payload_bytes: u32::try_from(payload.len()).unwrap(),
        payload,
        n_blocks: 1,
    }
    .encode_to_vec()
}
