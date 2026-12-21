use community_search_core::HarrierArtifactManifest;
use ed25519_dalek::VerifyingKey;
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::args_os().nth(1).ok_or("expected asset directory")?);
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../../../config/v1-release-features.json"))?;
    let key = config["parameters"]["moneroEnthusiastV1"]["artifactVerifyingKeyHex"]
        .as_str()
        .ok_or("missing release artifact verification key")?;
    let mut bytes = [0; 32];
    hex::decode_to_slice(key, &mut bytes)?;
    HarrierArtifactManifest::parse_and_verify_files(
        &fs::read(root.join("artifact-manifest.json"))?,
        root.join("harrier-v1.pte"),
        root.join("tokenizer.json"),
        root.join("conformance.json"),
        &VerifyingKey::from_bytes(&bytes)?,
    )?;
    Ok(())
}
