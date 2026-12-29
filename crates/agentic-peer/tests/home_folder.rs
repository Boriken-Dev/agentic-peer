//! A home in a folder written before identities and trust were kept in a storage, and a home in a storage that is no folder.
#![allow(clippy::std_instead_of_core, clippy::std_instead_of_alloc)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use agentic_peer::home;
use cabuya::Error;
use cabuya::auth::{Identity, Method};
use coqui_peer::PeerId;
use coqui_peer::storage::{Access, Folder, Memory, Storage as _};

/// The files of a home written by agentic-peer at revision 90579581: `== PATH`, then the file; last, under `== ids`, whose
/// each key is. The keys were made for this test alone.
/// `{key}` stands for `PRIVATE KEY`, so that a search for keys left in a repository does not stop at these.
const WRITTEN: &str = include_str!("home_folder.txt");

/// The home of [`WRITTEN`] in a new directory.
struct Written {
    dir: PathBuf,
    files: BTreeMap<String, String>,
    ids: Vec<(String, PeerId)>,
}

impl Written {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("agentic-peer-folder-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut files = BTreeMap::new();
        for section in WRITTEN.split("== ").skip(1) {
            let (path, contents) = section.split_once('\n').unwrap();
            files.insert(path.to_owned(), contents.replace("{key}", "PRIVATE KEY"));
        }
        let ids = files
            .remove("ids")
            .unwrap()
            .lines()
            .map(|line| line.split_once(' ').unwrap())
            .map(|(whose, id)| (whose.to_owned(), id.parse().unwrap()))
            .collect();
        for (path, contents) in &files {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        Self { dir, files, ids }
    }

    /// The ids of `whose` keys, sorted as a store lists them.
    fn ids(&self, whose: &str) -> Vec<PeerId> {
        let mut ids: Vec<_> = self
            .ids
            .iter()
            .filter(|(key, _)| key == whose)
            .map(|(_, id)| *id)
            .collect();
        ids.sort();
        assert!(!ids.is_empty(), "{whose}");
        ids
    }

    fn assert_unchanged(&self) {
        for (path, contents) in &self.files {
            assert_eq!(&read(&self.dir.join(path)), contents, "{path}");
        }
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn a_folder_written_before_keeps_its_identities() {
    let written = Written::new("identities");
    let folder = Folder::at(&written.dir);
    let web = written.ids("webcrypto")[0];
    let noise = written.ids("noise")[0];

    assert_eq!(
        home::chosen_method_in(&folder).unwrap(),
        Some(Method::Noise)
    );
    let id = |method| home::identity_in(&folder, method).unwrap().peer_id();
    assert_eq!(id(None), noise);
    let file = written.dir.join(home::identity_file(Method::WebCrypto));
    assert_eq!(home::identity(Some(&file), None).unwrap().peer_id(), web);
    written.assert_unchanged();

    assert_eq!(id(Some(Method::WebCrypto)), web);
    assert_eq!(read(&written.dir.join(home::METHOD_FILE)), "webcrypto\n");
}

#[test]
fn a_folder_written_before_keeps_every_peer() {
    let written = Written::new("peers");
    let store = home::store(Some(&written.dir.join("peers"))).unwrap();

    assert_eq!(store.accepted().unwrap(), written.ids("accepted"));
    let waiting = store.waiting().unwrap();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].id, written.ids("waiting")[0]);
    assert_eq!(waiting[0].source, Some("192.0.2.7:40000".parse().unwrap()));
    let successors = store.successors().unwrap();
    assert_eq!(successors.len(), 1);
    let (announcing, next) = (successors[0].old, successors[0].new);
    assert_eq!(next, written.ids("successor")[0]);
    for removed in written.ids("removed") {
        assert!(!store.is_accepted(&removed));
        assert!(store.accepted_key(&removed).is_none());
        assert!(store.waiting_key(&removed).is_none());
    }
    written.assert_unchanged();

    // What changes now changes the same files.
    store.accept(&waiting[0].id).unwrap();
    let mut gone = store.remove(&announcing).unwrap();
    gone.sort();
    let mut both = vec![announcing, next];
    both.sort();
    assert_eq!(gone, both);
    let kept = |section: &str, id: &PeerId| {
        let file = format!("peers/peers/{section}/{}.pem", id.hex());
        written.dir.join(file).exists()
    };
    assert!(kept("accepted", &waiting[0].id));
    assert!(!kept("waiting", &waiting[0].id));
    assert!(!kept("accepted", &announcing));
    assert!(!kept("successors", &next));
}

#[test]
fn a_home_in_a_storage_of_the_programs_own_remembers_its_method() {
    let storage = Memory::default();
    assert_eq!(home::chosen_method_in(&storage).unwrap(), None);
    let made = home::identity_in(&storage, Some(Method::WebCrypto)).unwrap();
    let kept = Identity::read(&storage, home::identity_file(Method::WebCrypto));
    assert_eq!(kept.unwrap().unwrap().peer_id(), made.peer_id());
    assert_eq!(
        home::identity_in(&storage, None).unwrap().peer_id(),
        made.peer_id()
    );
    for record in [&b"something\n"[..], b"\xff"] {
        storage
            .replace(home::METHOD_FILE, record, Access::Default)
            .unwrap();
        assert!(matches!(
            home::identity_in(&storage, None),
            Err(Error::Identity(_))
        ));
    }
}
