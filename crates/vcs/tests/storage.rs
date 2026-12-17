//! Public API tests for local storage, worktree scanning and manifest diffing.

use std::fs;

use tempfile::tempdir;
use vcs::{
    Error, Hash, LocalStore, Manifest, ManifestStore, ObjectStore, Revision, RevisionId,
    RevisionStore, Trace, VCS_DIR, read_worktree, snapshot_worktree,
};

#[test]
fn init_open_discover_and_object_store() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    let store = LocalStore::init(root).expect("init");
    assert!(root.join(VCS_DIR).join("objects").is_dir());
    assert!(root.join(VCS_DIR).join("revisions").is_dir());
    assert_eq!(store.root(), root);

    LocalStore::open(root).expect("open");
    let nested = root.join("a/b");
    fs::create_dir_all(&nested).expect("create nested");
    let found = LocalStore::discover(&nested).expect("discover");
    assert_eq!(found.root(), root);

    let hash = store.put(b"hello").expect("put");
    assert_eq!(hash, Hash::of(b"hello"));
    assert!(store.contains(&hash).expect("contains"));
    assert_eq!(store.get(&hash).expect("get"), b"hello");
    // Putting the same content again is a no-op.
    assert_eq!(store.put(b"hello").expect("put again"), hash);

    let missing = Hash::of(b"missing");
    assert!(!store.contains(&missing).expect("contains"));
    assert!(matches!(
        store.get(&missing),
        Err(Error::ObjectNotFound(found)) if found == missing
    ));
}

#[test]
fn missing_repository_is_an_error() {
    let dir = tempdir().expect("tempdir");
    assert!(matches!(
        LocalStore::open(dir.path()),
        Err(Error::NotARepository(_))
    ));
    assert!(matches!(
        LocalStore::discover(dir.path()),
        Err(Error::NotARepository(_))
    ));
}

#[test]
fn manifests_and_revisions_round_trip() {
    let dir = tempdir().expect("tempdir");
    let store = LocalStore::init(dir.path()).expect("init");

    let mut manifest = Manifest::new();
    manifest.insert("a.txt", store.put(b"a").expect("put"));
    let manifest_hash = store.put_manifest(&manifest).expect("put manifest");
    assert_eq!(
        manifest_hash,
        Hash::of(serde_json::to_vec(&manifest).expect("encode"))
    );
    assert_eq!(
        store.get_manifest(&manifest_hash).expect("get manifest"),
        manifest
    );

    assert_eq!(store.head().expect("head"), None);
    let revision = Revision {
        id: RevisionId::new(),
        parent: None,
        manifest: manifest_hash,
        trace: Trace {
            summary: "first".to_owned(),
            ..Trace::default()
        },
    };
    store.put_revision(&revision).expect("put revision");
    store.set_head(&revision.id).expect("set head");
    assert_eq!(store.head().expect("head"), Some(revision.id.clone()));
    assert_eq!(
        store.get_revision(&revision.id).expect("get revision"),
        revision
    );

    let missing: RevisionId = "01ARZ3NDEKTSV4RRFFQ69G5FAV".parse().expect("ULID");
    assert!(matches!(
        store.get_revision(&missing),
        Err(Error::RevisionNotFound(id)) if id == missing
    ));
}

#[test]
fn worktree_scan_respects_ignore_and_skips_internal_dirs() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    let store = LocalStore::init(root).expect("init");

    fs::create_dir_all(root.join("src")).expect("src dir");
    fs::write(root.join("src/main.rs"), b"fn main() {}").expect("main");
    fs::write(root.join("src/lib.rs"), b"pub fn answer() -> u32 { 42 }").expect("lib");
    fs::write(root.join(".gitignore"), b"ignored.txt\n/out\n").expect("gitignore");
    fs::write(root.join(".vcsignore"), b"*.tmp\n").expect("vcsignore");
    fs::write(root.join("ignored.txt"), b"ignored").expect("ignored");
    fs::create_dir_all(root.join("out")).expect("out dir");
    fs::write(root.join("out/a"), b"ignored").expect("out file");
    fs::write(root.join("scratch.tmp"), b"ignored").expect("tmp file");
    fs::create_dir_all(root.join(".git")).expect("git dir");
    fs::write(root.join(".git/HEAD"), b"ref: refs/heads/main\n").expect("git head");

    let manifest = snapshot_worktree(root, &store).expect("snapshot");
    let paths = manifest.iter().map(|(path, _)| path).collect::<Vec<_>>();
    assert_eq!(
        paths,
        vec![".gitignore", ".vcsignore", "src/lib.rs", "src/main.rs"]
    );

    let main_hash = manifest.get("src/main.rs").expect("main hash");
    assert!(store.contains(main_hash).expect("contains"));
    assert_eq!(store.get(main_hash).expect("get main"), b"fn main() {}");

    // Reading does not store new objects and produces the same manifest.
    fs::write(root.join("README.md"), b"# vcs").expect("readme");
    let readme_hash = Hash::of(b"# vcs");
    assert!(!store.contains(&readme_hash).expect("contains"));
    let read = read_worktree(root).expect("read");
    assert_eq!(read.get("README.md"), Some(&readme_hash));
    assert!(!store.contains(&readme_hash).expect("contains"));
}
