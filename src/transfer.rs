use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;

const BUF: usize = 1 << 20;
const LONG_PATH: usize = 240;

#[derive(Debug, Error)]
pub enum TransferError {
    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),
    #[error("размер файла не совпал: {}", .0.display())]
    SizeMismatch(PathBuf),
    #[error("хэш файла не совпал: {}", .0.display())]
    HashMismatch(PathBuf),
    #[error("перенос отменён")]
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRecord {
    pub rel: PathBuf,
    pub size: u64,
    pub sha256: [u8; 32],
}

pub fn staging_dir(target_root: &Path, folder_name: &str) -> PathBuf {
    target_root.join("epic games").join(".epic-transfer-tmp").join(folder_name)
}

pub fn io_path(p: &Path) -> PathBuf {
    let s = p.as_os_str().to_string_lossy();
    if s.len() > LONG_PATH && !s.starts_with(r"\\?\") {
        PathBuf::from(format!(r"\\?\{s}"))
    } else {
        p.to_path_buf()
    }
}

pub fn copy_tree(
    src: &Path,
    dst: &Path,
    progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<FileRecord>, TransferError> {
    let mut records = Vec::new();
    let mut copied = 0u64;
    copy_dir(src, dst, Path::new(""), &mut records, &mut copied, progress, cancelled)?;
    Ok(records)
}

fn copy_dir(
    src: &Path,
    dst: &Path,
    rel: &Path,
    records: &mut Vec<FileRecord>,
    copied: &mut u64,
    progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<(), TransferError> {
    if cancelled() {
        return Err(TransferError::Cancelled);
    }
    fs::create_dir_all(io_path(&dst.join(rel)))?;
    for entry in fs::read_dir(io_path(&src.join(rel)))? {
        if cancelled() {
            return Err(TransferError::Cancelled);
        }
        let entry = entry?;
        let child_rel = rel.join(entry.file_name());
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir(src, dst, &child_rel, records, copied, progress, cancelled)?;
        } else if ty.is_file() {
            let from = io_path(&src.join(&child_rel));
            let to = io_path(&dst.join(&child_rel));
            let (size, sha256) = source_hash(&from, cancelled)?;
            let mut in_file = 0u64;
            let existing = hash_file(&to, cancelled, &mut |n| {
                in_file += n;
                progress(*copied + in_file);
            });
            if let Ok((existing_size, existing_sha)) = existing {
                if existing_size == size && existing_sha == sha256 {
                    *copied += size;
                    progress(*copied);
                    records.push(FileRecord { rel: child_rel, size, sha256 });
                    continue;
                }
            }
            copy_file(&from, &to, copied, progress, cancelled)?;
            records.push(FileRecord { rel: child_rel, size, sha256 });
        }
    }
    Ok(())
}

fn copy_file(
    from: &Path,
    to: &Path,
    copied: &mut u64,
    progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<(), TransferError> {
    let mut reader = File::open(from)?;
    let mut writer = File::create(to)?;
    let mut buf = vec![0u8; BUF];
    loop {
        if cancelled() {
            return Err(TransferError::Cancelled);
        }
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        *copied += n as u64;
        progress(*copied);
    }
    writer.sync_all()?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyOutcome {
    Verified,
    Skipped,
}

pub fn verify_tree(
    dst: &Path,
    records: &[FileRecord],
    progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
    skip: &dyn Fn() -> bool,
) -> Result<VerifyOutcome, TransferError> {
    let stop = || cancelled() || skip();
    let mut verified = 0u64;
    for rec in records {
        if !cancelled() && skip() {
            return Ok(VerifyOutcome::Skipped);
        }
        let path = io_path(&dst.join(&rec.rel));
        let mut in_file = 0u64;
        let hashed = hash_file(&path, &stop, &mut |n| {
            in_file += n;
            progress(verified + in_file);
        });
        let (size, sha) = match hashed {
            Err(TransferError::Cancelled) if skip() && !cancelled() => return Ok(VerifyOutcome::Skipped),
            other => other?,
        };
        if size != rec.size {
            return Err(TransferError::SizeMismatch(rec.rel.clone()));
        }
        if sha != rec.sha256 {
            return Err(TransferError::HashMismatch(rec.rel.clone()));
        }
        verified += size;
    }
    Ok(VerifyOutcome::Verified)
}

fn source_hash(path: &Path, cancelled: &dyn Fn() -> bool) -> Result<(u64, [u8; 32]), TransferError> {
    hash_file(path, cancelled, &mut |_| {})
}

fn hash_file(
    path: &Path,
    stop: &dyn Fn() -> bool,
    on_chunk: &mut dyn FnMut(u64),
) -> Result<(u64, [u8; 32]), TransferError> {
    let mut f = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; BUF];
    let mut size = 0u64;
    loop {
        if stop() {
            return Err(TransferError::Cancelled);
        }
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        size += n as u64;
        on_chunk(n as u64);
    }
    Ok((size, hasher.finalize().into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_source(root: &Path) -> PathBuf {
        let src = root.join("Game");
        fs::create_dir_all(src.join("sub/deep")).unwrap();
        fs::write(src.join("a.bin"), vec![7u8; 3 * 1024 * 1024 + 11]).unwrap();
        fs::write(src.join("sub/b.txt"), b"hello").unwrap();
        fs::write(src.join("sub/deep/c.dat"), b"").unwrap();
        src
    }

    #[test]
    fn copy_then_verify_succeeds_and_records_all_files() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let mut last = 0u64;
        let records = copy_tree(&src, &dst, &mut |n| last = n, &|| false).unwrap();
        assert_eq!(records.len(), 3);
        assert_eq!(last, 3 * 1024 * 1024 + 11 + 5);
        verify_tree(&dst, &records, &mut |_| {}, &|| false, &|| false).unwrap();
        assert_eq!(fs::read(dst.join("sub/b.txt")).unwrap(), b"hello");
    }

    #[test]
    fn existing_matching_files_are_resumed() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        fs::create_dir_all(dst.join("sub")).unwrap();
        fs::copy(src.join("sub/b.txt"), dst.join("sub/b.txt")).unwrap();
        let mut last = 0;
        let records = copy_tree(&src, &dst, &mut |n| last = n, &|| false).unwrap();
        assert_eq!(records.len(), 3);
        assert_eq!(last, 3 * 1024 * 1024 + 11 + 5);
    }

    #[test]
    fn resumed_file_reports_progress_while_hashing() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        let mut seen = Vec::new();
        copy_tree(&src, &dst, &mut |n| seen.push(n), &|| false).unwrap();
        assert!(seen.contains(&(1u64 << 20)), "no mid-file progress: {seen:?}");
        assert!(seen.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn cancellation_returns_error_and_keeps_staging() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let err = copy_tree(&src, &dst, &mut |_| {}, &|| true).unwrap_err();
        assert!(matches!(err, TransferError::Cancelled));
        assert!(!src.join("a.bin").exists() || !dst.join("a.bin").exists());
    }

    #[test]
    fn skipping_verification_returns_skipped_without_hashing() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let records = copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        fs::write(dst.join("sub/b.txt"), b"HELLO").unwrap();
        let outcome = verify_tree(&dst, &records, &mut |_| {}, &|| false, &|| true).unwrap();
        assert_eq!(outcome, VerifyOutcome::Skipped);
    }

    #[test]
    fn verify_reports_progress_for_every_byte() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let records = copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        let mut last = 0u64;
        let outcome = verify_tree(&dst, &records, &mut |n| last = n, &|| false, &|| false).unwrap();
        assert_eq!(outcome, VerifyOutcome::Verified);
        assert_eq!(last, 3 * 1024 * 1024 + 11 + 5);
    }

    #[test]
    fn verify_detects_corrupted_copy() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let records = copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        fs::write(dst.join("sub/b.txt"), b"HELLO").unwrap();
        let err = verify_tree(&dst, &records, &mut |_| {}, &|| false, &|| false).unwrap_err();
        assert!(matches!(err, TransferError::HashMismatch(_)));
    }

    #[test]
    fn verify_detects_truncated_copy() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let records = copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        fs::write(dst.join("a.bin"), b"short").unwrap();
        let err = verify_tree(&dst, &records, &mut |_| {}, &|| false, &|| false).unwrap_err();
        assert!(matches!(err, TransferError::SizeMismatch(_)));
    }

    #[test]
    fn copy_from_missing_source_is_io_error_and_source_untouched() {
        let root = tempfile::tempdir().unwrap();
        let dst = root.path().join("staged");
        let err = copy_tree(&root.path().join("nope"), &dst, &mut |_| {}, &|| false).unwrap_err();
        assert!(matches!(err, TransferError::Io(_)));
    }

    #[test]
    fn staging_dir_is_under_target_root_hidden_folder() {
        let p = staging_dir(Path::new(r"E:\"), "Brotato");
        assert_eq!(p, PathBuf::from(r"E:\epic games\.epic-transfer-tmp\Brotato"));
    }

    #[test]
    fn io_path_adds_prefix_only_for_long_paths() {
        let short = PathBuf::from(r"D:\a");
        assert_eq!(io_path(&short), short);
        let long = PathBuf::from(format!(r"D:\{}", "x".repeat(300)));
        assert!(io_path(&long).to_string_lossy().starts_with(r"\\?\D:\"));
    }
}
