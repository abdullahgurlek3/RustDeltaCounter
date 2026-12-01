use crate::codec::{decode_key_delta, encode_key_delta};
use crate::multikey::KeyDelta;
use std::fs::{self, File};
use std::io::{Error, ErrorKind, Result, Write};
use std::path::Path;

pub fn load_snapshot(path: &Path) -> Option<KeyDelta> {
    let bytes = fs::read(path).ok()?;
    decode_key_delta(&bytes).ok()
}

pub fn save_snapshot(path: &Path, state: &KeyDelta) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let bytes = encode_key_delta(state).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("tmp");
    let mut file = File::create(&tmp)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_roundtrip() {
        let path = std::env::temp_dir().join("rust_delta_counter_test.snap");
        let state = vec![(0, vec![(1, 100), (2, 250)])];
        save_snapshot(&path, &state).unwrap();
        assert_eq!(load_snapshot(&path).unwrap(), state);
        let _ = fs::remove_file(&path);
    }
}
