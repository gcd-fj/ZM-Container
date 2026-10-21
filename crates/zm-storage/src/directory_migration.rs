//! Copy legacy application files once, retaining the source and newer destination files.
use crate::private_file::{atomic_write, ensure_private_dir};
use std::{fs, io, path::Path};

pub(crate) fn migrate(
    source: &Path,
    target: &Path,
    marker: &Path,
    entries: &[&str],
) -> io::Result<()> {
    if marker.try_exists()? || !source.try_exists()? {
        return Ok(());
    }
    for entry in entries {
        let source = source.join(entry);
        if source.try_exists()? {
            copy_missing(&source, &target.join(entry))?;
        }
    }
    // Outside the cache directory, so clearing game assets cannot reimport old cache.
    atomic_write(marker, b"1\n", false)
}

fn copy_missing(source: &Path, target: &Path) -> io::Result<()> {
    let source_type = fs::symlink_metadata(source)?.file_type();
    if source_type.is_symlink() {
        return Err(io::Error::other("旧数据包含符号链接，原文件已保留"));
    }
    let target_type = match fs::symlink_metadata(target) {
        Ok(metadata) => Some(metadata.file_type()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    if target_type.is_some_and(|kind| kind.is_symlink()) {
        return Err(io::Error::other("新数据路径包含符号链接，未覆盖原文件"));
    }
    if source_type.is_dir() {
        ensure_private_dir(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_missing(&entry.path(), &target.join(entry.file_name()))?;
        }
    } else if source_type.is_file() {
        if let Some(kind) = target_type {
            return if kind.is_file() {
                Ok(())
            } else {
                Err(io::Error::other("新旧数据路径类型不一致，原文件已保留"))
            };
        }
        let parent = target
            .parent()
            .ok_or_else(|| io::Error::other("数据路径没有父目录"))?;
        ensure_private_dir(parent)?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        io::copy(&mut fs::File::open(source)?, &mut temporary)?;
        temporary.as_file().sync_all()?;
        match temporary.persist_noclobber(target) {
            Ok(_) => {}
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.error),
        }
        #[cfg(unix)]
        fs::File::open(parent)?.sync_all()?;
    } else {
        return Err(io::Error::other("旧数据包含不支持的文件类型，原文件已保留"));
    }
    Ok(())
}
