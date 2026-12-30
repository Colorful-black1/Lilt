# Lilt

Lilt 是一个本地优先的音乐播放器，对目标应用 Musicolet 6.14.1 的功能面做了独立复刻：
行为与操作路径对齐，但不使用目标的名称、图标、字体、截图、音频、原始文案或反编译产物。
音频、曲库和用户数据都保存在本机；歌词可在首次播放时可选地联网获取，也可随时关闭。

仓库包含两个可运行版本：

- **桌面版**：Rust + egui/eframe + Rodio，源码在 `base/app`
- **Android 版**：Kotlin + Jetpack Compose + Media3 + Room，源码在 `base/app/android`

两个版本都可选地联网获取歌词：自动查询国内源（网易云音乐、QQ 音乐）并回退 LRCLIB。只发送歌名、艺术家、专辑和时长，不上传音频、路径或收听历史；设置中可关闭。不包含广告、统计或崩溃上报 SDK。Android 为歌词获取申请 `INTERNET` / `ACCESS_NETWORK_STATE` 权限。桌面歌词与 Android 悬浮歌词支持按 LRC 进度双色填充，默认已播放为亮绿、未播放为天蓝，可在设置中自定义或恢复默认外观；PC 解锁态桌面歌词可拖动窗口或滚动滚轮无级缩放，歌词和按钮会一起放大缩小，卡片边缘会显示标准双向缩放光标。未内嵌标签的 `歌手 - 歌名` 文件名会用于补全显示标签（PC/Android）；PC 开发者模式会记录歌词获取请求与结果。PC 正在播放页采用歌词优先布局：宽窗为两栏（左封面信息、右歌词），内容宽不足 840 px 时改单列（紧凑封头 + 占满宽度的歌词），歌词随播放自动居中滚动；PC 常驻播放条顶部新增可拖动进度线，窄窗音量改为弹出滑条。Android 列表页点歌只开始播放、停留在原页面，播放页统一从底部迷你播放器进入，迷你播放器仅保留我喜欢、播放模式、播放/暂停，左滑下一首、右滑上一首，拖动时歌曲信息条跟手移动并按当前播放顺序（含随机）预览将切换到的歌曲，松手完成切换或回弹；搜索页与队列详情页同样带队列条和迷你播放器；收藏心形在两端统一为红色（脱离主题强调色），多选批量收藏时按选中项显示实心/空心并可双向切换；Android 播放页居中显示当前/下一行歌词，点击歌词区域可进入全屏歌词页：标题与歌词共用同一张封面取色背景，没有独立底色或分隔线，歌词上下边缘渐隐淡出；逐字进度改为按像素裁剪、进度条按帧推进（控制器每 500 ms 采样一次，界面在两次采样之间用帧时钟外推），填充不再逐字跳格；播放页与全屏歌词页的背景漂移在暂停时停止，页面不再每帧重绘整屏。Android 通知栏的媒体卡新增收藏与悬浮歌词按钮，上一首/播放暂停/下一首保持居中；锁屏后可显示带同步滚动歌词的全屏播放界面，收藏心形位于底部左侧，顺序/列表循环/单曲循环/随机合并为一个带文字提示的按钮，左右滑动回到系统解锁界面。PC 与 Android 都会记住随机/循环；Android 退出后重新进入会在首页底部恢复上次歌曲并暂停，点播放从上次进度继续；PC 同时恢复主窗口、桌面歌词和迷你播放器位置。两端启动、切换到前台或曲库来源变化时会在后台静默刷新曲库，不再显示自动扫描提示；PC 监听曲库文件夹，Android 监听系统 MediaStore，新增歌曲会自动出现，手动重新扫描仍显示进度。PC 与 Android 的“关于与更新”支持手动检查 GitHub Releases，发现新版本后自动下载安装包。

**手机曲库（局域网直连）**：Android 端在「设置 → 连接电脑」中手动开启共享后，显示 6 位匹配码；同一 Wi-Fi 或手机热点下的 PC 版在「手机曲库」中查找手机并输入匹配码配对。手机端以前台 `connectedDevice` 服务托管 Ktor HTTP + SSE 服务：SSE 长连接负责曲库变化、统计变化、停止共享通知与心跳，PC 仅主动连接手机（无需在电脑上开放端口，不使用 Webhook）；音频按需整首读取到 PC 临时缓存并预取下一首，交给现有播放器、均衡器和频谱。手机曲库为只读，PC 不提供收藏、改歌单、改标签或删除入口，且使用独立的运行时队列，不写入本地队列、备份或队列列表。播放统计以手机为准：最近播放、播放次数（按手机的播放阈值）和听歌时长都会回写手机，听歌时长按毫秒累计并支持 1–2 秒短播放，重试幂等；断线时已缓存歌曲可继续播放，待同步统计在重连后补报。两端都不需要账号，不经过互联网，也不会把音频或曲库上传到云端。详细说明见桌面版与 Android 版 README。

> **主题来源**：提瓦特（Teyvat）与新艾利都（New Eridu）主题是受 HoYoverse《原神》《绝区零》启发的独立视觉实现，不包含原游戏素材；相关名称与商标归 HoYoverse 所有。详见 [NOTICE.md](NOTICE.md)。

## 目录结构

```text
musicolet_craft/
├─ base/
│  ├─ app/                     # 桌面版工程
│  │  ├─ src/                  # Rust 源码
│  │  ├─ Starter Music/        # 10 首原创示例音乐（运行时需要）
│  │  ├─ findings/             # 目标行为研究记录
│  │  ├─ checks/               # 各轮验收截图与说明
│  │  ├─ android/              # Android 版工程
│  │  └─ README.md             # 桌面版详细说明
│  └─ checks/                  # 工作区级验收产物
├─ docs/                       # 设计文档与主题 token
├─ NOTICE.md                   # 主题来源与第三方声明
├─ dist/                       # 打包输出（不入库）
├─ base.apk                    # 目标参考 APK（不入库）
├─ prompt-musicolet.md         # 原始任务提示词
├─ package.ps1                 # 一键打包脚本（PowerShell）
├─ package.sh                  # Git Bash / WSL 入口
├─ .gitignore
├─ .gitattributes
└─ .editorconfig
```

## 桌面版：构建与运行

环境要求：Rust stable（Windows 使用 MSVC toolchain）、Windows 10/11。

```powershell
cd base/app
cargo run --release
```

只构建不运行：

```powershell
cd base/app
cargo build --release
```

产物：`base/app/target/release/lilt.exe`。

截图与无焦点启动等调试参数见 `base/app/README.md`。

### 控制台与开发者模式

- release 构建和打包后的 `lilt.exe` 使用 Windows GUI 子系统，双击时不会弹出终端；关闭终端也不会影响播放。
- 需要查看诊断信息时，打开 **Settings → Data → Developer → Developer mode**（设置 → 数据 → 开发者 → 开发者模式）。开启后会打开独立的 `Lilt developer console` 窗口，实时显示日志。
- 开发者控制台窗口可以随时关闭，不会停止播放器；关闭开发者模式时窗口会自动退出。
- 日志文件：`%APPDATA%\Lilt\developer.log`（或 `LILT_DATA_DIR` 指定目录下的 `developer.log`）。
- `--list-audio`、`--help` 等命令行参数仍会输出到启动它的终端。

## 一键打包

在**仓库根目录**执行（PowerShell）：

```powershell
.\package.ps1 pc       # 桌面版：构建并打包到 dist/
.\package.ps1 apk      # Android 版：构建 debug APK
.\package.ps1 release  # Android 版：构建经 R8 压缩的 release APK（当前使用开发签名）
.\package.ps1 all      # pc + apk
```

如果系统禁止运行脚本，改用：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\package.ps1 pc
```

Git Bash / WSL：

```bash
./package.sh pc
./package.sh apk
./package.sh all
```

### `pc`：桌面便携包

从 `base/app/Cargo.toml` 读取版本号，构建 release，然后生成：

```text
dist/Lilt-<version>-win64/
├─ lilt.exe
├─ README.md
├─ RUN-zh.txt
└─ Starter Music/...
dist/Lilt-<version>-win64-portable.zip
```

脚本只重建同名的目录和 zip，不会删除 `dist/` 中的其他文件。`dist/` 已加入 `.gitignore`。

### `apk`：Android 调试包

构建 `assembleDebug`，APK 输出到：

```text
base/app/android/app/build/outputs/apk/debug/app-debug.apk
```

同时复制一份到 `base/app/Lilt-<versionName>-debug.apk`（该文件不入库）。

## Android 版：构建 APK

环境要求：JDK 17+、Android SDK Platform 35。首次运行 Gradle Wrapper 会下载 Gradle 8.13 和依赖。

在**仓库根目录**执行：

```powershell
Push-Location base/app/android
.\gradlew.bat assembleDebug
Pop-Location
```

APK 输出位置：

```text
base/app/android/app/build/outputs/apk/debug/app-debug.apk
```

运行单元测试：

```powershell
Push-Location base/app/android
.\gradlew.bat testDebugUnitTest
Pop-Location
```

安装到已连接的手机或模拟器：

```powershell
adb install -r base/app/android/app/build/outputs/apk/debug/app-debug.apk
```

如需把调试包同步到 `base/app/Lilt-0.4.1-debug.apk`（该文件不入库）：

```powershell
Copy-Item base/app/android/app/build/outputs/apk/debug/app-debug.apk base/app/Lilt-0.4.1-debug.apk -Force
```

构建 release 包（默认未签名，正式分发前需自行配置签名）：

```powershell
Push-Location base/app/android
.\gradlew.bat bundleRelease
Pop-Location
```

## 验收证据

- `base/app/checks/round-1/`、`round-2/`、`round-3/`、`round-4/`、`round-4-c/`、`round-5/`、`round-6/`、`round-6-b/`、`round-6-c/`、`round-6-d1/`、`round-6-d2/`、`round-7-a/`、`round-7-b/`、`round-7-c/`、`round-7-d/`、`round-8-a-online-lyrics-pc/`、`round-8-b-online-lyrics-android/`、`bugfix-m4a-crash/`、`desktop-lyrics-redesign/`、`desktop-lyrics-kugou/`、`android-floating-lyrics-compact/`、`player-bar-alignment/`、`lyrics-progress-colors/`、`desktop-lyrics-unlock-button/`、`filename-tag-fallback/`、`ai-lyrics-prompt-fix/`、`android-session-restore/`、`pc-state-restore/`、`player-themes/`、`p0-2-custom-theme-fallback/`、`p1-android-ux/`、`p1-desktop-ux/`、`p1-desktop-player/`：桌面版与 Android 版各轮截图、UI dump、测试说明
- `base/app/shots/`：布局检查截图
- `base/checks/`：工作区级检查截图
- `docs/online-lyrics.md`：在线歌词来源、隐私与限速说明

## 版本库约定

以下内容不入库，可通过上面的命令重新生成：

- Rust `base/app/target/`
- Android `base/app/android/{.gradle,.kotlin,app/build}/` 与 `local.properties`
- `dist/`、`*.apk`、`*.aab`、`*.exe`、`*.pdb`、`*.zip`
- `*.log`
- `base.apk`（目标的第三方 APK，仅本地保留用于对照）
- `.idea/`、`*.iml`、`.vscode/`
- `base/investigation.cany/` 及 `craft.json`、`feed.json`、`transcript.json`、`usage.json` 等 craft 工具工作数据

`base/app/Starter Music/` 必须入库：桌面版通过 `CARGO_MANIFEST_DIR` 从此目录加载示例音乐。

## 更多说明

- 桌面版功能、快捷键与数据目录：`base/app/README.md`
- Android 版权限、功能范围与限制：`base/app/android/README.md`
- 目标行为对照与数值来源：`base/app/MECHANICS.md`、`base/app/findings/feature-map.md`
- 界面帧率优化方案与实施记录：`plans/001-ui-frame-rate-optimization.md`
- 性能测量：桌面端设置环境变量 `LILT_PERF=1` 可在开发者日志/终端输出每秒的 fps 与 logic/ui 耗时；Android 端 `:benchmark` 模块提供 Macrobenchmark 启动与帧耗时基准（profileable 的 `benchmark` 构建类型）
