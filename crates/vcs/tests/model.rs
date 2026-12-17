//! Public API tests for the core model.

use std::str::FromStr;

use serde_json::json;
use vcs::{Error, Hash, Manifest, Revision, RevisionId, Trace};

#[test]
fn hash_matches_known_blake3_vector() {
    let hash = Hash::of(b"");
    assert_eq!(
        hash.to_string(),
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
    assert_eq!(Hash::of(b"hello").to_string().len(), 64);
}

#[test]
fn hash_round_trips_hex_and_json() {
    let hash = Hash::of(b"hello");
    assert_eq!(Hash::from_str(&hash.to_string()).expect("parse"), hash);
    let json = serde_json::to_string(&hash).expect("serialize");
    assert_eq!(json, format!("\"{hash}\""));
    let decoded: Hash = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, hash);
}

#[test]
fn invalid_hash_is_an_error() {
    let error = Hash::from_str("nope").expect_err("not a hash");
    assert!(matches!(error, Error::InvalidHash(value) if value == "nope"));
    let error = serde_json::from_str::<Hash>("\"nope\"").expect_err("not a hash");
    assert!(error.to_string().contains("invalid hash"));
}

#[test]
fn revision_ids_are_ulids() {
    let id = RevisionId::new();
    assert_eq!(id.as_str().len(), 26);
    let parsed = RevisionId::from_str(id.as_str()).expect("parse");
    assert_eq!(parsed, id);
    let json = serde_json::to_string(&id).expect("serialize");
    assert_eq!(json, format!("\"{id}\""));
    let decoded: RevisionId = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, id);
}

#[test]
fn revision_ids_canonicalize_to_uppercase() {
    let lower = RevisionId::from_str("01arz3ndektsv4rrffq69g5fav").expect("parse");
    assert_eq!(lower.as_str(), "01ARZ3NDEKTSV4RRFFQ69G5FAV");
}

#[test]
fn invalid_revision_id_is_an_error() {
    let error = RevisionId::from_str("not-a-ulid").expect_err("not a ULID");
    assert!(matches!(error, Error::InvalidRevisionId(value) if value == "not-a-ulid"));
    let error = serde_json::from_str::<RevisionId>("\"not-a-ulid\"").expect_err("not a ULID");
    assert!(error.to_string().contains("invalid revision id"));
}

#[test]
fn manifest_json_is_a_path_map() {
    let mut manifest = Manifest::new();
    manifest.insert("src/main.rs", Hash::of(b"fn main() {}"));
    manifest.insert("README.md", Hash::of(b"# vcs"));
    let json = serde_json::to_string(&manifest).expect("serialize");
    let decoded: Manifest = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, manifest);
    assert_eq!(manifest.len(), 2);
    assert_eq!(
        manifest.iter().next().map(|(path, _)| path),
        Some("README.md")
    );
    assert!(!manifest.is_empty());
    assert_eq!(manifest.get("missing"), None);
}

#[test]
fn trace_defaults_to_empty_and_round_trips_json() {
    let trace = Trace::default();
    assert_eq!(trace.summary, "");
    assert!(trace.intent.is_none());
    assert!(trace.verification.is_none());
    assert_eq!(trace.extra, serde_json::Value::Null);

    let trace = Trace {
        summary: "Add the core model".to_owned(),
        intent: Some("task-1".to_owned()),
        verification: Some(json!({"tautology": true})),
        extra: json!({"agent": "pi"}),
    };
    let json = serde_json::to_string(&trace).expect("serialize");
    let decoded: Trace = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, trace);

    let partial: Trace = serde_json::from_str(r#"{"summary": "partial"}"#).expect("deserialize");
    assert_eq!(partial.summary, "partial");
    assert_eq!(partial.extra, serde_json::Value::Null);
}

#[test]
fn revision_round_trips_json() {
    let parent = RevisionId::from_str("01ARZ3NDEKTSV4RRFFQ69G5FAV").expect("parse");
    let revision = Revision::new(
        Some(parent.clone()),
        Hash::of(b"manifest"),
        Trace {
            summary: "first".to_owned(),
            ..Trace::default()
        },
    );
    let json = serde_json::to_string(&revision).expect("serialize");
    let decoded: Revision = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, revision);
    assert_eq!(decoded.parent, Some(parent));
}
