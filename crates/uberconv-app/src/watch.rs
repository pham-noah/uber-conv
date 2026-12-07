//! Watching a folder: new files that land in it join the queue and convert.
//!
//! The OS watcher only produces paths; deciding which of them are worth adding
//! is [`wanted`], kept separate and pure so it can be tested without a filesystem
//! event ever firing.

use std::path::Path;

use async_channel::Receiver;
use notify::{RecursiveMode, Watcher};
use uberconv_core::Format;

/// A live watch: keep it alive for as long as the folder should be watched, and
/// read candidate paths off `rx`.
pub struct Watch {
    _watcher: notify::RecommendedWatcher,
    pub rx: Receiver<std::path::PathBuf>,
    pub dir: std::path::PathBuf,
}

/// Start watching `dir` (and only `dir`, not its subfolders: a recursive watch on
/// a big tree costs events nobody asked for).
pub fn start(dir: &Path) -> notify::Result<Watch> {
    let (tx, rx) = async_channel::unbounded();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        let Ok(event) = res else { return };
        if !matches!(
            event.kind,
            notify::EventKind::Create(_)
                | notify::EventKind::Modify(notify::event::ModifyKind::Data(_))
        ) {
            return;
        }
        for path in event.paths {
            // A closed channel means the app stopped watching; nothing to do.
            let _ = tx.send_blocking(path);
        }
    })?;
    watcher.watch(dir, RecursiveMode::NonRecursive)?;
    Ok(Watch {
        _watcher: watcher,
        rx,
        dir: dir.to_path_buf(),
    })
}

/// One spelling for a path, so the same file always compares equal.
///
/// Windows treats `C:\\Shots` and `c:/shots` as one folder, but the strings
/// differ: `Path::join` writes backslashes, while `notify` hands back the folder
/// exactly as it was watched (often with forward slashes). Lowercase and unify
/// the separators, or an output is never recognised as one of our own.
pub fn key(path: &Path) -> String {
    let s = path.to_string_lossy().replace('/', "\\").to_lowercase();
    match s.strip_prefix("\\\\?\\") {
        Some(rest) => rest.to_string(),
        None => s,
    }
}

/// Is this a file worth queueing?
///
/// Watchers are noisy: a single copy fires create-plus-modify, folders fire too,
/// and half-written downloads show up under their final name. Everything that
/// isn't a finished file of a format we know is dropped here.
pub fn wanted(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    // Editors and downloaders write dotfiles and sidecars next to the real thing.
    if name.starts_with('.') || name.starts_with("~$") {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    if [".part", ".partial", ".tmp", ".crdownload", ".download"]
        .iter()
        .any(|junk| lower.ends_with(junk))
    {
        return false;
    }
    // A folder called "holiday.png" is not a PNG; only regular files count.
    if !path.is_file() {
        return false;
    }
    Format::from_path(path).is_some()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_folders_own_output_is_recognised_however_it_is_spelled() {
        // The real case: watch a folder, let output land in the same folder.
        // `output_path` joins with `\\`, the watcher reports `/` — same file.
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("shot.png");
        std::fs::write(&input, b"x").unwrap();
        let mut claimed = std::collections::HashSet::new();
        let out = crate::files::output_path(
            &input,
            Format::Jpeg,
            &crate::settings::OutputMode::NextToSource,
            false,
            &mut claimed,
            None,
        );
        let watched = std::path::PathBuf::from(out.to_string_lossy().replace('\\', "/"));
        assert_eq!(key(&out), key(&watched), "same file, two spellings");
        // Case differs between what the user typed and what the disk says.
        let shouted = std::path::PathBuf::from(out.to_string_lossy().to_uppercase());
        assert_eq!(key(&shouted), key(&out));
    }

    #[test]
    fn only_known_finished_files_are_wanted() {
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("photo.png");
        fs::write(&photo, b"x").unwrap();
        assert!(wanted(&photo));

        // Half-written and editor scratch files are not real inputs yet.
        for junk in [
            "photo.png.part",
            "photo.png.crdownload",
            ".photo.png",
            "~$photo.png",
        ] {
            let p = dir.path().join(junk);
            fs::write(&p, b"x").unwrap();
            assert!(!wanted(&p), "{junk} should be ignored");
        }
        // Unknown formats are not ours to convert.
        let other = dir.path().join("notes.xyz");
        fs::write(&other, b"x").unwrap();
        assert!(!wanted(&other));
        // A folder with a format's name is still a folder.
        let folder = dir.path().join("holiday.png");
        fs::create_dir(&folder).unwrap();
        assert!(!wanted(&folder));
        // Gone between the event and the check.
        assert!(!wanted(&dir.path().join("missing.jpg")));
    }
}
