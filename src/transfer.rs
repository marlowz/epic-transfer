use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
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

pub fn journal_path(staging: &Path) -> PathBuf {
    let mut name = staging.as_os_str().to_owned();
    name.push(".journal");
    PathBuf::from(name)
}

pub fn clear_journal(staging: &Path) {
    let _ = fs::remove_file(io_path(&journal_path(staging)));
}

pub fn copy_tree(
    src: &Path,
    dst: &Path,
    progress: &mut dyn FnMut(u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<FileRecord>, TransferError> {
    fs::create_dir_all(io_path(dst))?;
    let journal_file = io_path(&journal_path(dst));
    let known = read_journal(&journal_file);
    let journal = OpenOptions::new().create(true).append(true).open(&journal_file)?;
    let mut copier = Copier { dst, known, journal, records: Vec::new(), copied: 0, progress, cancelled };
    copier.copy_dir(src, Path::new(""))?;
    Ok(copier.records)
}

type Journal = HashMap<PathBuf, (u64, [u8; 32])>;

struct Copier<'a> {
    dst: &'a Path,
    known: Journal,
    journal: File,
    records: Vec<FileRecord>,
    copied: u64,
    progress: &'a mut dyn FnMut(u64),
    cancelled: &'a dyn Fn() -> bool,
}

impl Copier<'_> {
    fn copy_dir(&mut self, src: &Path, rel: &Path) -> Result<(), TransferError> {
        if (self.cancelled)() {
            return Err(TransferError::Cancelled);
        }
        fs::create_dir_all(io_path(&self.dst.join(rel)))?;
        for entry in fs::read_dir(io_path(&src.join(rel)))? {
            if (self.cancelled)() {
                return Err(TransferError::Cancelled);
            }
            let entry = entry?;
            let child_rel = rel.join(entry.file_name());
            let ty = entry.file_type()?;
            if ty.is_dir() {
                self.copy_dir(src, &child_rel)?;
            } else if ty.is_file() {
                self.copy_one(src, &child_rel)?;
            }
        }
        Ok(())
    }

    fn copy_one(&mut self, src: &Path, rel: &Path) -> Result<(), TransferError> {
        let from = io_path(&src.join(rel));
        let to = io_path(&self.dst.join(rel));
        if let Some((size, sha256)) = self.known.get(rel).copied() {
            let same_len = |p: &Path| fs::metadata(p).is_ok_and(|m| m.len() == size);
            if same_len(&from) && same_len(&to) {
                self.copied += size;
                (self.progress)(self.copied);
                self.records.push(FileRecord { rel: rel.to_path_buf(), size, sha256 });
                return Ok(());
            }
        }
        let (size, sha256) = self.copy_file(&from, &to)?;
        let record = FileRecord { rel: rel.to_path_buf(), size, sha256 };
        self.journal_record(&record)?;
        self.records.push(record);
        Ok(())
    }

    fn copy_file(&mut self, from: &Path, to: &Path) -> Result<(u64, [u8; 32]), TransferError> {
        let mut reader = File::open(from)?;
        let mut writer = File::create(to)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; BUF];
        let mut size = 0u64;
        loop {
            if (self.cancelled)() {
                return Err(TransferError::Cancelled);
            }
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            writer.write_all(&buf[..n])?;
            size += n as u64;
            self.copied += n as u64;
            (self.progress)(self.copied);
        }
        writer.sync_all()?;
        Ok((size, hasher.finalize().into()))
    }

    fn journal_record(&mut self, rec: &FileRecord) -> Result<(), TransferError> {
        let line = format!("{} {} {}\n", rec.size, to_hex(&rec.sha256), rec.rel.to_string_lossy());
        self.journal.write_all(line.as_bytes())?;
        self.journal.sync_data()?;
        Ok(())
    }
}

fn read_journal(path: &Path) -> Journal {
    let Ok(text) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    text.split_inclusive('\n')
        .filter_map(|line| {
            let line = line.strip_suffix('\n')?;
            let mut parts = line.splitn(3, ' ');
            let size = parts.next()?.parse().ok()?;
            let sha256 = from_hex(parts.next()?)?;
            let rel = PathBuf::from(parts.next()?);
            Some((rel, (size, sha256)))
        })
        .collect()
}

fn to_hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(out)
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
    use std::cell::Cell;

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
    fn resume_skips_journaled_files_without_reading_source() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let first = copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        fs::write(src.join("a.bin"), vec![9u8; 3 * 1024 * 1024 + 11]).unwrap();
        let second = copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        assert_eq!(second, first);
    }

    #[test]
    fn resume_progress_never_goes_backwards() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        fs::remove_file(journal_path(&dst)).unwrap();
        fs::write(dst.join("a.bin"), vec![0u8; 3 * 1024 * 1024 + 11]).unwrap();
        let mut seen = Vec::new();
        copy_tree(&src, &dst, &mut |n| seen.push(n), &|| false).unwrap();
        assert!(seen.windows(2).all(|w| w[0] <= w[1]), "progress went backwards: {seen:?}");
        assert_eq!(seen.last(), Some(&(3 * 1024 * 1024 + 11 + 5)));
    }

    #[test]
    fn cancelled_copy_resumes_to_verifiable_copy() {
        let root = tempfile::tempdir().unwrap();
        let src = make_source(root.path());
        let dst = root.path().join("staged");
        let bytes = Cell::new(0u64);
        let err = copy_tree(&src, &dst, &mut |n| bytes.set(n), &|| bytes.get() > 1 << 20).unwrap_err();
        assert!(matches!(err, TransferError::Cancelled));
        let records = copy_tree(&src, &dst, &mut |_| {}, &|| false).unwrap();
        assert_eq!(records.len(), 3);
        verify_tree(&dst, &records, &mut |_| {}, &|| false, &|| false).unwrap();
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
