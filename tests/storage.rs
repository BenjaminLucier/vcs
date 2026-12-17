//! Public API tests for local storage, worktree scanning and manifest diffing.

use std::fs;

use tempfile::tempdir;
use vcs::{
    Error, Hash, LocalStore, Manifest, ManifestStore, ObjectStore, Revision, RevisionStore, Trace,
    VCS_DIR, read_worktree, snapshot_worktree,
};

#[test]
fn init_open_discover_and_object_store() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path();
    let store = LocalStore::init(root).expect("init");
    assert!(root.join(VCS_DIR).join("objects").is_dir());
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
    let first = Revision::new(
        None,
        manifest_hash,
        Trace {
            summary: "first".to_owned(),
            ..Trace::default()
        },
    );
    let first_hash = store.put_revision(&first).expect("put revision");
    assert_eq!(first_hash, first.hash().expect("hash"));
    assert!(store.contains(&first_hash).expect("contains"));
    store.set_head(&first_hash).expect("set head");
    assert_eq!(store.head().expect("head"), Some(first_hash));
    assert_eq!(
        store.get_revision(&first_hash).expect("get revision"),
        first
    );

    let second = Revision::new(Some(first_hash), manifest_hash, Trace::default());
    let second_hash = store.put_revision(&second).expect("put revision");
    store.set_head(&second_hash).expect("set head");
    let head = store.head().expect("head").expect("a head");
    let parent = store.get_revision(&head).expect("get head").parent;
    assert_eq!(parent, Some(first_hash));

    let missing = Hash::of(b"no such revision");
    assert!(matches!(
        store.get_revision(&missing),
        Err(Error::RevisionNotFound(hash)) if hash == missing
    ));
}

#[test]
fn altered_objects_are_detected_on_read() {
    let dir = tempdir().expect("tempdir");
    let store = LocalStore::init(dir.path()).expect("init");
    let revision = Revision::new(None, store.put(b"{}").expect("put"), Trace::default());
    let hash = store.put_revision(&revision).expect("put revision");

    // Rewrite the stored revision in place, as an editor or a bad disk might.
    let hex = hash.to_hex();
    let path = dir
        .path()
        .join(VCS_DIR)
        .join("objects")
        .join(&hex[..2])
        .join(&hex[2..]);
    let mut altered = revision.clone();
    altered.trace.summary = "rewritten history".to_owned();
    fs::write(&path, altered.encode().expect("encode")).expect("overwrite");

    assert!(matches!(store.get(&hash), Err(Error::CorruptObject(found)) if found == hash));
    assert!(matches!(
        store.get_revision(&hash),
        Err(Error::CorruptObject(found)) if found == hash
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
