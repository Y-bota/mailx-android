# MailX 安卓移植 · 交接文档

> 导出时间：2026-12-07 16:30 (CST)
> 目的：把这几天在手机沙箱里做的工作完整交代给电脑端继续。

---

## 1. 仓库

| 项目 | 值 |
|---|---|
| 上游 | `GuqierMcl/MailX`（Tauri v2 桌面邮件客户端，Apache-2.0） |
| 移植仓库 | `https://github.com/Y-bota/mailx-android`（**公开 fork**，仓库名已改） |
| 分支 | `main` |
| 最新提交 | `e2aad93 Mobile: android notifications, single-pane reading by default` |

电脑上直接 `git clone https://github.com/Y-bota/mailx-android.git` 即可，所有改动都已推送。

注意：fork 是 public 的。如果要私有，先 `gh repo edit --visibility private`，再确认 Actions 仍在。

---

## 2. 版本基线

- Rust `1.94.0`（`rust-toolchain.toml` 固定）
- `tauri` 2.12.3 / `tauri-build` 2.6.3
- bun 1.3.12（`package.json` 的 packageManager）
- JDK 21、Android SDK platform 35、build-tools 35.0.0、**NDK 27.0.12077973**、cmake 3.22.1
- 前端 `frontend/`，Rust 工作区 `core/` `desktop/` `mcp-server/` `mcp-bridge/` `server/`

---

## 3. 构建（电脑本地）

```bash
# 1. 前端
bun install            # 首次；CI 里用了 --frozen-lockfile
bun run frontend:build # 产出 frontend/dist

# 2. 生成 Android 宿主工程（关键，见第 4 节）
bash scripts/android-prepare.sh

# 3. Tauri CLI
node node_modules/@tauri-apps/cli/tauri.js android init --ci
echo "sdk.dir=$ANDROID_HOME" > src-tauri/gen/android/local.properties
echo "ndk.dir=$NDK_HOME"     >> src-tauri/gen/android/local.properties

# 4. 打包（arm64 release）
node node_modules/@tauri-apps/cli/tauri.js android build --apk --target aarch64

# 5. Tauri 生成的 release APK 目前是 unsigned，需要自己签
$ANDROID_HOME/build-tools/35.0.0/zipalign -f -p 4 \
    src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk /tmp/a.apk
$ANDROID_HOME/build-tools/35.0.0/apksigner sign \
    --ks /path/mailx.keystore --ks-key-alias mailx \
    --ks-pass pass:mailxmailx --key-pass pass:mailxmailx \
    --out MailX-arm64.apk /tmp/a.apk
```

签名用的 keystore 是临时的（CN=MailX Android, storepass/keypass 都是 `mailxmailx`, alias `mailx`）。要发布就换自己的 keystore。

CI 里有现成的完整流水线：`.github/workflows/android.yml`（下面第 6 节）。

---

## 4. 移植做了什么（38 个文件，+1878 / −692）

### 4.1 crate 结构

- **`desktop/src/lib.rs`（新增）**：把原来的 `main.rs` 拆成 lib。Tauri 移动端要求
  `#[cfg_attr(mobile, tauri::mobile_entry_point)] pub fn run()`，`main.rs` 现在只调 `mailx_desktop::run()`。
- **`desktop/Cargo.toml`**：加 `[lib] crate-type = ["staticlib","cdylib","rlib"]`；
  把桌面专属依赖挪进 `[target.'cfg(not(target_os = "android"))'.dependencies]`：
  `tray-icon`/`image-png` 特性、`fontdb`、`sys-locale`、`tauri-plugin-single-instance`、
  `tauri-plugin-window-state`、`tauri-plugin-updater`、`rodio`、`arboard`。
  新增通用依赖 `tauri-plugin-clipboard-manager`（手机剪贴板）。

### 4.2 桌面子系统换成手机存根

`desktop/src/platform_mobile/`（9 个文件，lib.rs 里按 `cfg(target_os="android")` 切换）：

| 文件 | 作用 |
|---|---|
| `window_chrome.rs` | 单 webview、无标题栏装饰；`Platform::Mobile` |
| `tray.rs` | 托盘全部 no-op |
| `badge.rs` | `SUPPORTED = false` |
| `autostart.rs` | 开机自启不支持 |
| `updater.rs` | 应用内更新返回 `Unsupported` |
| `app_menu.rs` | 无原生菜单栏 |
| `notifications.rs` | **已实装**新邮件 / 稍后提醒走 `tauri-plugin-notification`，启动申请通知权限 |
| `trackpad.rs` / `auto_copy.rs` | no-op |

### 4.3 平台 API 门控

- `dialog.rs`（新增）：`file_dialog(&app, &window)` 封装 —— 桌面带 `set_parent`，手机不带。
  替换了 `commands.rs` / `action_items.rs` / `compose_files.rs` / `signatures.rs` / `templates.rs` 里共 9 处 `.set_parent()`。
- `commands.rs`：`settings_pick_download_directory` 拆成 `pick_download_directory_impl`（桌面）+ 手机直接返回 `Unsupported`（`pick_folder` 在移动端不存在）。
- `compose.rs`：`unminimize()` 门控；`composer_open` 在 Android 不再建窗口，而是 emit `mailx://open-composer`，由主页面弹内嵌撰写层。
- `lifecycle.rs`：`save_window_state` 门控。
- `fonts.rs`：Android 返回空字体列表（不编译 fontdb 路径）。
- `locale.rs`：Android 用 `SupportedLocale::from_system_tag(None)`，语言由页面自己定。

### 4.4 密钥存储

`desktop/src/secret_store.rs`：Android 没有可用的系统钥匙串，改成
**`<data_dir>/secrets.json`，0600 权限**（`FileSecretStore`）。这是降级方案，正式发布建议接
Android Keystore（JNI）或 `tauri-plugin-stronghold`。

### 4.5 core 侧

- `core/Cargo.toml`：`tokio-native-tls` 仅在非 Android 引入。
- `core/src/net/mod.rs`：Android 下 `platform_handshake` 直接返回 `NetError::Tls("platform TLS unavailable")`，全部走 rustls。
- `core/src/error.rs`：`rusqlite::Error` → `AppError` 时**保留原文**（原来被吞成通用的存储错误，导致手机上看不出原因）。
- `core/src/storage/mod.rs`：`create_dir_all` / 锁文件 / `try_lock_exclusive` 失败时带上具体路径和 io 错误。

### 4.6 前端

- `frontend/src/lib/host.ts`（新增）：`androidHost = isTauri() && /Android/i.test(navigator.userAgent)`。
- `App.tsx`：Android 上也挂 `WebComposerModalOverlay`，并监听 `mailx://open-composer` 打开内嵌撰写。
- `features/mail/workbench.tsx`：`singleReading = androidHost || 设置为 single`，手机默认单栏（列表 ↔ 阅读 + 返回键）。
- `features/startup/startup-gate.tsx`：启动失败页多显示一行 `status.error.message`（诊断用，建议保留）。
- `index.html`：`viewport-fit=cover`；`index.css`：`.app-canvas` 上下 `env(safe-area-inset-*)` 留白（Android 15 强制 edge-to-edge）。

### 4.7 构建脚手架

- **`scripts/android-prepare.sh`**：把 `desktop/` 拷成 `src-tauri/`（排除 target/gen/binaries），
  包名改成 `mailx-android`，把 `"src-tauri"` 加进根 `Cargo.toml` 的 workspace members，
  装上 `tauri.android.conf.json`，并建 `src-tauri/tauri` 符号链接指向 `@tauri-apps/cli/tauri.js`
  （Tauri 的 Gradle 插件就是按 `<app dir>/tauri` 找 CLI 的，不建会报 Cannot find module）。
- **`desktop/tauri.android.conf.json`**：
  - `"macOSPrivateApi": true` —— 必须与 `tauri` 依赖里的 `macos-private-api` 特性一致，否则 build.rs 报
    “features does not match the allowlist”。
  - `bundle` 里**不能写** `"targets": ["apk"]`（配置解析会挂在 `BundleTargetInner`）。
  - `externalBin: []`、`createUpdaterArtifacts: false`、`frontendDist: "../frontend/dist"`、`beforeBuildCommand: ""`。
  - windows[0] `create: true`（Android 由系统按配置建唯一 webview）。
- **`scripts/android-runner-setup.sh`**：在服务器上装 JDK21 / Android SDK+NDK / Rust / Bun，并把机器注册成 self-hosted runner。

---

## 5. 当前进度

### 已完成

1. 编译通过，能产出 **61.9 MB 的 arm64 release APK**（自签）。
2. 真机装上能启动，WebView 正常，前端界面能渲染 —— 说明 IPC、CSP、资源加载都没问题。
3. 出台 bug 整了一套诊断链路（错误原文会显示在启动失败页）。

### 卡住的地方（当前唯一阻塞）

真机启动后停在：

- 标题：`MailX is not ready`
- `Local data initialization has not finished. Accounts cannot open yet.`
- `Cannot access local data. Check available space and permissions.`

即 `StartupStatus::Failed { error: StorageUnavailable }`。
真实原因原先是吞掉的，现在**已出诊断包**（`MailX-arm64-diagnose.apk`，已发到聊天），
装上后失败页会多一行小字，写着具体是哪一步挂了（建目录 / 锁文件 / sqlite 打开 / 迁移）。

**下一步第一件事**：拿到那行文字。大概率在这几类：

1. `application data directory unavailable: ...` → Tauri Android 的 `app_data_dir()` 不可用，
   改成 `app.path().app_local_data_dir()` 或 `files` 目录。
2. `create /data/user/0/<pkg>/MailX: ...` → 父目录推算有问题（`storage_location::storage()`
   用的是 `app_data_dir().parent()`，Android 上 app_data_dir 已是 `<pkg>/files`，父目录是包根目录，
   **建议 Android 直接 `app_data_dir().join("MailX")` 或再加一层 `files/MailX`**）。
3. `lock file: ...` / `lock: ...` → fs2 的 flock 在 /data 上异常。
4. `sqlite: ...` → bundled SQLite 或 WAL 问题。

盲改有风险，等那行字最省时间。

### 设计上仍缺

- 托盘、应用内更新（手机上就是装 APK）→ 已确认不做。
- 通知：代码已写好（`platform_mobile/notifications.rs`），**还没验证过真机效果**，也未测通知点击跳转。
- 界面：只做了“单栏阅读 + 安全区”。导航栏、列表行高、设置页在 400px 宽度下还需要逐页调。
- 密钥存储是明文文件降级方案。
- MCP 本地服务端（`mcp_sidecar`/外部二进制）在 Android 上不可用，相关命令应当返回不可用。

---

## 6. CI（GitHub Actions）

`.github/workflows/android.yml`，当前 `runs-on: [self-hosted, linux, x64, android]`。

踩过的坑（都已修，别回退）：

1. `android-actions/setup-android@v3` 会挂在 `Failed to find package 'tools'` → 直接用镜像预装 SDK / 自建机 `/opt/android-sdk`。
2. 自建 runner 的 `PATH` 不生效（runner 把 PATH 记成 `.path`）→ 每个 job 用 `$GITHUB_PATH` 自己加。
3. 交叉编译要显式给 cc 环境变量：`CC_aarch64_linux_android`、`AR_...`、`CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER`（NDK 的 `aarch64-linux-android21-clang`）。
4. Maven Central 会 429 → 打包步骤做了 3 次重试。
5. Tauri 打出来的 release APK 是 **unsigned**，即使写了 `keystore.properties` → 用 `apksigner` 补签（已加 Sign APK 步骤）。

**自建机实测结论（2026-12-07 16:50）**：4G / 2 核跑 release 打包时进程被杀（OOM），
runner 掉线，任务失败。GitHub 托管的 4 核 / 16G 机器能稳定跑完（约 25 分钟）。
流水线已切回 `runs-on: ubuntu-latest`。要用自建机至少需要 8G 内存，或者只做增量（首次在别处编好再把 target 拷过去）。

自建机信息：

- `<user>@<server-ip>:22`（密钥自己保管）
- Runner 目录 `~/actions-runner`，服务名 `actions.runner.Y-bota-mailx-android.mailx-android.service`
- SDK 在 `/opt/android-sdk`，2 核 / 4G 内存 / 60G 空闲，load 编译时约 6
- 不想要了：`sudo ./svc.sh stop && sudo ./svc.sh uninstall`，再在仓库 Settings → Actions → Runners 删掉

---

## 7. 安全提醒

1. 聊天里贴过 `LightsailDefaultKey-us-east-2.pem` —— 这是两台机器的总钥匙，**建议换密钥**（Lightsail 控制台可换），旧 key 删掉。
2. APK 用临时 keystore 签名（`mailxmailx`），只够自己装；对外发布要换。
3. fork 是 public 的，代码里没有密钥，但仓库里留着 `scripts/android-runner-setup.sh`（不含 token），可以保留。

---

## 8. 建议的续做顺序

1. 拿到诊断文字 → 修 `storage_location::storage()` 的 Android 路径（最可能是这里）。
2. 启动后过一遍：加账号（QQ/163 IMAP 最容易验证）→ 收件 → 读信 → 写信 → 发信。
3. 补通知的真机验证（权限弹窗、点击进对应邮件）。
4. 界面逐页调：导航、列表、阅读、设置。
5. 换正式 keystore，出一个可长期自用的 release 包。

---

## 9. 2026-12-07 电脑端续做记录

1. **启动失败已修**：`desktop/src/storage_location.rs` 新增 `storage_in(app_data_dir, android)`；Android 把数据目录放到 `<app_data_dir>/files/MailX`，不再取父目录（原来落到共享且不可写的 `/data/user/0`）。出包后在真机确认启动不再报 `StorageUnavailable`。
2. **同步一直卡在"正在同步邮件"已定位**：logcat 反复出现 `thread 'tokio-rt-worker' panicked at rustls-platform-verifier-0.7.1/src/android.rs:90:10: Expect rustls-platform-verifier to be initialized` —— 平台证书校验器在 Android 上需要先做 JNI 初始化，本包没有做，握手前就 panic。`core/src/net/mod.rs` 的 Android 分支改用随包内置的 Mozilla 根证书（`webpki-roots`）校验。**代价**：不信任系统/企业 CA，也没有吊销检查；自签或企业代理证书的服务器会连不上。
3. **通知权限**：`desktop/src/lib.rs` 在启动 1.5 秒后请求 `POST_NOTIFICATIONS`。Android 不主动申请就永远拿不到授权，通知会静默丢弃。
4. **去掉只有电脑才用的设置**：`frontend/src/features/settings/general-pane.tsx` 隐藏下载目录、开机自启动、窗口行为；`settings-dialog.tsx` 隐藏「快捷键」入口；`frontend/src/features/mail/use-mail-shortcuts.ts` 在 Android 不再绑定单键快捷键。
5. 平台判断统一用 `frontend/src/lib/host.ts` 的 `androidHost`（`isTauri() && /Android/i.test(navigator.userAgent)`）——生成的类型里没有 android，不要仿照 `snapshot.platform`。

仍与桌面端不同（已知差异，本轮未做）：托盘、应用内更新、开机自启、未读角标、系统钥匙串（降级为 `<data_dir>/secrets.json`，0600）、独立撰写窗（改为内嵌层）、系统字体列表、窗口状态保存、MCP 外部接入。
