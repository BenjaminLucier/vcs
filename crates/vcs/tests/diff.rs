//! Public API tests for manifest diffing.

use vcs::{Change, Hash, Manifest};

fn manifest(entries: &[(&str, &[u8])]) -> Manifest {
    let mut manifest = Manifest::new();
    for (path, bytes) in entries {
        manifest.insert(*path, Hash::of(bytes));
    }
    manifest
}

#[test]
fn diff_reports_added_removed_and_modified_sorted_by_path() {
    let old = manifest(&[("README.md", b"old"), ("src/lib.rs", b"gone")]);
    let new = manifest(&[("README.md", b"new"), ("src/main.rs", b"added")]);
    let changes = vcs::diff::diff(&old, &new);
    assert_eq!(changes.len(), 3);

    assert!(matches!(
        &changes[0],
        Change::Modified { path, old, new }
            if path == "README.md" && *old == Hash::of(b"old") && *new == Hash::of(b"new")
    ));
    assert!(matches!(
        &changes[1],
        Change::Removed { path, hash } if path == "src/lib.rs" && *hash == Hash::of(b"gone")
    ));
    assert!(matches!(
        &changes[2],
        Change::Added { path, hash } if path == "src/main.rs" && *hash == Hash::of(b"added")
    ));
    assert_eq!(changes[0].path(), "README.md");
}

#[test]
fn diff_is_empty_for_identical_manifests() {
    let manifest = manifest(&[("a.txt", b"same")]);
    assert_eq!(vcs::diff::diff(&manifest, &manifest), Vec::new());
}
