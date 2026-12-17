//! Public API tests for the core model.

use std::str::FromStr;

use serde_json::json;
use vcs::{ChangeId, Error, Hash, Manifest, Revision, Trace};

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
fn change_ids_are_ulids() {
    let id = ChangeId::new();
    assert_eq!(id.as_str().len(), 26);
    let parsed = ChangeId::from_str(id.as_str()).expect("parse");
    assert_eq!(parsed, id);
    let json = serde_json::to_string(&id).expect("serialize");
    assert_eq!(json, format!("\"{id}\""));
    let decoded: ChangeId = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, id);
}

#[test]
fn change_ids_canonicalize_to_uppercase() {
    let lower = ChangeId::from_str("01arz3ndektsv4rrffq69g5fav").expect("parse");
    assert_eq!(lower.as_str(), "01ARZ3NDEKTSV4RRFFQ69G5FAV");
}

#[test]
fn invalid_change_id_is_an_error() {
    let error = ChangeId::from_str("not-a-ulid").expect_err("not a ULID");
    assert!(matches!(error, Error::InvalidChangeId(value) if value == "not-a-ulid"));
    let error = serde_json::from_str::<ChangeId>("\"not-a-ulid\"").expect_err("not a ULID");
    assert!(error.to_string().contains("invalid change id"));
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

fn revision(parent: Option<Hash>, summary: &str) -> Revision {
    Revision::new(
        parent,
        Hash::of(b"manifest"),
        Trace {
            summary: summary.to_owned(),
            ..Trace::default()
        },
    )
}

#[test]
fn revision_round_trips_json() {
    let parent = Hash::of(b"parent revision");
    let revision = revision(Some(parent), "first");
    let json = serde_json::to_string(&revision).expect("serialize");
    let decoded: Revision = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(decoded, revision);
    assert_eq!(decoded.parent, Some(parent));
}

#[test]
fn revision_hash_is_the_hash_of_its_encoding() {
    let revision = revision(None, "first");
    let encoded = revision.encode().expect("encode");
    assert_eq!(revision.hash().expect("hash"), Hash::of(&encoded));
    assert_eq!(
        revision.hash().expect("hash"),
        revision.hash().expect("hash again")
    );
    let decoded: Revision = serde_json::from_slice(&encoded).expect("decode");
    assert_eq!(
        decoded.hash().expect("hash"),
        revision.hash().expect("hash")
    );
}

#[test]
fn revision_hash_covers_every_field() {
    let base = revision(Some(Hash::of(b"parent")), "first");
    let hash = base.hash().expect("hash");

    let mut other = base.clone();
    other.parent = Some(Hash::of(b"another parent"));
    assert_ne!(other.hash().expect("hash"), hash, "parent");

    let mut other = base.clone();
    other.manifest = Hash::of(b"another manifest");
    assert_ne!(other.hash().expect("hash"), hash, "manifest");

    let mut other = base.clone();
    other.trace.intent = Some("task-7".to_owned());
    assert_ne!(other.hash().expect("hash"), hash, "trace");

    // A rewrite keeps the change id but is a different revision.
    let mut rewritten = base.clone();
    rewritten.parent = None;
    assert_eq!(rewritten.change_id, base.change_id);
    assert_ne!(rewritten.hash().expect("hash"), hash, "rewrite");

    // The same content in a different change is a different revision.
    let mut other = base.clone();
    other.change_id = ChangeId::new();
    assert_ne!(other.hash().expect("hash"), hash, "change id");
}
