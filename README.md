# Lilt

Lilt 是一个本地优先的音乐播放器，对目标应用 Musicolet 6.14.1 的功能面做了独立复刻：
行为与操作路径对齐，但不使用目标的名称、图标、字体、截图、音频、原始文案或反编译产物。
音频、曲库和用户数据都保存在本机；歌词可在首次播放时可选地联网获取，也可随时关闭。

仓库包含两个可运行版本：

- **桌面版**：Rust + egui/eframe + Rodio，源码在 `base/app`
- **Android 版**：Kotlin + Jetpack Compose + Media3 + Room，源码在 `base/app/android`

两个版本都可选地联网获取歌词：自动查询国内源（网易云音乐、QQ 音乐）并回退 LRCLIB。只发送歌名、艺术家、专辑和时长，不上传音频、路径或收听历史；设置中可关闭。不包含广告、统计或崩溃上报 SDK。Android 为歌词获取申请 `INTERNET` / `ACCESS_NETWORK_STATE` 权限。桌面歌词与 Android 悬浮歌词支持按 LRC 进度双色填充，默认已播放为亮绿、未播放为天蓝，可在设置中自定义或恢复默认外观；PC 解锁态桌面歌词可拖动窗口或滚动滚轮无级缩放，歌词和按钮会一起放大缩小，卡片边缘会显示标准双向缩放光标。未内嵌标签的 `歌手 - 歌名` 文件名会用于补全显示标签（PC/Android）；PC 开发者模式会记录歌词获取请求与结果。PC 与 Android 原生已直接落地 R1「Lilt 声场」界面（不再提供双 IA 开关，HTML 原型的 Baseline 仅作对照保留）：PC 为 6 项侧栏（首页/曲库/歌单/队列 + 底部均衡器/设置，216 px 可切 74 px 紧凑）、56 px 顶命令栏（`Ctrl K`/`Ctrl F` 聚焦搜索、6 皮肤胶囊、语言/桌面歌词/迷你窗/停靠栏开关）、可开关的 324 px 右侧上下文停靠栏（正在播放/队列/详情，设置与 EQ 默认收起）与 82 px 底条（顶 3 px 进度线、左封面曲名、中央三槽配平 `CenteredTransport` 播放圆几何居中、右侧音量与 `音效与工具` 弹层与展开 `^`）；PC 聆听室默认常显水平居中歌词（无「歌词」页签，当前行加粗浅底贴文字宽 pill、无左竖线），右上仅 `队列`/`详情`（打开时显示 `✕`），点 `✕`、再点当前钮或点右侧外非控件空白背景均关回默认歌词而不退出，`⌄`/`Esc` 退出聆听室并重置为默认歌词，`音效与工具` 与 `偏移` 弹层支持点外部与 `Esc` 优先只关弹层；PC 设置改为顶部同行 7 分类胶囊 + 搜索框 + 全宽可操作分组（全部 63 个 `Settings` 字段保留），弹窗 S420/M560/L760 分级（歌词搜索宽屏双栏），删除歌曲为两张互斥选项卡。Android 原生为常驻 4 底 Tab（首页/曲库/搜索/队列）+ 悬浮 22 dp 圆角迷你播放器（右侧 `[模式][accent 播放圆钮][心形]`，取消常驻 QueueButton 横条；左滑下一首、右滑上一首跟手预览与回弹保留），主 Tab 页显示「迷你条 + 4 底 Tab」，详情页与在线找歌页只显示悬浮迷你条，播放页/歌词页/设置/均衡器/维护页隐藏底栈；曲库 10 胶囊（前 4 `歌曲/专辑/艺术家/我喜欢` 首屏完整可见），歌曲行右侧为时长（≥400 dp）+ 心形 + `更多`（无常驻入队图标）、右锚定菜单（距屏右 12 dp、按钮下 4 dp），行左滑露出 `下一首/入队`（小位移回弹、多选互斥），队列中枢为 `当前队列 (N)` / `命名队列 (N/20)` 双分段（保存按钮诚实写「存为命名队列/保存当前队列」）；列表页点歌只开始播放、停留在原页面，播放页从迷你播放器进入；收藏心形在两端统一为红色（脱离主题强调色），多选批量收藏时按选中项显示实心/空心并可双向切换；Android 播放页为居中三行夹心歌词预览（prev/cur/next 无竖线，当前行 20 sp accent 加粗、上下 14 sp、越界不换行空格占位等高），整块（含留白）点击进全屏歌词查看页，底 5 键为 `工具/歌词/队列/添加到/词`（`工具` 为真 BottomSheet，`添加` 与歌词搜索也升级为真 `ModalBottomSheet`），传输排统一左模式右心形；标题与歌词共用同一张封面取色背景，没有独立底色或分隔线，歌词上下边缘渐隐淡出；逐字进度改为按像素裁剪、进度条按帧推进（控制器每 500 ms 采样一次，界面在两次采样之间用帧时钟外推），填充不再逐字跳格；播放页与全屏歌词页的背景漂移在暂停时停止，页面不再每帧重绘整屏。Android 通知栏的媒体卡新增收藏与悬浮歌词按钮，上一首/播放暂停/下一首保持居中；锁屏后可显示带同步滚动歌词的全屏播放界面，收藏心形位于底部左侧，顺序/列表循环/单曲循环/随机合并为一个带文字提示的按钮，向左或向右横滑达到 104 dp 阈值（或点击底部 `‹‹ 滑动解锁 ››` 提示）仅关闭 Lilt 锁屏界面（`finish()`，保留原生锁屏布局与进度条/按钮排除区手势，绝不绕过系统锁屏）。PC 与 Android 都会记住随机/循环；Android 退出后重新进入会在首页底部恢复上次歌曲并暂停，点播放从上次进度继续；PC 同时恢复主窗口、桌面歌词和迷你播放器位置。两端启动、切换到前台或曲库来源变化时会在后台静默刷新曲库，不再显示自动扫描提示；PC 监听曲库文件夹，Android 监听系统 MediaStore，新增歌曲会自动出现，手动重新扫描仍显示进度。PC 与 Android 的“关于与更新”支持手动检查 GitHub Releases，发现新版本后自动下载安装包。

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

如需把调试包同步到 `base/app/Lilt-0.3.0-debug.apk`（该文件不入库）：

```powershell
Copy-Item base/app/android/app/build/outputs/apk/debug/app-debug.apk base/app/Lilt-0.3.0-debug.apk -Force
```

构建 release 包（默认未签名，正式分发前需自行配置签名）：

```powershell
Push-Location base/app/android
.\gradlew.bat bundleRelease
Pop-Location
```

## 验收证据与界面原型

- `prototypes/ui-lab/`：**界面 Baseline 复刻 ↔ R1「Lilt 声场」HTML 原型与评审台**（R1 现已直接作为 PC 与 Android 原生界面落地；HTML 保留 Baseline 对照与全量自测，自测仍 892 断言 0 失败）。双击 `prototypes/ui-lab/index.html` 即可离线打开；说明见 `prototypes/ui-lab/README.md`、`DESIGN-SYSTEM.md`（第 8 节为原生落地实施记录，第 9 节含原生验收实测结果）与 `screen-matrix.md`。
- `base/app/checks/ui-html-lab/reference/`：本轮从真实 release 构建（PC）与 Android 模拟器实抓的原生参考图（本地 gitignored 目录，不入库；精选压缩白名单图另存于 `prototypes/ui-lab/reference/`）。
- `base/app/checks/ui-html-lab/html/`：HTML 原型自动化自测报告（`verify-report.json`）与验收截图（由 `prototypes/ui-lab/tools/verify_lab.py` 生成）。
- `base/app/checks/scripts-preserved/`：从早期检查目录中保留下来的本地辅助脚本（如像素差对比 `pixel_diff.py`、帧统计解析等；本地 gitignored）。
- `base/app/checks/native-r1-verify/`：R1 原生落地后的本地验收证据（PC 90 场景隔离截图矩阵、PC 聆听室 11 项交互规则像素差分报告、Android `lilt_ui_ref` 模拟器 74 项实机端到端报告与截图；本地 gitignored，不入库）。
- `docs/online-lyrics.md`：在线歌词来源、隐私与限速说明

> 早期各轮迭代的临时截图目录（`checks/round-*`、`shots/*.png`、`base/checks/` 等）已完成历史使命并清理（可恢复删除），不再作为当前界面依据。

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
