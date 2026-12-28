use super::support::{TestResult, to_string};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const HASH: &str = "75a2a855c10c368b6aa6b5ba8f82259d882e9797cda345acc394ee3405474f61";
const ROOT: &str = env!("CARGO_MANIFEST_DIR");

pub(super) fn source() -> TestResult<String> {
    let mut paths = fs::read_dir(Path::new(ROOT).join("tests/fixtures/requirements"))
        .map_err(to_string)?
        .map(|entry| entry.map(|file| file.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_string)?;
    paths.sort();
    let mut html = String::new();
    for path in paths {
        html.push_str(&fs::read_to_string(path).map_err(to_string)?);
    }
    let digest: String = Sha256::digest(html.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if digest != HASH {
        return Err("assembled requirements fixture SHA mismatch".into());
    }
    Ok(html)
}

/* WHY: 診断用のマニフェストとChromeに同じパスを渡し、並行実行時の上書きを防ぐ。 */
pub(super) fn path() -> TestResult<PathBuf> {
    let folder = Path::new(ROOT).join("tmp/html-fixtures").join(HASH);
    let target = folder.join("anonymized-requirements.html");
    let html = source()?;
    fs::create_dir_all(&folder).map_err(to_string)?;
    if !target.try_exists().map_err(to_string)? {
        let mut file = tempfile::NamedTempFile::new_in(folder).map_err(to_string)?;
        file.write_all(html.as_bytes()).map_err(to_string)?;
        if let Err(error) = file.persist_noclobber(&target)
            && error.error.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(error.to_string());
        }
    }
    let meta = target.symlink_metadata().map_err(to_string)?;
    if !meta.is_file() || fs::read_to_string(&target).map_err(to_string)? != html {
        return Err("materialized requirements fixture differs from source".into());
    }
    target.canonicalize().map_err(to_string)
}
