# Lilt UI Lab — Baseline 现状复刻 ↔ R1「Lilt 声场」HTML 原型与评审台

本目录是 Lilt 界面升级的**纯本地 HTML + CSS + JavaScript 高保真原型与对比评审台**。

- **Baseline（现状）**：对照冻结提交 `198456e474b4ec928e95c15edeadb4d24d24792a` 的真实 Rust egui PC 与 Kotlin Compose Android 界面源码和真机实抓截图逐屏复刻（含真实细节：PC 13 项侧栏、底部条 5 钮排布、窄屏单列播放页、歌词乱码 `pages.rs:1915–2015` 与窄头预留 5 画 6 可选缺陷复现、Win11 迷你白标题条；Android 的 Home 分区、底部 QueueButton 横条、`AlertDialog` 形态的添加到歌单、唯一真 `ModalBottomSheet` 队列浮层、全屏歌词搜索 Dialog、锁屏页与 5 行歌词窗等）。
- **R1「Lilt 声场」**：现代流媒体骨架 + Hi-Fi 精度点缀 + 弹性动效分级（双模 Operate / Experience），内置**新旧 IA 切换对照**，可在同一曲库数据下并排比较。
- **零改动原生代码**：当前阶段没有修改任何 `base/app/src/**`（Rust）或 `base/app/android/app/src/**`（Kotlin）文件。请先审 HTML，确认方向后再进入原生迁移。
- **零构建、零依赖、零网络**：不需要 `npm`、不需要起本地服务器、没有任何 CDN 或外链字体/图片/脚本；`file://` 协议下直接双击 HTML 文件即可完整运行。所有链接解析（含夸克 `/dp/` Base64）均在本地完成，**不发任何 HTTP/HTTPS 请求**。

---

## 1. 快速打开（双击即用）

| 文件 | 用途 | 说明 |
| --- | --- | --- |
| **`index.html`** | **评审台（推荐首选）** | 支持「现状 / R1 / 同状态并排对比」、PC 与手机切换、新旧 IA 切换、分组场景地图、主题/皮肤/强调色/语言/字号实时控制、多尺寸视口与自动缩放、原生参考图抽屉、跨帧动作联动、自动轮播、体检叠加层。 |
| `pc.html` | PC 独立预览页 | 顶部自带 34px 深色工具条（切 Baseline/R1、新旧 IA、皮肤、明暗、语言、快速跳场景）；按 `Ctrl+Shift+L` 可隐藏/恢复该工具条，让画面 100% 占满窗口。 |
| `mobile.html` | Android 独立预览页 | 同上，内置状态栏/手势条/三键导航模拟与手机比例视口。 |

> 直接双击 `pc.html` 或 `mobile.html` 时页面默认是普通桌面窗口尺寸；在评审台 `index.html` 中手机画面会按精确 dp 视口（如 `411×914`）用 CSS `transform: scale()` 缩放显示，**iframe 内部真实 `window.innerWidth/innerHeight` 严格等于设定像素**，不受外层缩放影响。

---

## 2. 评审台 `index.html` 使用指南

### 2.1 顶部三视图与双平台
- **现状 Baseline / R1 声场 / 并排对比**：并排模式下左边永远是 Baseline（固定现状 IA），右边永远是 R1（可切新/旧 IA）。
- **PC 桌面 / Android 手机**：一键切换两台/两台帧的平台载体（自动保持当前场景，若当前场景为另一平台专属则落到该平台默认首页）。

### 2.2 左侧场景地图
- 按源码功能分组（页面与浏览、详情页、队列、搜索与夸克、播放与歌词、菜单与下拉、弹窗与面板、设置与均衡器、主题皮肤、状态与异常、伴随窗与系统、Android 外围与权限）展示 **128 个规范场景**（PC 适用 82 个、Android 适用 99 个，跨平台去重后共 128 个）。
- 默认只显示当前平台适用的场景；勾选「显示另一平台专属场景」后，点击另一平台的专属场景会**自动切换平台**并落到该场景。
- 顶部搜索框支持按中文名、英文 ID、源码锚点过滤场景。

### 2.3 新旧 IA 对照（R1 专属）
左侧栏「信息架构对照（R1）」可切换：
- **新 IA（默认）**：手机常驻 4 底 Tab（首页/曲库/搜索/队列）+ 悬浮迷你条（右侧模式/播放圆钮/心形）；PC 精简 6 项侧栏 + 上下文停靠栏 + 曲库胶囊。
- **旧 IA 对照**：保留 R1 的视觉 token 与组件质感，但骨架换回 Baseline 的信息架构（手机 Home 分区 + QueueButton 横条、无底 Tab；PC 13 项侧栏），用于分离「改 IA」与「换皮肤」的效果。

### 2.4 工具条开关（默认全部体检/调试开关关闭）
- **皮肤 / 明暗**：6 套皮肤包（Classic、提瓦特、新艾利都、霓虹、简约·轻松、自定义壁纸）× Classic 明/暗/纯黑/昼夜/系统。选「跟随场景默认」时点击皮肤场景（如「提瓦特皮肤」）会自动展示对应皮肤；手动选定皮肤后跨场景保持。
- **强调色**：R1 统一 6 色（ember/sage/cobalt/rose/gold/violet）+「自动」。手动指定后 Baseline 帧自动映射到最接近的原生强调色（如 `cobalt` 在 Baseline Android 映射 `sky`）。
- **视口预设**：PC `1180×780 / 1440×900 / 1024×700 / 900×600 / 720×540`；手机 `411×914 / 360×800 / 360×640 / 914×411 横屏 / 840×1180 平板竖 / 1180×840 平板横`，支持自定义宽高。带 `viewportHint` 的场景（如 `pc-now-single-col`）会自动调整视口。
- **手机专属**：手势/三键导航切换、音频权限（已授予/未请求/已拒绝）、悬浮窗权限开关。
- **并排联动操作**（默认开）：在某一侧帧里点击按钮/菜单（播放、切歌、模式、收藏、Tab、排序、弹窗确认等），动作通过 `postMessage` 同步到另一帧执行（接收端通过 `exec` 命令执行且不回传 `action`，从协议上杜绝回声死循环）。文本框打字不联动，方便各自独立测试输入法与光标。
- **冻结时钟 / 减少动态 / 原生 raw 缺陷 / 对齐框 / 体检层**：
  - `原生 raw 缺陷` 开启后显示 `pages.rs` 歌词设置原生字面 `????` 乱码，以及 PC 窄播放头「预留 5 钮画 6 钮」侵入标题尾部 36px 的原生缺陷（默认关闭时这两项均已修正不重叠）。
  - `体检层` 开启后每帧上方汇总「对比度启发式不足 / 小触控目标 / 裁切风险」计数，并在帧内标色高亮（默认关闭）。

### 2.5 原生参考图抽屉
点击右上角「原生参考图」展开右侧抽屉：
- 展示本轮从**真实 release PC 构建与专用模拟器**实拍并压缩的本地 JPG（`reference/pc/` 64 张、`reference/android/` 80 张），支持点击放大查看。
- **曲库差异说明**：部分 PC 原生图拍摄时使用的是本机原有曲库（如 `7 Rings` 等），HTML Baseline 与 R1 统一使用 47 首共享夹具（`js/fixture-data.js`），便于在完全一致的数据下比较布局、层级与交互。
- **桌面隐私保护**：PC 桌面歌词锁定态是透明穿透窗口，桌面区域抓屏不可避免地带有后方桌面壁纸或其他应用窗口像素。因此这类伴随窗抓屏**一律不打包进 `prototypes/ui-lab/`**，仅保留在本地 gitignored 目录 `base/app/checks/ui-html-lab/reference/pc/`；抽屉遇到这类场景时会明确显示本地路径与原因，绝不把桌面像素带进原型资产或提交包。

### 2.6 键盘快捷键（焦点不在输入框/下拉框时）

| 按键 | 评审台 `index.html` | 独立页 `pc.html` / `mobile.html` |
| --- | --- | --- |
| `1` / `2` / `3` | 切到 Baseline 单帧 / R1 单帧 / 并排对比 | — |
| `[` / `]` | 上一个 / 下一个场景 | — |
| `R` | 重新同步所有可见帧到当前场景 | — |
| `Esc` | 关闭说明弹窗，并向所有可见帧发送 Esc/Back | PC：按 `菜单 → Modal → 队列抽屉 → 播放页 → 多选 → 搜索词` 顺序逐层关闭；手机：触发 Android Back 规则 |
| `Space` | （在子帧内聚焦时生效）播放/暂停 | PC：播放/暂停（输入框或按钮焦点除外） |
| `Ctrl+K` 或 `Ctrl+F` | — | PC：聚焦顶部搜索框 |
| `Ctrl+←` / `Ctrl+→` | — | PC：上一首 / 下一首 |
| `Ctrl+Alt+Space / ← / → / ↑ / ↓ / L` | — | PC：模拟全局热键（开关 `globalHotkeys` 开启时生效：播放/切歌/音量 ±5%/桌面歌词） |
| `Ctrl+Shift+L` | — | 独立页隐藏/恢复 34px 工具条 |

在子帧内部点击后键盘事件由该 iframe 接收；焦点在评审台外框时快捷键由评审台接收。

---

## 3. URL 参数直达（可收藏、可拼链接）

### 3.1 `pc.html` / `mobile.html`

| 参数 | 可选值与默认 | 说明 |
| --- | --- | --- |
| `design` | `baseline`（默认）或 `r1` | 设计版本 |
| `ia` | `new` 或 `legacy`（R1 默认 `new`，Baseline 恒为 `legacy`） | 信息架构模式 |
| `route` | 路由名，如 `player`、`songs`、`settings`、`equalizer`、`queues`、`lyrics-view` | 初始路由（不给时 Baseline PC 为 `folders`、R1 PC 为 `home`、手机为 `home`） |
| `scene` | `js/scenes.js` 中的场景 ID，如 `lockscreen`、`lyrics-search`、`pc-mini-player` | 直接应用场景预设（优先于 `route` 后的默认页，应用完整状态补丁与弹层） |
| `pack` | `classic` / `genshin` / `zzz` / `neon` / `soft` / `custom` | 主题皮肤包（默认 `classic`） |
| `theme` | `dark` / `light` / `black` / `day_night` / `system` | 明暗模式（默认 `dark`） |
| `accent` | `ember` / `sage` / `cobalt` / `rose` / `gold` / `violet` | 强调色（默认 `ember`） |
| `lang` | `zh`（默认）或 `en` | 界面语言 |
| `fontScale` | 数字，如 `1`、`1.15`、`1.3` | 字号缩放 |
| `nav` | `gesture`（默认）或 `3btn` | 手机底部导航方式 |
| `perm` | `granted`（默认）/ `denied` / `prompt` | 手机音频权限状态 |
| `overlayPerm` | `1`（默认）或 `0` | 悬浮窗权限 |
| `rawBugs` | `1` 或 `0` | 是否开启原生乱码与窄头重叠缺陷复现 |
| `miniNativeCaption` | `1`（Baseline 默认 `1`）或 `0` | Baseline PC 迷你播放器是否显示 Win11 白标题条 |
| `reduceMotion` | `1` 或 `0` | 减少动态效果 |
| `freeze` | `1` 或 `0` | 冻结播放时钟（适合稳定截图对比） |
| `clean` | `1` 或 `0` | 纯净模式（无独立页顶部工具条，纯应用画面） |
| `embed` | `1` 或 `0` | 嵌入模式（供 `index.html` 的 iframe 使用，开启 `postMessage` 状态上报） |

常用示例（相对路径或 `file:///E:/Codeing/ai-workspace/musicolet_craft/prototypes/ui-lab/` 前缀下均有效）：

```text
index.html
pc.html?design=baseline&clean=1
pc.html?design=r1&scene=player
pc.html?design=r1&scene=lyrics-search
mobile.html?design=baseline&scene=player
mobile.html?design=r1&scene=player
mobile.html?design=r1&scene=lockscreen
mobile.html?design=r1&scene=lyrics-search
mobile.html?design=r1&theme=light&accent=violet
```

### 3.2 `index.html` 参数
支持 `?view=compare|baseline|r1`、`platform=pc|android`、`scene=<id>`、`ia=new|legacy`、`ref=1`（默认展开参考图抽屉）、`tour=1`（自动开始轮播）。其余外观与视口可在页面上直接操作。

---

## 4. 共享数据夹具与状态机说明

- **共享夹具 `js/fixture-data.js`**：47 首曲目（含中文、英文、长歌名、纯器乐、无歌词、歌词未找到 `t20`、多版本候选 `t23`、歌词获取失败 `t24`、纯音乐 `t25` 等状态样本；含真实 MediaStore `androidMediaId` 与 64 位 `androidAlbumId` 字符串）、5 个歌单（`101` 含 10 首有效曲目 + 1 个失效 `pcKey` 引用）、3 个命名队列（活动队列 `201`）、默认播放曲 `t11 晚风经过旧车站`（进度 `23.4s`）、带 `//` 译文的 LRC 样例、收藏与听歌天数数据、重复组与失效引用表。
  - 注意：64 位 `androidAlbumId` 以字符串存储，避免 JS `Number` 精度丢失导致封面取色 `% 5` 恒为 0；Android 封面渐变算法严格对齐 `Components.kt::artBrush`（`abs(albumId) % 5` 映射原生 5 组色板），PC 封面 SVG 严格对齐 `widgets.rs::draw_cover`（含最小 9px 字号下限与圆/点阵几何）。
- **纯前端状态机 `js/store.js`**：管理 `route` / `navStack` / 弹层栈 / 多选 / 手势（Pointer 事件跟踪）/ 播放时钟局部 DOM 同步（`syncPlaybackDom` 只更新进度文字、滑条填充、当前歌词行与预览节点，不整页 `innerHTML`）。
- **场景确定性重置 `js/scenes.js`**：每个场景应用前重置临时弹层、选中、皮肤、路由参数、当前曲目到默认夹具状态，再应用场景专属 patch（非破坏性，不乱改持久夹具，空收藏与隐藏规则等场景在切换走时自动还原）。
- **宿主桥接（`file://` 安全）**：`index.html` 与子 iframe 在 `file://` 下属于跨源隔离上下文，因此**全程只通过 `window.postMessage` 通信**，不访问 `iframe.contentDocument`：
  - 宿主 → 子帧：`{ source: 'lilt-lab-host', cmd: 'patch' | 'applyScene' | 'exec' | 'audit' | 'navigate' | 'escape' | 'back' | 'ping', ... }`
  - 子帧 → 宿主（`embed=1` 时）：`{ source: 'lilt-lab-frame', type: 'ready' | 'state' | 'action' | 'sceneApplied' | 'auditResult' | 'pong', ... }`

---

## 5. 自测与验证

### 5.1 运行全量自测

本仓库会话中自测使用的 Python 虚拟环境（已安装 Playwright、Pillow 等）：

```powershell
C:\Users\abcd\AppData\Local\Temp\opencode\lilt-ui-venv\Scripts\python.exe -X utf8 prototypes\ui-lab\tools\verify_lab.py
```

如果在本机其他 Python 环境复跑，只需安装 `playwright` 并保证本机已装 Chrome（脚本默认使用 `C:\Program Files\Google\Chrome\Application\chrome.exe`，可通过环境变量 `LILT_LAB_CHROME` 指定其他 `chrome.exe` 路径，无需 `playwright install` 下载浏览器）：

```powershell
$env:LILT_LAB_CHROME = "C:\Program Files\Google\Chrome\Application\chrome.exe"
python -X utf8 prototypes\ui-lab\tools\verify_lab.py
```

### 5.2 自测覆盖范围与最近结果

最近一次完整自测结果（运行后自动更新 `js/selftest-summary.js`，评审台右上角徽章同步显示绿色「自测通过」）：

- **全场景矩阵**：**543 次场景渲染检查全部通过**（PC 3 种模式 × 82 场景 = 246；Android 3 种模式 × 99 场景 = 297；覆盖 Baseline、R1 新 IA、R1 旧 IA，核对声明的 Dialog / Sheet / 菜单真实打开、R1 Android 选择类与歌词搜索为真 BottomSheet、断网失败文案存在、无 `undefined`/`NaN` 残留；并在全部 6 种平台/设计/IA 组合下额外断言**所有非禁用、非输入类的 `data-act` 控件都有已注册动作处理器（零哑按钮）**）。
- **真实交互断言**（总计 **892 条断言** 全部通过，全部使用 Playwright 真实鼠标点击、键盘打字、Pointer 拖拽、`set_input_files` 文件导入、`select_option` 控件切换）：
  - 播放/暂停、四态模式循环回起点、切歌连续性、红心切换、倍速弹窗 1.25× 应用并关闭、睡眠定时启动、A-B 循环与单曲停止；
  - 搜索逐字输入光标保持（`activeElement` 不变、`value` 连续、结果实时过滤）与 R1 设置内搜索过滤保焦点；
  - 多选真实勾选 3 首后批量收藏、新建歌单输入启用确认键与 `Enter` 提交、添加到歌单与向歌单添加歌曲的实时查询过滤（保焦点）；
  - 命名队列 20 个上限拒绝第 21 个、歌单移除撤销 `undo-last` 按原位置恢复及点击 Toast 撤销按钮；
  - `.lrc` 文件通过 `FileReader` 真实读取导入草稿并保存到曲目、歌词偏移更新、书签笔记保存；
  - 夸克链接 4 类纯本地解析（直接链接+`pwd=`、`/dp/` Base64 解码、详情页 `DetailPageOnly` 提示、未识别文本）与 Rust `quark_link.rs` 原生单测向量逐位一致、中文「提取码：xxxx」解析及弹窗实时预览 DOM 更新；
  - PC 键盘 `Space`、`Ctrl+→`、`Ctrl+Alt+Space`、`Ctrl+K`、`Esc` 逐层优先级；Android 底 Tab 切换、旧 IA 对照无 Bottom Tab、Back 规则（详情页返回、弹窗优先、根返回退到模拟桌面并能点回 Lilt）；
  - Pointer 手势：迷你播放器左滑提交切歌、小位移（18px）拖动预览跟随并弹簧回弹不换曲、R1 行左滑吸附露出底层两个按钮且**真实点击露出的「入队」按钮使队列 +1**；
  - 菜单锚定几何：Android Baseline 与 R1 的排序菜单（场景方式打开 + 真实点击按钮两种路径）、行 `⋯` 菜单（首行与第 6 行）、播放器 `⋮` 14 项长菜单（含 `360×640` 限高可滚不越底）、歌单/队列 `⋯` 菜单，右缘均距屏右 `12px`（±2px）且不越左右/上下边界、非屏幕居中；独立页带 34px 工具条时仍紧贴按钮下方 `4px`；点透明背景层关菜单；PC 排序菜单仍左对齐按钮下方不变；
  - R1 歌词排版与跳转：R1 播放页三行预览为「上一行/当前行/下一行」居中、无左竖线、当前行字号比上下大 ≥4px（`20px` vs `14px`），用 DOM `Range` 实测文字渲染中心与容器中心偏差 `< 8px`；`syncPlaybackDom` 局部刷新后三行同步更新；真实点击预览文字与点击预览留白边距都进入 `lyrics-view`；`lyrics-view` 歌词行、译文与纯文本无时间轴歌词均居中（Range 文字中心偏差 `< 8px`）且点行跳播仍有效；Baseline 播放页紧凑预览与歌词页保持原生不变（守卫断言）；
  - 锁屏手势与安全语义：Baseline 上滑露出 Keyguard；R1 左右双向横滑均可露出 Keyguard（`data-lock-dir='both'`、`‹‹ 滑动解锁 ››` 朝外双向箭头单行提示，文案保留「滑动解锁」）：真实 Pointer 左滑 `-150px` 向左滑出露出 Keyguard、真实右滑 `+150px` 向右滑出也露出 Keyguard，小位移左滑 `-30px` 与小位移右滑 `+30px` 都弹簧回弹、上滑不触发、**从进度条上向左或向右横滑都不触发解锁**，点击底部「滑动解锁」提示按钮同样触发；两者都**不绕过系统锁屏**（露出 PIN 盘后点重锁恢复 → 再进入 Keyguard 点击数字 `1/2/3/4` 经系统 PIN 验证进入模拟桌面 → 点击返回条回到 Lilt 锁屏）；
  - PC 专项审阅改动（本轮新增）：PC R1 设置去掉左侧分类栏，7 个分类胶囊与搜索框在同一顶行、位于全部结果上方，结果区全宽对齐 `.r1-page-inner`（≥880px 宽），窄屏换行无横向溢出且分类点击/搜索保光标照旧，Android 设置保持不变；PC R1 聆听室默认歌词打开且无 `歌词` 页签按钮、右上只有 `队列`/`详情`，右区背景透明/0 边框/0 非按钮底线，歌词 Range 文字中心偏差 `< 8px`、无左竖线、当前行浅底胶囊宽度贴合文字，点 `✕` / 再点当前按钮 / 点右侧外空白背景都关回默认歌词且不退出播放页，面板内点击不误关，`音效与工具` 与 `偏移` 弹层点外部或 `Esc` 优先关闭，左上 `⌄` 退出后重进恢复默认歌词，PC Baseline `np-pane-tab` 不变；
  - 多视口（PC `1440×900 / 1180×780 / 900×600 / 720×540`，手机 `411×914 / 360×800 / 360×640 / 横屏 914×411`）无横向溢出、播放圆钮水平居中、横屏双栏封面不被压扁保持正方形、三键导航渲染；
  - PC 窄头默认 `6` 个 30px 按钮零重叠，与 `rawBugs=true` 时精确 **36px** 侵入长歌名尾部（与原生 `now_playing.rs` 一致）对比截图断言；
  - R1 主题对比度：Classic 深色/浅色/纯黑 3 模式 + 5 套皮肤在两种平台各 × 6 强调色组合下，文本/背景 WCAG 对比度全部 ≥ 4.5；
  - 评审台集成测试：双 iframe 加载、`lyrics-search` 在 Baseline 帧为 Modal、在 R1 Android 帧为 BottomSheet 的同场景映射，iframe 精确 `411×914` 内部视口；
  - 全程**路由拦截并断言 0 外部 HTTP/HTTPS 请求、0 未捕获 `pageerror`、0 `console.error`**。

### 5.3 输出位置（均 gitignored，不污染版本库）

- 自测报告 JSON：`base/app/checks/ui-html-lab/html/verify-report.json`
- 自测过程截图：`base/app/checks/ui-html-lab/html/`
- 精选干净对比截图（`clean=1`）：`base/app/checks/ui-html-lab/html-clean-showcase/`
- 本轮原生 release 实抓未压缩参考图（本地保留）：
  - PC 主窗口与伴随窗原图：`base/app/checks/ui-html-lab/reference/pc/`
  - Android 模拟器原图：`base/app/checks/ui-html-lab/reference/android/`
- 原型内打包的精选压缩参考图（供评审台离线显示）：`prototypes/ui-lab/reference/`（附 `manifest.js` 与 `README.md` 说明来源与隐私筛选规则）

---

## 6. 目录结构

```text
prototypes/ui-lab/
├─ index.html               # 评审台（纯原生 HTML/CSS/JS，postMessage 驱动双 iframe）
├─ pc.html                  # PC 独立入口
├─ mobile.html              # Android 独立入口
├─ README.md                # 本文（使用、参数、自测说明）
├─ DESIGN-SYSTEM.md         # R1 设计规范、token、映射表、逐项设置映射与原生文件级迁移指南
├─ screen-matrix.md         # 全场景对照矩阵（自动从 scenes.js 生成）
├─ design-tokens.json       # R1 语义 token 契约（已接入原生 Rust 与 Compose，nativeWired: true）
├─ css/
│  ├─ base.css              # 共享 token、控件、弹层/Sheet/菜单、EQ、歌词、审计样式与共用 R1 原语
│  ├─ pc-baseline.css       # PC Baseline 专属样式（含窄头/伴随窗）
│  ├─ pc-r1.css             # PC R1 壳、聆听室、详情 Hero 与设置样式
│  ├─ mobile-baseline.css   # Android Baseline 样式（含锁屏、悬浮歌词、权限、小组件、通知）
│  └─ mobile-r1.css         # Android R1 样式（4 底 Tab、悬浮迷你条、播放页、左滑、BottomSheet）
├─ js/
│  ├─ fixture-data.js       # 47 曲共享夹具（含 64 位 androidAlbumId 字符串与歌词/状态数据）
│  ├─ icons.js              # 本地 SVG 图标集（PC 线性 + Material 3 填充圆角两套风格）
│  ├─ data.js               # 封面 SVG/取色、LRC 解析、9 排序/拼音搜索、22 EQ 与曲线、频谱、主题映射、夸克本地解码
│  ├─ components.js         # 封面、PC/手机行、R1 行（含左滑底层）、传输组件、EQ 面板、歌词行构建器
│  ├─ store.js              # 状态机、路由/Back/Esc、actionRegistry 作用域分发、局部刷新、手势引擎、宿主桥
│  ├─ dialogs.js            # 全部 Modal / Sheet / Menu / Popover 渲染与动作处理
│  ├─ r1-shared.js          # R1 7 分类全设置项目录、设置内搜索、共享设置与状态徽章函数
│  ├─ pc-baseline.js        # PC Baseline 全部页面与窗口渲染、PC 专属动作
│  ├─ mobile-baseline.js    # Android Baseline 全部页面与外围系统界面渲染、手机专属动作
│  ├─ pc-r1.js              # PC R1 全部页面、聆听室、停靠栏与动作
│  ├─ mobile-r1.js          # Android R1 全部页面、播放页、工具 Sheet、左滑与动作
│  ├─ scenes.js             # 128 个规范场景定义与确定性 applyScene
│  ├─ lab.js                # 帧启动、URL 参数解析、独立页工具条、键盘快捷键、LiltFrame API 与消息桥
│  └─ selftest-summary.js   # 由 verify_lab.py 自动覆写的最近自测摘要（供 index.html 徽章读取）
├─ reference/               # 精选压缩原生参考图 JPG + manifest.js + README.md（隐私筛选后资产）
└─ tools/                   # 可复现脚本（见下表）
```

### 工具脚本（`tools/`）

| 脚本 | 用途 |
| --- | --- |
| `verify_lab.py` | **全量自测主脚本**（8 大测试组，全绿返回退出码 0 并刷新 `selftest-summary.js`） |
| `smoke_lab.py` | 快速场景冒烟（543 次场景遍历 + 精选截图，约 1 分钟内出结果） |
| `test_workbench.py` | 评审台 `index.html` 桥接与交互专项检查 |
| `build_docs.py` | 重新生成 `design-tokens.json`、`screen-matrix.md` 与 `DESIGN-SYSTEM.md` 中的逐项设置映射表区段 |
| `prepare_reference_assets.py` | 从原生实抓目录压缩白名单参考图到 `reference/`，自动跳过含桌面背景的伴随窗抓屏 |
| `make_fixture.py` / `stringify_album_ids.py` | 夹具生成与 64 位 `androidAlbumId` 字符串化精度保护 |
| `capture_pc_reference.py` / `capture_pc_clean_extras.py` / `capture_android_reference.py` / `capture_android_topup.py` / `capture_android_topup2.py` | 从真实 PC release 与 Android 模拟器抓取原生参考截图的采集脚本（保留供复现） |
| `capture_pairs.py` / `capture_system.py` / `capture_final_clean.py` | 生成新旧对比拼图、系统外围图与精选干净截图 |
| `extract_strings.py` / `source-strings.json` / `make_contact_sheets.py` | 原生文案提取、锚点核对与参考图缩略拼版辅助工具 |

---

## 7. 下一步停点约定

当前停点：**HTML 原型已完整实现并通过全量自测，交给你审阅。**

请重点在 `index.html` 中体验：
1. 「并排对比」下 R1 新 IA 与 Baseline 的骨架差异，以及切到「旧 IA 对照」后的纯视觉差异；
2. PC 聆听室（默认居中歌词、右上仅队列/详情、`✕` 或空白点击关回歌词、无框无分界线）、顶部横向 7 分类设置（无左侧分类栏）、详情 Hero 与歌词搜索双栏弹窗；
3. 手机 4 底 Tab + 悬浮迷你播放器（左右滑切歌）、行左滑、靠右对齐在按钮正下方的各类下拉/溢出菜单、播放页**居中三行夹心预览**（无左竖线、当前行更大，点击进全屏歌词页）与**居中歌词查看页**、`工具` BottomSheet、歌词搜索 BottomSheet，以及 R1 **左右双向「滑动解锁」（`‹‹ 滑动解锁 ››`，向左滑或向右滑均可）露出 Keyguard**（Baseline 左屏保留上滑对照）的完整流程。

你确认 HTML 方向（以及是否调整任何 IA / 布局细节）后，我们再按 `DESIGN-SYSTEM.md` 第 8 节进入 Rust / Compose 原生迁移。
