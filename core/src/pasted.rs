//! Images pasted into a terminal (H4). The clipboard's bytes go to a temp file whose path is
//! pasted for the agent (Claude Code and Codex both attach an image path as an image). The OS
//! temp dir keeps the path free of spaces (macOS's data dir has one) and clears itself.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_BYTES: usize = 40 * 1024 * 1024;
const KEEP: Duration = Duration::from_secs(24 * 3600);

pub fn dir() -> PathBuf {
    std::env::temp_dir().join("hotswap-pasted")
}

/// Write `bytes` as a new image file and return its path. Older pastes are cleared out.
pub fn save(bytes: &[u8], ext: &str) -> io::Result<PathBuf> {
    save_in(&dir(), bytes, ext)
}

pub fn save_in(dir: &std::path::Path, bytes: &[u8], ext: &str) -> io::Result<PathBuf> {
    if bytes.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the clipboard image was empty"));
    }
    if bytes.len() > MAX_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the image is over 40 MB"));
    }
    let ext = match ext {
        "jpg" | "jpeg" => "jpg",
        "gif" => "gif",
        "webp" => "webp",
        _ => "png",
    };
    std::fs::create_dir_all(dir)?;
    prune(dir);
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let path = dir.join(format!("paste-{ms}.{ext}"));
    std::fs::write(&path, bytes)?;
    Ok(path)
}

fn prune(dir: &std::path::Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age > KEEP);
        if old && e.file_name().to_string_lossy().starts_with("paste-") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_with_a_known_extension_and_rejects_empty() {
        let dir = std::env::temp_dir().join(format!("hs-pasted-{}", std::process::id()));
        let p = save_in(&dir, b"\x89PNG", "weird").unwrap();
        assert!(p.to_string_lossy().ends_with(".png") && p.exists());
        assert!(save_in(&dir, b"x", "jpeg").unwrap().to_string_lossy().ends_with(".jpg"));
        assert!(save_in(&dir, b"", "png").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
