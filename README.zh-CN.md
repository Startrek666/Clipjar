<div align="center">

<img src="images/logo.png" alt="Clipjar" width="170">

# Clipjar

**轻量、快速、隐私优先的 Windows 剪贴板管理器 —— 使用 Rust 编写。**

[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white)](https://www.microsoft.com/windows)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-CE412B?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![GUI: egui](https://img.shields.io/badge/GUI-egui%2Feframe-1f6feb)](https://github.com/emilk/egui)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-1.2.0-blue.svg)](Cargo.toml)

[English](README.md) · 简体中文

</div>

---

Clipjar 会为你复制过的**文本和图片**保留一份可搜索的历史记录，让你用几个按键就能重新粘贴任意一条。它使用 **Rust** 编写，安静地驻留在系统托盘，所有数据**本地**保存在单个 SQLite 数据库中，全程不联网。

> ⚡ **为轻量而生：** 单个自包含的 ~5 MB 原生可执行文件 —— 无运行时、无需安装、无外部依赖。后台线程完全事件驱动，空闲驻留托盘时几乎不占用 CPU 和内存。

## 📸 界面截图

<div align="center">
<table>
<tr>
<td align="center"><img src="images/1.png" alt="主界面" width="340"><br><sub><b>主界面</b> —— 搜索、分类筛选与条目操作</sub></td>
<td align="center"><img src="images/2.png" alt="设置面板" width="340"><br><sub><b>设置面板</b> —— 保留策略、快捷键、主题等</sub></td>
</tr>
</table>
</div>

## ✨ 功能特性

- **文本与图片捕获** —— 自动记录你复制的文本和图片。
- **即时唤起** —— 用全局快捷键（默认 `Alt+V`）唤出窗口，搜索并粘贴。
- **智能自动粘贴** —— 选中条目后，Clipjar 自动把焦点还给上一个窗口并替你粘贴（`Ctrl+V`）。
- **去重且常新** —— 相同内容不会重复记录；再次复制已有内容会把它重新置顶。
- **整理与收藏** —— 按 **全部 / 文本 / 图片 / 收藏** 筛选，给重要条目加星，文本可就地编辑。
- **图片体验完善** —— 列表内缩略图，点击可看原图大图预览，也能一键复制回剪贴板。
- **复制局部内容** —— 选中条目里的一段文字，只复制这一片段。
- **小巧高效** —— 以 Rust 原生二进制构建；没有带 GC 的运行时，得益于事件驱动的线程，空闲时 CPU 占用接近于零。
- **深色 / 浅色主题** —— 温暖、专注、无干扰的界面，两种模式任选。
- **中英双语界面** —— 内置 English 与简体中文，结构简单，易于扩展更多语言。
- **托盘驻留** —— 单实例运行，关闭即最小化到托盘，可选开机自启。
- **隐私优先** —— 100% 本地存储，无遥测，不访问网络。

> ℹ️ 暂不支持从资源管理器复制**文件** —— Clipjar 当前专注于文本与图片。

## 🚀 快速开始

### 下载使用

从 [Releases](../../releases) 页面下载最新的可执行文件，双击即可运行，无需安装。

### 从源码构建

**前置要求：** Windows 10/11 上安装 [Rust](https://rustup.rs/)（stable 工具链）。SQLite 已内置打包，无需额外系统依赖。

```bash
git clone https://github.com/Startrek666/Clipjar.git
cd Clipjar
cargo build --release
```

生成的可执行文件位于 `target/release/`。Release 构建经过体积优化（LTO、`opt-level = "z"`、strip），尽量保持可执行文件小巧。

## 🎮 使用方法

| 操作 | 方式 |
| --- | --- |
| 打开 Clipjar | 按全局快捷键（默认 `Alt+V`），或点击托盘图标 |
| 粘贴某条内容 | 双击该条（自动粘贴会还原焦点并发送 `Ctrl+V`） |
| 复制条目中的一段 | 选中文字后点击 **复制所选** |
| 预览图片 | 点击缩略图 |
| 收藏 / 编辑 / 删除 | 用星标按钮，或每张卡片上的 **⋯** 菜单 |
| 搜索 | 在搜索框输入关键词 |
| 隐藏到托盘 | 关闭窗口（程序仍在后台运行） |
| 退出 | 右键托盘图标 → **退出** |

## ⚙️ 配置项

点击右上角 ⚙ 齿轮打开**设置**，可配置：

| 设置 | 默认值 | 说明 |
| --- | --- | --- |
| 存储路径 | 本地应用数据目录 | 数据库与图片的存放位置 *（重启后生效）* |
| 保存天数 | `30` | 超过此天数的记录会被清理（收藏项保留） |
| 最大条数 | `5000` | 存储条目数量上限 |
| 图片最大数 | `50` | 存储图片数量上限 |
| 图片上限 | `1024` KB | 超过的图片会被压缩 |
| 全局快捷键 | `Alt+V` | 唤出窗口的热键 |
| 自动粘贴 | 开 | 选中后还原焦点并自动粘贴 |
| 开机自启 | 开 | 随 Windows 启动 |
| 主题模式 | 浅色 | 浅色或深色 |
| 界面语言 | English | English / 简体中文 |

**文件位置**（位于 `%LOCALAPPDATA%` / `%APPDATA%` 下）

- 配置：漫游配置目录中的 `settings.json`
- 数据库与图片：本地应用数据目录（或你自定义的存储路径）
- 日志：数据库同目录下的 `clipjar.log`

## 🧱 技术栈

- **语言：** Rust（2021 edition）—— 单个原生二进制，无运行时
- **图形界面：** [eframe / egui](https://github.com/emilk/egui) 0.29
- **存储：** 通过 [rusqlite](https://github.com/rusqlite/rusqlite) 使用 SQLite（内置打包）
- **系统集成：** 通过 [`windows`](https://github.com/microsoft/windows-rs) crate 调用 Win32 API —— 全局热键、托盘图标、自动粘贴、开机自启
- **剪贴板：** [arboard](https://github.com/1Password/arboard)

### 项目结构

```
src/
├── main.rs            # 入口：线程、字体与窗口初始化
├── app.rs             # egui 主应用状态与更新循环
├── clipboard/         # 剪贴板监听与事件处理
├── storage/           # SQLite 数据库、数据模型、迁移
├── system/            # 托盘、全局热键、自动粘贴、自启、单实例
├── ui/                # 卡片、搜索栏、分类标签、设置、主题
├── i18n/              # 翻译（en、zh）
├── config/            # 应用设置（加载/保存）
└── utils/             # 文本与图片辅助函数
```

## 🤝 参与贡献

欢迎提交 Issue 和 Pull Request！几点说明：

- **新增语言：** 创建 `src/i18n/<语言代码>.rs`，并在 `src/i18n/mod.rs` 中注册（`mod` 列表、`get()` 函数、`AVAILABLE_LANGUAGES`）。若漏填某个字符串，编译器会直接报错提示。
- 提交 PR 前请运行 `cargo build` 并确保无警告。
- 由于深度依赖 Win32 集成，本项目仅支持 Windows。

## 📄 开源许可

基于 [MIT 许可证](LICENSE) 发布。
