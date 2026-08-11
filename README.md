# 星穹铁道伤害计算器

一个以 Rust 计算引擎为核心、使用 Tauri v2 跨平台打包的《崩坏：星穹铁道》伤害计算工作台。

[![Latest Release](https://img.shields.io/github/v/release/whuzc/starrail_calc?display_name=tag&label=latest%20release)](https://github.com/whuzc/starrail_calc/releases/latest)
[![Rust Tests](https://img.shields.io/badge/Rust%20tests-passing-2fbf9f)](https://github.com/whuzc/starrail_calc)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Android-6f7bf7)](https://github.com/whuzc/starrail_calc)

## 产品概览

项目从原 TypeScript 计算器迁移到 Rust workspace，保留原项目的计算流程、面板逻辑和交互结构，并以 React + Tauri 提供桌面端和 Android 端界面。

- **Rust 计算引擎**：角色、光锥、遗器、辅助来源、诗篇和敌方参数统一进入同一套计算管线。
- **双端应用**：Windows 桌面端使用 WebView2，Android 端使用 Tauri v2 与 Gradle 构建。
- **可解释结果**：面板计算与伤害结果分离，支持暴击、增伤、减防、最终乘区和多段命中。
- **现代界面**：React 工作区、半透明卡片、柔和渐变和细微动效，保持原项目的配色方向。
- **领域机制**：支持气氛值、能量上限、阶段伤害和配平暴击等数据驱动机制。

## 架构

```mermaid
flowchart LR
  UI[React 工作区] --> API[Tauri invoke]
  API --> CMD[src-tauri commands]
  CMD --> ENGINE[starrail-engine]
  ENGINE --> TYPES[starrail-types]
  ENGINE --> DATA[starrail-data]
  UI --> FALLBACK[src/fallback-data.json]
```

## 技术栈

| 层级 | 技术 |
| --- | --- |
| 计算引擎 | Rust、serde、thiserror、rmp-serde |
| 数据模型 | `starrail-types` + `starrail-data` |
| 桌面壳 | Tauri v2、WebView2 |
| 前端 | React 18、TypeScript、Zustand、Vite |
| Android | Tauri Android、Gradle、Android NDK |

## 快速开始

### 环境要求

- Node.js 18+
- Rust stable 与 `cargo-tauri`
- Windows 桌面端需要 WebView2
- Android 构建需要 JDK 21、Android SDK、Android NDK 27 和对应 Rust Android target

```bash
npm install
cargo check --all
npm run check
```

### 开发运行

```bash
# 浏览器预览
npm run dev

# Tauri 桌面开发
cargo tauri dev
```

### Windows 构建

```bash
npm run build
cargo tauri build
```

生成的 Windows 可执行文件位于 `target/release/starrail-calc.exe`。

### Android 构建

项目自带脚本会把 `GRADLE_USER_HOME` 固定为项目根目录下的 `.gradle-home`，不会继续使用旧的用户目录，也不会反复把 Gradle 缓存写入 C 盘临时目录。

```powershell
# 推荐
powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1

# 或者
scripts\build-android.cmd
```

也可以使用：

```bash
npm run build:android
```

APK 输出到：

`src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`

首次构建需要本机已安装 Android SDK、NDK 和 Rust target；项目内 Gradle 缓存已迁移后可以复用已有下载内容。

## 公开发布范围

公开仓库不会提交以下本地内容：

- `database/`：原始本地数据目录
- `searchdata/`：检索和补录数据目录
- `.gradle-home/`、`target/`、`node_modules/`、Android build 输出和开发日志
- Android 签名文件、密钥配置、CodeGraph 索引和内部交接文档

为保证没有原始数据目录时仍可运行，仓库保留 `src/fallback-data.json` 作为构建时使用的编译数据快照；它不是原始 Markdown 数据目录。新增或修订本地数据时，请在本地维护原始目录，不要将其加入公开提交。

## 项目结构

```text
crates/
  starrail-types/       共享领域类型
  starrail-data/        内置数据与数据索引
  starrail-engine/      面板、增益和伤害计算
src-tauri/               Tauri 命令与 Android 工程
src/                     React 前端与交互组件
scripts/                 数据生成与 Android 构建脚本
CONTEXT.md               领域词汇和实现约定
```

## 验证

```bash
cargo test --all
npm run check
npm run build
```

Android APK 发布前执行静态包检查、签名检查和 zipalign 检查。当前环境没有 `adb` 真机通道，因此发布说明中的 Android 验证不等同于真实设备安装实测。

## 下载

桌面压缩包和 Android APK 请前往 [GitHub Releases](https://github.com/whuzc/starrail_calc/releases) 下载。

## 说明

本项目是个人研究和计算工具项目。游戏名称、角色、装备及相关素材的权利归其各自权利人所有。
