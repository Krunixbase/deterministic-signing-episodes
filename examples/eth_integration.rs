//! Ethereum-aligned deterministic episode demonstration.
//!
//! Phase I placeholder example.
//! This example does NOT sign Ethereum transactions.
//! It demonstrates deterministic execution and audit consistency.

use deterministic_signing_episodes::core::agent::{
    Episode, EpisodeInput, EpisodeMetadata, EpisodeStatus,
};

use deterministic_signing_episodes::core::shamir::Share;

fn build_input() -> EpisodeInput {
    EpisodeInput {
        artifact_hash: "ethereum_artifact_demo".to_string(),
        shares: vec![
            Share {
                id: 1,
                value: "DEMO_A".to_string(),
            },
            Share {
                id: 2,
                value: "DEMO_B".to_string(),
            },
        ],
        metadata: EpisodeMetadata {
            episode_id: "ethereum-phase1-demo".to_string(),
            description: "Phase I deterministic episode demonstration".to_string(),
        },
    }
}

fn main() {
    let output_1 = Episode::execute(build_input());
    let output_2 = Episode::execute(build_input());

    assert!(matches!(output_1.status, EpisodeStatus::Success));
    assert!(matches!(output_2.status, EpisodeStatus::Success));

    assert_eq!(output_1.signature, output_2.signature);

    assert_eq!(
        output_1.audit_record.episode_id,
        output_2.audit_record.episode_id
    );

    assert_eq!(
        output_1.audit_record.artifact_hash,
        output_2.audit_record.artifact_hash
    );

    assert_eq!(
        output_1.audit_record.share_count,
        output_2.audit_record.share_count
    );

    assert_eq!(
        output_1.audit_record.signature_repr,
        output_2.audit_record.signature_repr
    );

    assert_eq!(
        output_1.audit_record.zeroized,
        output_2.audit_record.zeroized
    );

    println!("Phase I deterministic episode completed.");
    println!("Episode ID: {}", output_1.audit_record.episode_id);
    println!("Artifact: {}", output_1.audit_record.artifact_hash);
    println!("Repeated execution comparison: PASS");
    println!("Cleanup routine completed: {}", output_1.audit_record.zeroized);
    println!("No Ethereum transaction was signed.");
}