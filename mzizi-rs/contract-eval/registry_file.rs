//! Where a registry file is, from its name alone ("button.tsx").
//!
//! A file's directory says which node it is in, and a node can change. A suite that reads a
//! component's other builds asks for them by name. Included like `contract_eval.rs`, and test
//! support only.

use std::path::{Path, PathBuf};

/// The one file called `file` in `components/registry/<node>/`.
pub fn registry_file(file: &str) -> PathBuf {
    let registry = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../components/registry");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&registry)
        .unwrap_or_else(|e| panic!("cannot read {registry:?}: {e}"))
        .map(|node| node.expect("a node directory").path().join(file))
        .filter(|path| path.is_file())
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{file}: expected one file in {registry:?}, found {found:?}"
    );
    found.remove(0)
}
