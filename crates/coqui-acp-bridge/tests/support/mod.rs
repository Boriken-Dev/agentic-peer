//! What the tests share: the library's commands behind a command line, built beside the tests.
#![allow(dead_code)]

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

/// The `bridge` example, `target/debug/examples/bridge`, built once for the run.
pub fn bridge() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let status = Command::new(env!("CARGO"))
                .args(["build", "-p", "coqui-acp-bridge", "--example", "bridge"])
                .status()
                .unwrap();
            assert!(status.success());
            // The test binary is in `<profile>/deps/`, or in `<profile>/build/<crate>/<hash>/out/` on newer
            // cargo; either way the profile folder is the parent of that `deps` or `build` folder.
            let exe = std::env::current_exe().unwrap();
            let profile = exe
                .ancestors()
                .skip(1)
                .find(|dir| {
                    dir.file_name()
                        .is_some_and(|name| name == "deps" || name == "build")
                })
                .and_then(|dir| dir.parent())
                .expect("a test binary is under target/<profile>");
            profile
                .join("examples")
                .join(format!("bridge{}", std::env::consts::EXE_SUFFIX))
        })
        .clone()
}
