use ed25519_dalek::SigningKey;
use scanpack_format::*;

use tempfile::tempdir;
fn body() -> ManifestBody {
    let start = "11".repeat(32);
    let end = "22".repeat(32);
    ManifestBody {
        schema_version: MANIFEST_SCHEMA_VERSION,
        network: "mainnet".to_owned(),
        generation: 1,
        previous_generation: None,
        previous_manifest_hash: None,
        published_at_unix_seconds: 1_700_000_000,
        replaces_from_height: None,
        start_height: 100,
        end_height: 102,
        blocks_per_pack: 2,
        start_block_hash: start.clone(),
        end_block_hash: end.clone(),
        packs: vec![PackDescriptor {
            file: format!("pack-{:020}-{}.mwsp", 100, "33".repeat(32)),
            start_height: 100,
            end_height: 102,
            sha256: "33".repeat(32),
            start_block_hash: start,
            end_block_hash: end,
        }],
    }
}
#[test]
fn interrupted_history_write() {
    let dir = tempdir().unwrap();
    let key = SigningKey::from_bytes(&[9; 32]);
    let vk = key.verifying_key();
    let signed = SignedManifest::sign(body(), &key).unwrap();
    let history = publish_manifest_atomic(dir.path(), &signed, &vk).unwrap();
    std::fs::write(history, b"{").unwrap();
    assert!(load_verified_manifest(dir.path(), &vk).is_ok());
    assert!(load_verified_manifest_generation(dir.path(), 1, &vk).is_err());
    publish_manifest_atomic(dir.path(), &signed, &vk).unwrap();
    assert_eq!(
        load_verified_manifest_generation(dir.path(), 1, &vk)
            .unwrap()
            .signed,
        signed
    );
}
