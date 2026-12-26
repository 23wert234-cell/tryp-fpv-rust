//! The player's small files: options, records, ghosts, profile.
use crate::data_paths;
use std::path::{Path, PathBuf};
#[cfg(target_arch = "wasm32")]
use crate::platform::std;

/// Writes the whole file or leaves the old one as it is.
pub fn put(p: &Path, b: impl AsRef<[u8]>) -> std::io::Result<()> {
    #[cfg(target_arch = "wasm32")]
    return std::fs::write(p, b);
    #[cfg(not(target_arch = "wasm32"))]
    {
        // (a link stays a link)
        let p = std::fs::canonicalize(p).unwrap_or(p.into());
        let mut new = p.clone().into_os_string();
        new.push(".tmp");
        match std::fs::write(&new, &b).and_then(|_| std::fs::rename(&new, &p)) {
            // the file may be written, but nothing else in its folder
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => std::fs::write(&p, b),
            Err(e) => {
                let _ = std::fs::remove_file(&new);
                Err(e)
            }
            ok => ok,
        }
    }
}

/// Writes one of the player's files where that is possible, and says where.
pub fn write(name: &str, b: impl AsRef<[u8]>) -> Option<PathBuf> {
    data_paths(name).into_iter().find(|p| put(p, &b).is_ok())
}

#[cfg(test)]
thread_local! {
    /// where a test keeps its files, instead of beside the program
    pub static HERE: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// A new empty folder that the files of this test go to.
#[cfg(test)]
pub fn test_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("bosco-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    HERE.set(Some(d.clone()));
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    /// Writes with `save` over a file that has a second name. What the second
    /// name shows afterwards is what a crash or a full disk in the middle of
    /// it would have left.
    fn kept(name: &str, save: impl Fn()) {
        let dir = test_dir(name);
        let (p, other) = (dir.join(name), dir.join("other"));
        save();
        let before = std::fs::read(&p).unwrap_or_else(|e| panic!("{name}: {e}"));
        std::fs::write(&p, b"the old file").unwrap();
        std::fs::hard_link(&p, &other).unwrap();
        save();
        assert_eq!(std::fs::read(&p).unwrap(), before, "{name}");
        assert_eq!(std::fs::read(&other).unwrap(), b"the old file", "{name} is emptied before it is written");
    }

    #[test]
    fn no_save_empties_the_old_file_first() {
        kept("options.json", || save_opts(&opts_defaults()));
        kept("leaderboard.json", || save_board(&Leaderboard::default()));
        kept("ghost_A_B.json", || save_ghost(&Ghost { course: "A/B".into(), ..Default::default() }));
        kept("custom_course.json", || save_custom_shapes(&[0, 3]));
        let p = { test_dir("profile"); net::Profile::load() };
        kept("multiplayer.json", || p.save());
    }

    /// One bad value costs that value, not all the others.
}
