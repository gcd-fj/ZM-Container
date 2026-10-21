#[cfg(target_os = "linux")]
use std::env;
use std::path::PathBuf;
use zm_core::{Result, ZmError};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub data_dir: PathBuf,
    pub log_dir: PathBuf,
    legacy_cache_dir: PathBuf,
    legacy_data_dir: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self> {
        #[cfg(target_os = "linux")]
        let (config, cache, data) = {
            let config = writable_xdg_dir("XDG_CONFIG_HOME", ".config")
                .ok_or_else(|| ZmError::Config("无法确定XDG配置目录".into()))?;
            let cache = writable_xdg_dir("XDG_CACHE_HOME", ".cache")
                .ok_or_else(|| ZmError::Config("无法确定XDG缓存目录".into()))?;
            let data = writable_xdg_dir("XDG_DATA_HOME", ".local/share")
                .ok_or_else(|| ZmError::Config("无法确定XDG数据目录".into()))?;
            (config, cache, data)
        };
        #[cfg(not(target_os = "linux"))]
        let (config, cache, data) = (
            dirs::config_dir().ok_or_else(|| ZmError::Config("无法确定配置目录".into()))?,
            dirs::cache_dir().ok_or_else(|| ZmError::Config("无法确定缓存目录".into()))?,
            dirs::data_local_dir().ok_or_else(|| ZmError::Config("无法确定数据目录".into()))?,
        );
        Ok(Self::from_roots(config, cache, data))
    }

    fn from_roots(config: PathBuf, cache: PathBuf, data: PathBuf) -> Self {
        let config_dir = config.join("zm");
        let data_dir = data.join("zm");
        let mut cache_dir = cache.join("zm");
        // Windows commonly reports the same local root for cache and data.
        // Clearing assets must never delete SharedObjects, logs or settings.
        if cache_dir == data_dir || cache_dir == config_dir {
            cache_dir = cache_dir.join("cache");
        }
        Self {
            config_dir,
            cache_dir,
            log_dir: data_dir.join("logs"),
            data_dir,
            legacy_cache_dir: cache.join("zm-linux"),
            legacy_data_dir: data.join("zm-linux"),
        }
    }
    pub fn ensure(&self) -> Result<()> {
        crate::private_file::ensure_private_dir(&self.config_dir)
            .map_err(|error| ZmError::io(&self.config_dir, error))?;
        let lock_path = self.config_dir.join(".directory-migration.lock");
        let _lock = crate::private_file::lock_file(&lock_path)
            .map_err(|error| ZmError::io(&lock_path, error))?;
        for (source, target, marker, entries) in [
            (
                &self.legacy_cache_dir,
                &self.cache_dir,
                ".legacy-cache-migrated",
                &["zm4", "zm5"][..],
            ),
            (
                &self.legacy_data_dir,
                &self.data_dir,
                ".legacy-data-migrated",
                &["ruffle", "logs"][..],
            ),
        ] {
            crate::directory_migration::migrate(
                source,
                target,
                &self.config_dir.join(marker),
                entries,
            )
            .map_err(|error| ZmError::io(source, error))?;
        }
        for path in [&self.cache_dir, &self.data_dir, &self.log_dir] {
            std::fs::create_dir_all(path).map_err(|e| ZmError::io(path, e))?;
        }
        Ok(())
    }
    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.toml")
    }

    pub fn credentials_file(&self) -> PathBuf {
        self.config_dir.join("credentials.toml")
    }

    pub fn legacy_config_file(&self) -> PathBuf {
        self.config_dir
            .with_file_name("zm-linux")
            .join("config.toml")
    }
}

/// AppImage 启动器可能把 XDG 变量临时指向只读的挂载目录。
/// 不在该目录持久化用户数据，遇到这种情况统一回退到 `$HOME`。
#[cfg(target_os = "linux")]
fn writable_xdg_dir(variable: &str, home_suffix: &str) -> Option<PathBuf> {
    let app_dir = env::var_os("APPDIR").map(PathBuf::from);
    let configured = env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .filter(|path| app_dir.as_ref().is_none_or(|root| !path.starts_with(root)));
    configured.or_else(|| dirs::home_dir().map(|home| home.join(home_suffix)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_application_directories_use_zm() {
        let root = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_roots(
            root.path().join("config"),
            root.path().join("cache"),
            root.path().join("data"),
        );
        assert_eq!(
            paths.config_file(),
            root.path().join("config/zm/config.toml")
        );
        assert_eq!(
            paths.credentials_file(),
            root.path().join("config/zm/credentials.toml")
        );
        assert_eq!(
            paths.legacy_config_file(),
            root.path().join("config/zm-linux/config.toml")
        );
        assert_eq!(paths.cache_dir, root.path().join("cache/zm"));
        assert_eq!(paths.data_dir, root.path().join("data/zm"));
        paths.ensure().unwrap();
        assert!(paths.log_dir.is_dir());
    }

    fn fixture(path: &std::path::Path, bytes: &[u8]) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn legacy_files_migrate_once_without_overwriting_saves_or_resurrecting_cleared_cache() {
        let root = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_roots(
            root.path().join("config"),
            root.path().join("cache"),
            root.path().join("data"),
        );
        let old_asset = paths.legacy_cache_dir.join("zm5/versions/game.swf");
        let old_save = paths
            .legacy_data_dir
            .join("ruffle/shared-objects/test/save.sol");
        let old_log = paths.legacy_data_dir.join("logs/previous.log");
        fixture(&old_asset, b"cached movie");
        fixture(&old_save, b"saved game");
        fixture(&old_log, b"previous log");
        paths.ensure().unwrap();
        let save = paths.data_dir.join("ruffle/shared-objects/test/save.sol");
        assert_eq!(
            std::fs::read(paths.cache_dir.join("zm5/versions/game.swf")).unwrap(),
            b"cached movie"
        );
        assert_eq!(std::fs::read(&save).unwrap(), b"saved game");
        assert_eq!(
            std::fs::read(paths.log_dir.join("previous.log")).unwrap(),
            b"previous log"
        );
        assert_eq!(std::fs::read(&old_save).unwrap(), b"saved game");
        assert!(old_asset.exists() && old_log.exists());
        fixture(&save, b"newer save");
        std::fs::remove_dir_all(&paths.cache_dir).unwrap();
        paths.ensure().unwrap();
        assert_eq!(std::fs::read(save).unwrap(), b"newer save");
        assert!(!paths.cache_dir.join("zm5").exists());
    }

    #[test]
    fn overlapping_platform_roots_keep_saves_settings_and_logs_outside_asset_cache() {
        let root = tempfile::tempdir().unwrap();
        let paths =
            AppPaths::from_roots(root.path().into(), root.path().into(), root.path().into());
        assert_eq!(paths.cache_dir, root.path().join("zm/cache"));
        fixture(
            &paths.legacy_cache_dir.join("zm4/resources/asset"),
            b"asset",
        );
        fixture(&paths.legacy_data_dir.join("ruffle/save.sol"), b"save");
        fixture(&paths.legacy_data_dir.join("logs/old.log"), b"log");
        fixture(&paths.config_file(), b"current settings");
        fixture(&paths.credentials_file(), b"current credentials");
        paths.ensure().unwrap();
        assert!(paths.cache_dir.join("zm4/resources/asset").is_file());
        std::fs::remove_dir_all(&paths.cache_dir).unwrap();
        paths.ensure().unwrap();
        assert_eq!(
            std::fs::read(paths.data_dir.join("ruffle/save.sol")).unwrap(),
            b"save"
        );
        assert_eq!(
            std::fs::read(paths.log_dir.join("old.log")).unwrap(),
            b"log"
        );
        assert_eq!(
            std::fs::read(paths.config_file()).unwrap(),
            b"current settings"
        );
        assert_eq!(
            std::fs::read(paths.credentials_file()).unwrap(),
            b"current credentials"
        );
        assert!(!paths.cache_dir.join("zm4").exists());
    }

    #[test]
    fn migration_merges_missing_saves_but_preserves_existing_destination_files() {
        let root = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_roots(
            root.path().join("data"),
            root.path().join("cache"),
            root.path().join("data"),
        );
        fixture(&paths.legacy_data_dir.join("ruffle/one.sol"), b"old one");
        fixture(&paths.legacy_data_dir.join("ruffle/two.sol"), b"old two");
        fixture(&paths.data_dir.join("ruffle/one.sol"), b"new one");
        fixture(&paths.config_file(), b"current settings");
        paths.ensure().unwrap();
        assert_eq!(
            std::fs::read(paths.data_dir.join("ruffle/one.sol")).unwrap(),
            b"new one"
        );
        assert_eq!(
            std::fs::read(paths.data_dir.join("ruffle/two.sol")).unwrap(),
            b"old two"
        );
        assert_eq!(
            std::fs::read(paths.config_file()).unwrap(),
            b"current settings"
        );
    }

    #[test]
    fn failed_migration_can_resume_without_marking_incomplete_data_as_finished() {
        let root = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_roots(
            root.path().join("config"),
            root.path().join("cache"),
            root.path().join("data"),
        );
        fixture(&paths.legacy_data_dir.join("ruffle/save.sol"), b"original");
        fixture(&paths.data_dir.join("ruffle"), b"conflicting file");
        assert!(paths.ensure().is_err());
        assert!(!paths.config_dir.join(".legacy-data-migrated").exists());
        assert_eq!(
            std::fs::read(paths.legacy_data_dir.join("ruffle/save.sol")).unwrap(),
            b"original"
        );
        std::fs::remove_file(paths.data_dir.join("ruffle")).unwrap();
        paths.ensure().unwrap();
        assert_eq!(
            std::fs::read(paths.data_dir.join("ruffle/save.sol")).unwrap(),
            b"original"
        );
    }

    #[test]
    fn concurrent_launches_share_a_single_migration_lock() {
        let root = tempfile::tempdir().unwrap();
        let paths = AppPaths::from_roots(
            root.path().join("config"),
            root.path().join("cache"),
            root.path().join("data"),
        );
        fixture(&paths.legacy_data_dir.join("ruffle/save.sol"), b"original");
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let workers: Vec<_> = (0..2)
            .map(|_| {
                let paths = paths.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    paths.ensure()
                })
            })
            .collect();
        for worker in workers {
            worker.join().unwrap().unwrap();
        }
        assert_eq!(
            std::fs::read(paths.data_dir.join("ruffle/save.sol")).unwrap(),
            b"original"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn xdg_path_is_absolute() {
        assert!(writable_xdg_dir("XDG_CONFIG_HOME", ".config").is_some_and(|p| p.is_absolute()));
    }
}
