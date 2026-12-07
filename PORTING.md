# MailX 安卓移植（非官方）

> **非官方移植。** 本仓库是 [GuqierMcl/MailX](https://github.com/GuqierMcl/MailX) 的**第三方 Android 移植**，由社区维护，不代表上游团队，也不由上游背书。可以正常收发和阅读邮件，但**仍有部分界面和桌面专属功能没有移植完成**，请看下面的「已验证可用」与「还没做好」。

- 上游项目：[GuqierMcl/MailX](https://github.com/GuqierMcl/MailX)（Tauri v2 桌面邮件客户端，本地优先、AI 原生）
- 许可证：Apache License 2.0（原项目版权归原作者所有，本仓库的修改同样以 Apache-2.0 发布）
- 基线：上游 `main` 分支提交 `286eeb6`（2026-12-07）

---

## 1. 这是什么

MailX 桌面端由三块组成：Rust 核心 `core`、Tauri 宿主 `desktop`、React 前端 `frontend`。Android 侧的做法是**复用同一套 `core` 与前端**，把 `desktop` 里依赖桌面窗口系统的部分（托盘、自启、应用内更新、独立写信窗口、角标等）换成移动端实现，然后在 Android WebView 里跑起来。

因此本仓库不是重写，而是**移植与适配**：大部分逻辑（IMAP/SMTP、数据库、搜索、正文解析、翻译、发给模型的提示词）与桌面端完全共用。

## 2. 与上游的关系

| 项目 | 说明 |
|---|---|
| 仓库关系 | 独立仓库，**不是 GitHub fork 关系**，方便干净的历史与独立的 CI |
| 上游 | `GuqierMcl/MailX`，`main` 分支 |
| 同步方式 | `git remote add upstream https://github.com/GuqierMcl/MailX && git fetch upstream`，冲突集中在 `desktop/src/lib.rs` 的模块声明与命令注册 |
| 提交上游 | 欢迎；建议先开 issue 讨论范围，见第 8 节 |

## 3. 移植方式

- **Rust 按 crate 复用**：`core` 原样编译（`cargo check --target aarch64-linux-android` 通过），`desktop` 用 `#[cfg(target_os = "android")]` 与 `desktop/src/platform_mobile/` 子层替换桌面专属实现。
- **Android 工程是生成物**：由 `tauri android init` 产出（不进仓库）；`scripts/android-prepare.sh` 负责把 `desktop/` 组装成 CI 用的 `src-tauri/`，`scripts/android-icons.sh` 在生成后写入正式图标，`scripts/android-keepalive.sh` 在生成后补前台服务。
- **数据目录**：桌面端在应用数据目录下再套一层 `files/MailX`；Android 的 `app_data_dir()` 本身已含包名，因此直接用应用私有目录，不再套一层（否则会多出 `.../files/MailX` 且仍不可写）。

## 4. 相对上游改了什么

约 20 个文件，其中 9 个是新增的移动平台层。逐条原因：

| 文件 | 改动 | 原因 |
|---|---|---|
| `desktop/src/lib.rs` | Android 条件分支；通知命令注册 | 桌面与移动端的启动路径、注册命令不同 |
| `desktop/src/state.rs` | 后台同步与通知设置状态 | Android 需要在前台服务里驱动同步 |
| `desktop/src/commands.rs` | 新增 `notifications_test` / `notifications_preview`；桌面专属命令在移动端返回 Unsupported | 前端同一套代码，需要按平台把功能点置灰而不是报错 |
| `desktop/src/storage_location.rs` | 按平台决定存储根目录 | 见第 3 节数据目录 |
| `desktop/src/notifications/mod.rs` | 暴露测试/试听入口，抽出提示音枚举 | 前端设置页需要「测试通知」「试听提示音」 |
| `desktop/src/platform_mobile/*`（9 个新文件） | `notifications`、`badge`、`updater`、`tray`、`autostart`、`fonts`、`secret_store`、`mod` 等 | 桌面 API 在 Android 不存在，需逐个替换或降级 |
| `core/src/*` | 少量布局/平台判断 | 窄屏与安全区 |
| `frontend/src/features/shell/*` | 窄屏导航宽度、`Ctrl K` 提示只在桌面显示 | 手机上没有键盘快捷键 |
| `.github/workflows/android.yml` | Android 构建与可选签名 | 无本地 Android 工具链也能出包 |
| `scripts/android-*.sh` | 组装目录、图标、前台服务 | 生成工程在 CI 里现做 |

完整改动（含行级 diff）以 `git log -p` 为准；前端与 Rust 两侧的验证方式见 `docs/development/validation.md`。

## 5. 已验证可用

真机：vivo V2238A（Android 16，1080×2400 竖屏，arm64）。以下均实测：

- 安装、启动无崩溃；添加 QQ / 163 账号，IMAP 同步、收发与阅读
- 新邮件通知：高重要性通道 + 提示音 + 震动，横幅可弹出
- 设置对话框在竖屏下完整显示，页签与开关可用
- 窄屏列表：单栏阅读、无 `Ctrl K` 残留、左侧导航栏不裁切
- 启动器图标为 MailX 正式图标（由 `branding/logo.svg` 生成）

## 6. 还没做好（请按这个预期使用）

- **AI 设置面板**：服务商列表、模型选择仍按桌面宽度排版，手机竖屏会溢出，需要重做
- **后台收信**：Android 会冻结离开前台的进程，新邮件可能延迟甚至收不到，需要把应用切回前台才会同步；已加前台服务，但各家 ROM 的省电策略不同（vivo/小米/华为尤其激进），无法保证后台常驻
- **桌面独占功能**：托盘、开机自启、应用内更新、多窗口/独立写信窗、任务栏角标 —— Android 上按 Unsupported 降级
- **未移植**：OAuth（Gmail 只能用应用专用密码）、服务器端、Web 宿主、内置 AI 的完整链路
- **逐项验证不全**：附件、内嵌图片、搜索、翻译、日历邀请等尚未在多个服务商上逐一验证

## 7. 构建

CI：在 Actions 里手动 Run `Android`，或把改动推到 `android` 分支（workflow_dispatch + `push: branches: [android]`）。ubuntu 机器，约 30 分钟，产物 `mailx-android-debug`（**未签名** APK）。

本地需要 JDK 17–21、Android SDK（platform 35、build-tools 35.0.0）、NDK `27.0.12077973`、Rust 1.94、bun：

```bash
bun install --frozen-lockfile
bash scripts/android-prepare.sh          # 组装 src-tauri/
cd src-tauri && node ../node_modules/@tauri-apps/cli/tauri.js android build --apk --target aarch64
```

生成工程在 `src-tauri/gen/android`（重跑 `android init` 会覆盖，图标与前台服务需重新执行第 3 节的脚本）。

## 8. 签名与安全

- 仓库**不包含任何签名密钥**，CI 默认产出未签名 APK
- 自行签名：在仓库 Secrets 里配置 `ANDROID_KEYSTORE_BASE64`（keystore 的 base64）、`ANDROID_KEYSTORE_PASSWORD`、`ANDROID_KEY_ALIAS`，workflow 会自动签名；没配就跳过签名
- 换签名后安卓会拒绝覆盖安装，需要卸载重装（本地数据会被清空）
- 不要安装来路不明的「升级包」；本仓库的包只从 Releases / Actions 产物获取
- **凭据存储**：Android 没有可直接调用的系统钥匙串，邮箱密码与 OAuth token 以 0600 权限存放在应用私有目录的 `secrets.json`，依赖 Android 应用沙箱保护，**没有进 Keystore**。设备已 root 或应用被调试时可被读取

## 9. 向上游反馈

Apache-2.0 允许把修改提交上游。建议顺序：

1. 先开 issue 说明「Android 移植的范围与设计」（`platform_mobile` 分层 + 生成工程补丁），确认上游是否接受
2. 把改动拆成小 PR：平台层骨架 → 构建脚本 → 通知/数据目录等具体修复
3. 涉及上游行为的改动附验证方式（哪台设备、哪个服务商、怎么复现）

## 10. 致谢

- [MailX](https://github.com/GuqierMcl/MailX) 原作者与贡献者
- Tauri、`tauri-plugin-notification`、以及 MailX 依赖的各个 Rust / 前端生态项目