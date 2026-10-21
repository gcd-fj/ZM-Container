# ZM-Container v0.1.5

造梦西游 4 / 5 桌面客户端，使用 Rust、egui 和内嵌 Ruffle。

## 本次更新

- 统一缓存、游戏数据及日志目录名称为 `zm`。Linux 默认使用 `~/.cache/zm/` 和 `~/.local/share/zm/`，日志位于数据目录的 `logs/` 子目录。
- 增加旧目录的一次性迁移：保留原文件作为备份，只补充新目录缺少的文件，支持失败后继续迁移和多个客户端同时启动时的迁移协调。
- Windows 将游戏资源缓存放在 `%LOCALAPPDATA%\zm\cache\`，与存档、日志分开，避免清空缓存时删除其他数据。
- 修复 KDE / Wayland 下标题栏和任务栏图标未显示的问题：先安装图标再发布桌面入口，并刷新 KDE 应用与图标缓存。用户已实机确认图标正常显示。

本次更新保持账号配置格式、应用标识及游戏资源补丁版本兼容，不需要手动清空缓存。升级前请退出旧版客户端，再启动新版以完成数据迁移。

## 下载

| 系统 | 文件 | 使用方式 |
| --- | --- | --- |
| Linux x86_64 | `ZM-Container-x86_64.AppImage` | 添加执行权限后启动 |
| Windows x86_64 | `ZM-Container-windows-x86_64.zip` | 解压后双击 `zm-container.exe` |
| macOS Apple 芯片 | `ZM-Container-macos-arm64.dmg` | 将 `.app` 拖到 Applications |

每个文件附带 SHA256 校验文件。Windows 包未进行发行者代码签名；CI 生成的 macOS 包仅有 ad-hoc 签名，未经过 Apple 公证，系统可能阻止直接启动。这些包需要在对应系统上验证登录、画面、音频及游戏运行后再确认兼容性。

## 配置与升级

- Linux 默认配置在 `~/.config/zm/`，Windows 在 `%APPDATA%\zm\`，macOS 在 `~/Library/Application Support/zm/`。
- 升级前请先退出旧版客户端。首次启动自动复制旧 `zm-linux` 目录中的游戏缓存、SharedObject 存档和历史日志，保留旧文件，不覆盖新目录已有文件。
- 迁移记录保存在配置目录；清空缓存后不会重新导入旧缓存。账号和设置保持兼容；从早期密钥环版本升级的密码需重新输入一次。
- 勾选“记住密码”后，密码以明文保存在 `credentials.toml`；该文件不应公开。
- 游戏资源在启动时从官方地址获取，不包含在安装包中。

构建与签名说明见仓库 `docs/PACKAGING.md`。
