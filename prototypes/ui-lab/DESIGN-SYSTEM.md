# Lilt R1「Lilt 声场」设计系统与原生迁移规范

> 状态：**已接入原生（R1「Lilt 声场」已直接作为 PC Rust egui 与 Android Compose 默认界面落地；HTML Baseline/R1 原型与全量自测保留作对照）**
> 原型实时真相源：`prototypes/ui-lab/js/data.js`（`r1Palette` / `R1_ACCENTS` / `applyThemeVars`）与 `css/base.css`；原生调色板真相源：PC `base/app/src/theme.rs`、Android `library/R1ThemeSpec.kt`。
> 机器可读 token 契约：[`design-tokens.json`](design-tokens.json)（`proposal: false, nativeWired: true`）。

---

## 1. 设计定位与核心原则

R1「Lilt 声场」在保留 Lilt **本地优先、无账号、零虚构云推荐、全功能完整**的前提下，给 PC 与 Android 提供一套统一的现代流媒体骨架 + Hi-Fi 精度点缀 + 分级弹性动效。

### 1.1 双模原则（Operate / Experience）

| 模式 | 适用界面 | 视觉与运动规则 |
| --- | --- | --- |
| **Operate（工具态）** | 曲库、搜索、详情列表、队列中枢、均衡器、设置、各类选择弹窗 | 安静、高可读、稳定表面层级；文字与交互对比度 ≥ 4.5:1；**不跑持续背景漂移/呼吸动画**；触控目标充足（图标按钮 ≥ 38–48dp）。 |
| **Experience（体验态）** | PC Listening Room、Android 全屏播放页、歌词查看器、锁屏播放页、桌面歌词、悬浮歌词 | 由封面衍生色与「光丝」频谱主导氛围；**暂停即静止**（频谱停在当前帧、封面光晕/呼吸停止）；开启系统或应用「减少动态」时立即退化为短淡入/即时切换。 |

### 1.2 原生落地性能硬约束（迁移时必须遵守）

1. **不叠实时玻璃模糊、不升依赖/BOM**：桌面 egui 不使用逐帧多层高斯模糊；氛围背景使用封面取色生成的低成本径向渐变与预计算/预模糊贴图。Android 保持当前 Compose BOM 不变，用 `graphicsLayer`、预绘制/预模糊 `Bitmap` 与 `Canvas` 绘制，不引入第三方毛玻璃库。
2. **暂停静止（沿用并强化现有节流）**：PC 沿用 `app.rs` 已有规则——仅播放中且开启可视化，或入场/过渡进行中时请求 16ms 重绘；暂停且过渡结束后不调度持续 repaint。Android 播放页光晕、光丝频谱与背景漂移在 `!isPlaying` 或 `reduceMotion` 时停止 `rememberInfiniteTransition` / 帧回调。
3. **复用现有 64 段 FFT 原子快照**：频谱不重做音频链路。PC 读 `spectrum.rs` 的 `BANDS = 64`（1024 点 Hann 窗 radix-2 FFT、60 Hz–12 kHz 对数采样）原子数组；Android 读 `playback/SpectrumAnalyzer.kt` 的 `SPECTRUM_BANDS = 64` 快照。光丝视觉只是同一 64 段快照的不同绘制映射。
4. **文本输入零整页重绘**：搜索框、设置搜索框、歌词草稿框在 `input` 时只更新结果容器或统计节点 `innerHTML`（`updateSearchResultsOnly` / `updateSettingsSearchDom` / `updateLyricsEditorStats`），绝不替换输入框自身 DOM，保证光标、选区与中文 IME 组合不中断。
5. **能力诚实**：不虚构账号、云歌单、个性化推荐流、AI 歌词生成或后端搜索。本地曲库为空、被规则隐藏、歌词未找到/多版本/获取失败/纯音乐等状态必须如实呈现。

---

## 2. 语义 Token 体系

### 2.1 颜色语义 Token（CSS 变量 ↔ Compose / egui 映射）

原型通过 `applyThemeVars` 把 `r1Palette(pack, mode, accentId, platform)` 写到容器 CSS 变量上。原生落地时建议将同一语义层映射为 Compose `ColorScheme` 扩展字段（或 R1 专用 `LiltColors` 数据类）与 egui `Palette` 字段：

| R1 语义 token | CSS 变量 | 用途 | Compose / egui 落地建议 |
| --- | --- | --- | --- |
| 页面底 | `--bg` | 主页面背景 | `background` / `palette.bg` |
| 深层底 | `--bg-alt` / `--surface-low` | 低层级凹槽、次级底 | `surfaceContainerLowest` / `bg_alt` |
| 侧栏底 | `--sidebar` | 侧栏/导航栏底（PC） | 侧栏容器底色 |
| 卡片面 | `--surface` | 卡片、分组、列表容器、设置组 | `surface` / `surfaceContainer` |
| 抬升面 | `--surface-hi` / `--surface-high` | 悬浮迷你播放器、选中卡片、次按钮底 | `surfaceContainerHigh` |
| 最高面 | `--surface-highest` | 顶层控件、分段选择器底 | `surfaceContainerHighest` |
| 描边 / 强描边 | `--border` / `--border-strong` | 细分隔线 / 卡片或输入框轮廓 | `outlineVariant` / `outline` |
| 主文字 / 次文字 / 弱文字 | `--text` / `--muted` / `--faint` | 三级文字（后两者经 `ensureContrast(..., 4.6)` 兜底） | `onSurface` / `onSurfaceVariant`（次/弱分别保证 ≥4.6） |
| 主强调色 | `--accent` | 选中态、当前歌词、主按钮、播放圆钮 | `primary`（经 `ensureContrast(accent, surface, 4.5)` 校验） |
| 强调高/低 | `--accent-hi` / `--accent-lo` | 播放圆钮渐变、光丝色带、悬停态 | 渐变高光与暗部 |
| 强调色上的字 | `--on-accent` | 实心强调色按钮/圆钮内的文字与图标 | `onPrimary`（由亮度自动选深/浅） |
| 柔和强调底 | `--accent-soft` / `--accent-dim` | 选中胶囊底、图标底、低亮标记 | 深色 alpha 0.17 / 0.08，浅色 0.13 / 0.06 |
| 主色容器 | `primaryContainer` / `onPrimaryContainer` | 徽章容器、信息卡 | `primaryContainer` / `onPrimaryContainer` |
| 辅色 | `--secondary` | 次要标签、均衡器点缀 | 各皮肤副色（Classic 深 `#8ECDB4` / 浅 `#3F7A67`） |
| **收藏红（恒定）** | `--fav-red` / `D.FAV_RED` = **`#E8323C`** | 收藏心形（所有主题、皮肤与模式下唯一不随皮肤变的品牌状态色） | 常量 `Color(0xFFE8323C)` |
| 状态色 | `--good` / `--warn` / `--danger` | 成功/警告/危险（删除等破坏性操作文字与确认钮） | 深/浅模式自动取值（见 `r1Palette`） |

### 2.2 R1 统一 6 强调色（替代两端原本不一致的色板）

| ID | 中文 / 英文 | 深色模式 hex | 浅色模式 hex | 高光 `hi` | 暗部 `lo` | Baseline 旧色映射 |
| --- | --- | --- | --- | --- | --- | --- |
| `ember` | 暖陶 Ember | `#EAA574` | `#B7532E` | `#F7C9A1` | `#D08B57` | PC/Android `ember` 原样保留 |
| `sage` | 鼠尾草 Sage | `#8ECDB4` | `#2F6F5C` | `#B9E4D3` | `#6AA88E` | `sage` 原样保留 |
| `cobalt` | 钴蓝 Cobalt | `#86ABEE` | `#3B62A3` | `#B5CBF5` | `#5E88D2` | Android `sky` 映射为 `cobalt`（`sky` 作为别名仍可读） |
| `rose` | 玫瑰 Rose | `#E795A3` | `#A84462` | `#F3BFC8` | `#C4687A` | `rose` 原样保留 |
| `gold` | 琥珀金 Gold | `#DEBB6E` | `#8A6518` | `#F2D99E` | `#BD9647` | PC `gold` 保留，并首次同步给手机端 |
| `violet` | 暮紫 Violet | `#B4A4F4` | `#624BB0` | `#D0C5FA` | `#8A76D4` | Android `violet` 保留，并首次同步给 PC（PC Baseline 无此色，`switchDesign` 回 Baseline 时映射 `rose` 做近似预览） |

> 对比度保障：`r1Palette` 在返回前对 `accent`、`muted`、`faint` 执行 `ensureContrast(…, surface, 4.5 / 4.6)`。在 Classic 深色、浅色、纯黑与 5 套命名皮肤 × 6 强调色共 96 种组合下，主文字/背景对比度已由 `verify_lab.py` 自动断言 **全部 ≥ 4.5:1**。Baseline 自身保留原生现状（含 Classic 浅色下原生低对比强调色问题，场景 `android-classic-light-contrast-issue` 专门展示对照）。

---

## 3. 形状、间距、字阶与断点

### 3.1 圆角与表面层级（按皮肤包差异化）

| 皮肤包 `pack` | `radiusS / M / L` | `radiusCover` | `radiusCard` | `radiusPanel` | 点缀装饰 `ornament` | 标题字体 `fontDisplay` | `itemGap / contentPad` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `classic`（原味） | 8 / 12 / 18 | 16 | 16 | 20 | `none` | 无衬线展示体 | 10 / 24 |
| `genshin`（提瓦特） | 8 / 12 / 18 | 14 | 16 | 20 | `gold`（金色细线角饰，克制） | `serif` 衬线 | 11 / 26 |
| `zzz`（新艾利都） | 0 / 2 / 4 | 0 | 4 | 6 | `hazard`（硬边/警示斜纹点缀） | 硬朗无衬线 | 8 / 20 |
| `neon`（霓虹） | 10 / 16 / 24 | 20 | 20 | 24 | `aurora`（极光色晕） | 无衬线 | 10 / 24 |
| `soft`（简约·轻松） | 10 / 16 / 24 | 20 | 20 | 26 | `paper`（纸感留白） | 无衬线 | 12 / 28 |
| `custom`（我的壁纸） | 10 / 16 / 22 | 18 | 18 | 24 | `wallpaper`（壁纸底 + 深色遮罩） | 无衬线 | 10 / 24 |

- 圆角胶囊/圆形：`radiusPill = 999`。
- 表面原则：**Operate 页面卡片一律不透明 `var(--surface)`**；只有 `custom` 皮肤允许壁纸层在背景出现，卡片与歌词文字靠 `border` 与不透明/高不透明度表面保证可读。R1 不在列表或卡片上叠多层 `backdrop-filter: blur`（原型 CSS 少量氛围模糊仅用于 modal 遮罩静态一帧与封面 halo，迁移到原生一律改为预模糊贴图或纯径向渐变）。

### 3.2 字阶（支持 `fontScale` 缩放，1dp = 1px 原型标尺）

| 角色 | PC 尺寸/字重 | Android 尺寸/字重 | 备注 |
| --- | --- | --- | --- |
| 页面大标题 | 28–32px / 700 | 26–28sp / SemiBold–Bold（R1 `title-xl` 28sp） | 行高 1.2，紧凑字距 `-0.02em` |
| 详情 Hero 标题 | 30–34px / 700 | 22–24sp / 700 | 封面取色渐变 Hero 内 |
| 播放页曲名 | 24–28px / 700 | 21–23sp / 700 | R1 手机标题左侧大字号 + 右侧书签 |
| 列表行标题 | 13px / 500 | 15sp / Medium（R1 `15px` 标定） | 单行 `ellip` 截断 |
| 列表行副标题 | 11.5px / Regular | 12.5sp / Regular（`--muted`） | `艺术家 · 专辑` |
| 正文 / 设置行 | 12.5–13px | 13–14sp | 标签 13px / 500 |
| 说明 / 徽章文字 | 10.5–11.5px | 11–12sp | 行高 ≥ 1.3 |

### 3.3 响应式断点与窗口尺寸策略

| 规则 | 阈值 | 行为 |
| --- | --- | --- |
| PC 播放页（Baseline 与 R1 聆听室）单列紧凑 | 内容宽度 `< 840px`（1180 窗口扣除侧栏/停靠栏后计算；R1 `cw < 840`） | 封面缩小到 72px 左横排（R1）或 88/104px（Baseline，按高度 `H-136>=420` 判定），隐藏侧栏装饰，控制区钉底 |
| PC 窄窗口壳（Baseline） | `window.innerWidth < 900` | 侧栏收窄、内容 padding 降到 16px、隐藏表格专辑列（`< 780`） |
| PC 右侧上下文停靠栏 | 默认在宽窗口开启（`contextDockOpen = true`） | `settings` 与 `equalizer` 路由**默认自动收起停靠栏**给工具页完整宽度（用户点顶栏停靠栏按钮可通过 `contextDockForceOpen` 强制展开）；切走路由自动复位 |
| PC R1 歌词搜索弹窗 | `window.innerWidth >= 700` 双栏，否则 `候选/预览` 分段 | L 尺寸（760px）左右分栏 vs 窄屏分段 |
| Android 歌曲行时长列 | 宽度 `< 400dp` 隐藏独立时长列（与现状一致），R1 保留弱化小字时长在空间允许时 | 保证心形（40dp）与更多（40dp）触控热区不挤字 |
| Android R1 弹层 | 选择类/工具/歌词搜索使用 `ModalBottomSheet`（宽屏 ≥640dp 歌词搜索双栏），简单确认使用 `AlertDialog` | 详见第 4.5 节弹层矩阵 |

---

## 4. 组件与信息架构规范

### 4.1 统一传输语法（两端共用）

#### `CenteredTransport`（R1 统一模型）
- **左槽（`tp-leading`）**：**单个播放模式按钮**（顺序 / 列表循环 / 单曲循环 / 随机 四态循环，非顺序态染 `--accent`，顺序态用弱色；播放页与锁屏可带小字「顺序」）。
- **中槽（`tp-center`）**：**上一首 / 播放暂停圆钮 / 下一首**——播放圆钮使用 `linear-gradient(135deg, accent-hi, accent, accent-lo)` 实心渐变 + `on-accent` 图标，**几何中心恒定居中**（左右槽 `flex: 1 1 0` 等宽配平，已自动化断言 PC 与 Android 各视口播放钮中心偏差 `< 18px` / `< 14px`）。
- **右槽（`tp-trailing`）**：**红心收藏**（未收藏描边 `--muted` 或当前色，收藏后实心 `#E8323C`）。

> **Baseline 差异真相（已如实复刻）**：PC Baseline 底条/播放页为 `模式 + prev + play + next + 心`（`favorite: null` 时 4 钮 + 1 空槽），手机 Baseline 播放页为中央 `prev/play(70dp)/next` 与贴右的模式钮（带「顺序」小字），Android 锁屏为左心/中央三键/右模式——Baseline 全部按源码原样保留，不提前套用 R1 语法。

#### 迷你播放器（R1 手机）
- 悬浮圆角卡片（`radius 22px`、抬升面 `surface-hi`），置于 4 底 Tab 上方，**不再渲染常驻 QueueButton 横条**。
- 左→右结构：可左右滑动的封面+曲名歌手条（带上一首/下一首预渲染条随手指露出、进度顶线），右侧固定 **`[模式] [播放圆钮] [红心]`**。
- 手势参数：位移激活阈值 `6px`（且横向位移须大于纵向），提交条件 **`位移 ≥ 40px` 或速度 ≥ 560 px/s**，否则 `360ms` 弹簧回弹至 `translateX(0px)`。无邻居方向阻尼系数 `0.28`。
- 场景状态：**浮层覆盖不遮挡列表最后一行**——列表底部预留空间，滚动到底时最后一条完整可见。

### 4.2 PC 信息架构（新 IA vs 旧 IA）

**R1 新 IA（默认 `iaMode = 'new'`）**：
- **精简 6 项主导航**：`首页 / 曲库 / 歌单 / 队列` + 底部 `均衡器 / 设置`（消除原 13 项侧栏与曲库内分段「歌曲/专辑/艺术家/我喜欢」的重复）。
- **曲库内胶囊分段**：`歌曲 / 专辑 / 艺术家 / 我喜欢` + 次级入口（最近添加、排行榜、历史、书签、文件夹在首页宫格/曲库次级入口与搜索直达，全部功能保留）。
- **顶部命令栏**：左侧收纳/返回、居中宽搜索框（`Ctrl K` 聚焦，支持拼音/文件名/艺术家/专辑，分组胶囊 `全部/歌曲/专辑/艺术家/文件夹/歌单`）、右侧状态徽章（`● 本地`、当前皮肤胶囊、语言、桌面歌词、迷你窗、上下文停靠栏开关、头像式主题入口）。
- **可选右侧上下文停靠栏（Context Dock，约 300–320px）**：页签 `正在播放 / 队列 / 详情`；在列表页浏览时也可一眼看到当前曲与队列。
- **底部 82px 播放条**：左曲名/歌手 + 模式四态、中央 `CenteredTransport`、右侧音量滑条 + `音效与工具` 弹层按钮 + 展开聆听室。
- **首页（本地数据仪表盘，不造云推荐）**：问候与「本地音乐，你的节奏」说明、今日/近 7 天/累计听歌卡（数据来自共享 `listenDays` 周一到今天口径）、快捷宫格（我喜欢/歌单/文件夹/最近添加/排行榜/历史/书签/均衡器/夸克链接）、最近播放封面横滑架、命名队列卡、夸克纯本地解码入口卡（附诚实联网说明）。

**R1 旧 IA 对照（`iaMode = 'legacy'`）**：
- 保留 R1 语义色板与按钮质感，但骨架切回 Baseline 的 13 项侧栏与旧入口，方便评审「哪些是 IA 改动的收益，哪些只是换皮肤的收益」。手机同理切回 Home 分区 + QueueButton 横条 + 无底 Tab。

### 4.3 Android 信息架构（新 IA）

- **常驻 4 底 Tab**：`首页`（`home`）、`曲库`（`library`）、`搜索`（`search`）、`队列`（`queues-hub`）。
- **队列中枢 `queues-hub`**：双分段 `当前队列`（直接查看与编辑正在播放的队列，替代旧独立队列浮层入口）与 `命名队列 (N/20)`（20 个命名队列上限、同名策略替换/合并、新建/重命名/删除/装载歌单/导出）。
- **首页**：顶部「Lilt 声场」标题 + 设置直达、今日听歌/近 7 天/本地曲库统计卡、**8 宫格一键直达**（`我喜欢 / 歌单 / 文件夹 / 最近添加 / 排行榜 / 历史 / 书签 / 均衡器`——前 4 项覆盖曲库胶囊之外的入口，后 4 项补齐效率工具）、快速播放（播放全部/随机播放）、最近播放横滑架、你的队列卡、常听排行、夸克链接入口卡（明示 WebView 联网与本地解码离线的区别）。
- **曲库胶囊**：胶囊横排首屏至少完整露出前 4 个核心胶囊 `歌曲 / 专辑 / 艺术家 / 我喜欢`，`歌单 / 文件夹` 紧随可横滑到达（同时首页 8 宫格一键直达，零路径损失）。
- **歌曲行（R1）**：封面 46 圆角 11–12、标题 + 副标、弱化时长、**右侧只保留 `心形 + 更多`**（入队/下一首收进更多菜单、左滑抽屉与多选底栏）；行内嵌「下一首 / 入队」左滑抽屉（位移 `< -52px` 吸附 `-160px` 露出两个 80px 按钮，否则回弹，带互斥关闭其他已展开行）。
- **多选浮动工具栏**：多选时底部弹出悬浮圆角工具栏（取消、已选计数、收藏、加入队列、加入歌单、全选/全不选），不遮挡底 Tab 交互逻辑（由 `selectionMode` 互斥接管底部栈）。

> **原生落地要点（与 HTML 对照的关系）**：两端原生代码直接以 R1 作为界面（**无** `iaMode` 双 IA 开关），HTML 评审台的 Baseline 与 `legacy` 仅作对照保留。原生在诚实能力边界上的差异：Android 原生没有「创建空命名队列」接口，队列中枢保存按钮文案为「存为命名队列 / 保存当前队列」（调用 `vm.saveCurrentQueue` 保存当前播放队列快照）；Android 原生通知权限行读取真实系统 `areNotificationsEnabled` 状态并跳系统通知设置（不用原型模拟开关）；Android 原生锁屏保留原生布局与 `LockScreenTransport`（左心/中央白.18 圆钮三键/右模式带字），仅替换底部 `‹‹ 滑动解锁 ››` 提示与左右双向横滑手势，绝不调用 `requestDismissKeyguard`；悬浮歌词宽度滑条采用原生真实范围 **200–560dp**（`200–360` 为旧文档笔误）；原生 About 副标为真实版本号 + `Lilt 声场`（不写 `UI-only`）；PC 设置所有滑条/分段与搜索行直接绑定 `Settings` 字段并写回 `mark_dirty()`，PC 弹窗 `Modal` 采用 S420/M560/L760 分级宽度。

### 4.4 关键页面形态

1. **PC Listening Room（聆听室）**：
   - 封面衍生双色径向渐变氛围 + 左大封面（`clamp` 最大 280px）+ 标题/艺术家/音质标签（`FLAC / 48.0 kHz / 454 kb/s / 本地`）+ 光丝频谱（带 `LIVE / PAUSED` 状态字）+ 非默认状态徽章（仅在有倍速/A-B/单曲停/定时/EQ 时出现）。
   - 右侧**默认常驻显示歌词**（一进播放页歌词就打开，**没有「歌词」页签选项**）：歌词整列**水平居中** + 译文次级居中，无左侧强调竖线，当前行加粗亮色配**刚好裹住文字的浅底圆角胶囊高亮**（与 Baseline 旧版一致，不全行拉宽），行透明度层级同旧版（`.42/.58/.68/1`），上下边缘软渐隐遮罩（非线条），点行跳播 `lyric-seek`。
   - 顶栏右上角**只保留 `队列` 和 `详情`** 两个切换按钮（以及打开它们时出现的 `✕` 关闭按钮）：点开 `队列`/`详情` 切到右侧对应内容视图；点 `✕`、**再次点击当前已激活按钮**、或**点击右侧 `.r1-room-right` 之外的页面空白背景处**，都会关闭该临时内容并**回到默认显示的歌词**（停留在播放页不退出）。点面板内文字/控件不会误关。退出整个播放页仍用左上 `⌄` 或 `Esc`（每次重新进入播放页都重置为默认歌词态）。
   - **无框、无分界线、无分隔感**：右区 `.r1-room-sheet` 无背景板、`0` 边框、无圆角，删除歌词头部栏与队列头部横线、详情键值行底线（非按钮容器 `border-bottom` 全为 `0`），不加左右竖向分割线，左右共享一整片封面取色氛围渐变。原歌词头部的偏移校准本就在底部左侧 `偏移` 按钮（弹层），`歌词搜索` 与 `编辑歌词` 小图标移至底部左侧 `偏移` 旁，不占右上角、功能全保留。
   - **弹层分层关闭**：`音效与工具` 与 `偏移` 弹层补齐了点外部关闭与 `Esc` 关闭——弹层打开时按 `Esc` 或点空白处**优先只关弹层**（不连带关闭右侧队列/详情视图，也不退出播放页）；弹层全关后再按 `Esc` 才退出聆听室。
   - 底部钉底：进度滑条（时间在两端）+ `CenteredTransport`（左 `偏移` 与窄屏 EQ 快捷钮、右 `音效与工具` 弹层 + 音量 + 单一桌面歌词开关）。窄屏（720×540）下右组改为短标签 `音效` + 音量图标弹层，三组区域互不重叠（已由 Playwright 几何断言覆盖）。
   - `音效与工具` 弹层聚合：均衡器开关/打开、速度滑条与精细弹窗、A-B 设 A/设 B/清除、本曲结束停止开关、睡眠定时 15/30/45/60m 与「本曲后」快捷 chips + 自定义弹窗。
2. **Android 全屏播放页（R1）**：
   - 顶栏：下箭头收起、居中 `正在播放` + `本地 · FLAC`、右侧 `更多 ⋮`（打开原 14 项溢出菜单等价菜单）。
   - 大封面：`min(屏宽 - 64, 320)`（短屏收缩下限 106px，并保证上区 `verticalScroll` 可滚且子项 `flex-shrink: 0` 绝不压扁封面；横屏自动切换为左封面右控制的双栏布局）。
   - 左对齐大标题/艺术家 + 右侧书签钮；精简音质标签（`格式 · kHz · kb/s` + `本地` + 已编辑标签标记）。
   - **居中三行夹心歌词预览**（`上一行 / 当前行 / 下一行` 三行居中、无左侧竖线、无厚卡片底板；当前行 `20px` 加粗 accent 色明显大于上下相邻行 `14px`，越界行用不换行空格占位使三行总高度恒定；整块预览（含文字与留白）点击进全屏歌词查看器 `lyrics-view`；切行时由 `syncPlaybackDom` 局部更新 `.js-lyric-preview-3` 节点，与首屏渲染共用 `U.r1Preview3Html`，即使播放页没有 `.lyric-line` 节点也能随播放进度切行。横屏右栏同步去竖线、居中与字号层级并收紧行距。Baseline 播放页紧凑预览保留原生 `Alignment.Start` 左对齐现状不变）。
   - 底钉区：紧凑光丝频谱、白/强调色 SeekBar（时间在下）、`CenteredTransport`（左模式带「顺序」小字、中央三键、右红心）、底部 5 键 **`工具 / 歌词 / 队列 / 添加到 / 词`**。
   - **`工具` BottomSheet**：分组聚合均衡器、速度、睡眠定时、A-B 设 A/B/清除、本曲结束停止、歌词查看/编辑/搜索、书签、悬浮歌词开关、存为命名队列、加入歌单、标签编辑、夸克网盘链接、删除歌曲——把 Baseline 分散在 14 项菜单与底 5 键的功能收拢到一处可触达面板。
3. **详情页统一 Hero（PC 与 Android R1）**：封面衍生色渐变 Hero 背景、封面 + 类型眉标（专辑/歌单/艺术家）+ 大标题 + 曲数·时长·失效计数 + 主按钮组（播放、随机、添加歌曲、失效定位、导出 M3U、重命名、删除）。
4. **歌词查看器与编辑器**：
   - 歌词查看器（`lyrics-view`）R1 统一**居中大字号**（`lyrics-scroll-inner` `align-items: center; text-align: center` + 歌词行 `width:100%; text-align:center`，含无时间轴纯文本 `.lyrics-plain` 同样居中，多行换行译文也居中）+ 译文次级 + 上下渐隐 + 当前行自动滚动居中（仅播放中平滑滚动，场景切换瞬时精确居中），底钉 `偏移` 弹层 + 搜索 + 编辑 + SeekBar + `CenteredTransport`（点行仍 `lyric-seek` 跳播；Baseline 歌词查看页本已居中保持不变；PC 聆听室歌词经 PC 专项审阅后也已改为水平居中、无左竖线、无外框，见上文 PC Listening Room 项）。
   - 歌词编辑器（`lyrics-edit` 路由与 PC 弹窗双形态）：支持粘贴/LRC 时间轴、`//` 译文合并解析、`.lrc/.txt` 文件本地导入（`FileReader`）、时间偏移微调与前三行预览、恢复默认、保存/清空确认。
   - 歌词缺失 5 态完整保留：未找到（`t20 not_found`）、多版本待选（`t23 ambiguous`）、获取失败（`t24 error`）、纯音乐（`t25 instrumental`）、在线歌词关闭（`onlineLyrics = false`）。
5. **均衡器（两端 R1）**：均有实时响应曲线（SVG 绘制 10 段曲线，明暗/皮肤适配）+ 22 预设 + 10 段 `31.5Hz–16kHz ±15dB` 推子/滑条 + 前级（关闭/余量/提升 + 建议余量提示）、低音增强、虚拟环绕、左右平衡 + 输出设备配置胶囊。Android 补 **`推子 | 滑条` 布局切换**（复用 `eqLayoutAndroid`）。
6. **PC R1 设置页（顶部横向分类 + 全宽内容）**：去掉左侧 `218px` 分类栏与双列网格；在 `设置` 标题/副标题下方正常文档流放顶部工具行 `.r1-set-topbar`——同一行左侧为横向 7 个分类胶囊（带小图标、`r1-settings-cat` action 与 `.selected` 态不变），右侧为「搜索设置」输入框（与分类胶囊同行靠右，窄宽度自动换行且不挤压文字），下方 `#settings-search-results` 占满 `.r1-page-inner` **全宽**（不再被左侧栏压缩）。设置内搜索仍局部更新结果区与胶囊选中态、打字光标不丢。Android 设置保持已确认的移动端顶部搜索 + 胶囊行不变；设置页右侧上下文停靠栏仍默认收起（顶部按钮可手动展开）。

### 4.5 弹层、对话框与菜单矩阵（还原 Baseline 真相 + R1 规范化）

| 弹层 | Baseline PC | Baseline Android（源码真相） | R1 PC | R1 Android |
| --- | --- | --- | --- | --- |
| 新建/重命名歌单、队列，存为队列 | Modal S（约 420px） | AlertDialog（非 Sheet） | Modal S | AlertDialog（简单文本确认保持 Dialog） |
| **添加到歌单**（`add-to-playlist`） | Modal M（可多选歌单+新建） | **AlertDialog**（源码 `AddToPlaylistSheet` 名不符实，实为 AlertDialog） | Modal M | **真 BottomSheet**（`openModal` 统一重定向到 `s.sheet`） |
| **向歌单添加歌曲**（`add-songs`） | Modal M/L | **AlertDialog** | Modal M | **真 BottomSheet**（带实时搜索列表） |
| **歌词搜索**（`lyrics-search`） | Modal M（上下堆叠候选+预览） | **全屏 Dialog**（`LyricsSearchDialog`，带模拟断网失败切换） | Modal L（760px，≥700px 双栏，窄屏分段） | **真 BottomSheet**（`候选 / 预览` 分段，宽屏双栏；支持模拟断网失败态与本地样例） |
| **队列 Sheet**（`queue`） | 侧栏内队列抽屉（非 Modal） | **唯一原生真 `ModalBottomSheet`** | Listening Room 内 `队列` 页签 / 抽屉 | 真 `ModalBottomSheet`（保留编辑、拖拽柄、底部保存/管理） |
| **工具聚合 Sheet**（`tools`） | 无（功能分散在底栏与菜单） | 无（功能分散在 14 项溢出菜单与底 5 键） | `音效与工具` 非模态弹层 Popover | **真 BottomSheet**（聚合全部播放工具） |
| 速度 / 睡眠定时 / 书签 / 标签编辑 / 删除歌曲 | Modal S–M | Dialog（R1 部分改 Sheet 样式，取消与确认均可用） | Modal S–M | R1 使用圆角 Dialog 或底部 Sheet 样式（均保证 Back/取消一键关闭） |
| 删除歌曲 | 单弹窗勾选「同时删除本地文件」 | 同左（`60/61` 两张参考图） | **两张互斥选项卡**（`保留本地文件` vs `永久删除文件` 红框警示） | 同 PC：两张互斥选项卡 |
| 歌词偏移弹层 / 音量弹层 / 主题下拉 | Popover / ComboBox 菜单 | 底部小弹层/菜单 | 聆听室内嵌 Popover | Popover / 底部菜单（带全屏透明点击捕获层） |

> **菜单锚定几何（Android Baseline 与 R1 统一，贴近原生实抓图非居中锚定）**：所有下拉/上下文菜单（排序 `sort`、歌曲行 `row-menu`、播放器 14 项 `player-overflow`、歌单/队列 `playlist-overflow`/`queue-overflow`/`queue-card` 等）**右缘对齐屏幕右侧内容边距（距屏右 `12px`）**，纵向紧贴触发按钮下方 `bottom + 4px`（下方放不下则向上翻至 `top - mh - 4`，再不行则钳制在屏幕内）；菜单 `max-height = 容器高 - 16px` 且 `overflow-y: auto`，14 项长菜单在 `360×640` 矮屏也不裁切越界，全屏透明捕获层负责点外部关闭。`positionMenus()` 以 `el.offsetParent` 的 `getBoundingClientRect()` 与 `clientWidth/clientHeight` 换算局部坐标（消除顶部 34px 工具条偏移）；`openMenu` 将 `DOMRect` 归一化为纯数值 `{left, top, right, bottom, width, height}` 以便跨 postMessage 桥传递；场景 `applyScene` 与 `LiltFrame.openMenu` 通过 `Store.findMenuAnchorRect(kind, data)` 解析当前屏幕内真实可见触发按钮，不再出现「场景打开菜单落在 `vw/2-110, vh*0.3` 屏幕居中」的原型定位 bug。PC 菜单保留各自原有 `align`/`x`/`y` 参数不变（PC 排序仍左对齐按钮下方），仅修正共用坐标换算与原先漏传 `x/y` 的菜单漂移兜底。



> **状态归一保证**：`Store.openModal` 在 R1 Android 遇到 `lyrics-search` / `add-to-playlist` / `add-songs` 会自动转入 `openSheet`（状态存入 `s.sheet`），且 `close-sheet` 与 `close-modal` 同时清理 `s.modal` 与 `s.sheet`。该设计经过 543 次场景遍历与真实点击测试，不存在「壳在 modal、按钮清 sheet 导致关不掉」的问题。

### 4.6 PC 伴随窗与 Android 外围系统界面（全量复刻）

- **PC 迷你播放器**：Baseline 复刻实测 420×176 卡片 + **Win11 白色系统标题条 `Lilt Mini Player`**（流式置于卡片上方不遮挡内容，`miniNativeCaption` 开关可关）；内部 `LILT` 拖拽柄 + 展开/关闭、62px 封面 + 三行标题/艺术家/专辑、居中 5 键控制、`0:23 ———— 4:12` 进度条。R1 默认无边框纯卡片（可在场景或评审台勾选对比白标题条）。
- **PC 桌面歌词**：900×190 独立窗口；主块（含 `\n` 译文两行）位于 `body.left_top()`，次行块右下对齐（`right - w, bottom - h`）；未锁定态黑胶囊工具条视觉左→右 `心 / 上一首 / 播放暂停 / 下一首 / 展开 / 锁定 / 关闭`；卡拉 OK 进度裁剪渐变填色（默认已唱 `#7CFC00`、未唱 `#87CEEB` 次行 alpha 150/255）；锁定态无底板、用 8 向 `filter: drop-shadow` 黑描边（避免 `text-shadow` 穿透透明填充变黑块），悬停顶部浮出独立 `解锁` 胶囊。R1 桌面歌词改为清晰单行层级 + 译文行样式并保持同一锁定/解锁与工具条语义。
- **PC 托盘与 SMTC**：抽象桌面背景上的托盘弹出菜单与 Windows 媒体控制卡片示意（本地绘制，无用户桌面截图）。
- **Android 权限三态**：音频权限请求说明页（`00`）、系统 `READ_MEDIA_AUDIO` 弹窗模拟（`01`）、权限拒绝页（`02`），以及悬浮窗权限提示与模拟系统应用设置页。
- **Android 锁屏 `LockScreenActivity`**：强制 Classic 暗色 + 当前 accent，封面渐变背景 alpha .42 + 黑色渐变遮罩（不透明底，绝不透出下层 Keyguard），日期在上 + 64sp Light 大时钟 `3:41`、≤200dp 封面圆角 20、居中 5 行歌词窗（当前行 accent 色加粗，越界行留白）、白滑条 + 下方时间、`[左心][中央 prev/play(白色.18圆底)/next][右模式+顺序]`、底部解锁提示（Baseline 为 `∧∧∧ 滑动解锁`；R1 为朝外双向箭头单行布局 `‹‹ 滑动解锁 ››`（左右各两枚箭头指向两侧，外侧亮内侧渐隐，中文可见标签保留「滑动解锁」，英文 `Swipe left or right to unlock`，aria-label 中文为「左右滑动解锁」））。
  - **解锁手势（Baseline 上滑 / R1 左右双向滑）**：Baseline 保留原生上滑（`dy <= -104px` 纵向跟手，提交时 `translateY(-110%)` 滑出）；R1 支持**向左滑或向右滑均可解锁**（锁屏根节点 `data-lock-dir="both"`，`dx` 横向跟手 `translateX`，激活条件 `|dx| > 8` 且 `|dx| >= |dy|` 即横向意图优先，位移双向钳制 `[-170, 170]`，松手 `|dx| >= 104px` 提交并朝所滑方向滑出：左滑 `translateX(-110%)`、右滑 `translateX(110%)`；未达阈值 360ms 弹簧回弹至 `translateX(0)`；`pointercancel` 一律回弹不提交；纯竖直上滑不触发 R1 解锁）。为避免横向手势劫持进度条，R1 锁屏拖拽起点排除 `button`、`input`、`.m3-seek-col`——在进度条上左右拖进度绝不触发解锁。底部「滑动解锁」提示按钮点击仍可触发同一动作（无障碍替代入口）。

  - **安全语义**：无论 Baseline 上滑还是 R1 左右横滑（或点击提示按钮），超过阈值仅触发 Lilt `finish()`（预览中 `lockRevealed = true`）露出底层**模拟系统 Keyguard（PIN 盘 + 通知）**，绝不绕过系统锁屏；只有点击 PIN 数字满 4 位或点「演示」模拟系统 PIN 验证通过后，才显示模拟桌面。提供「返回 Lilt 锁屏预览」按钮便于反复演示。Keyguard 提示文案随模式显示「上滑只关闭了…」（Baseline）或「左右滑动只关闭了…」（R1）。
- **Android 悬浮歌词**：严格对齐真机 `87/88`——**仅单行当前词**（不折行，宽度 `max-content` 自适应歌词长度），从左到右 `#7CFC00`（或自定义已唱色）→ `#87CEEB` 卡拉 OK 进度渐变填充；未锁定态为深色半透圆角胶囊，左 `⋮⋮` 拖拽点阵柄、中间歌词、右锁图标 + `✕` 同一水平行；锁定态无底板无控件、纯文字带细黑描边投影浮于桌面之上。
- **Android 媒体通知与 4×2 小组件**：通知栏快捷设置瓷砖 + 蓝色 MediaStyle 播放卡（封面、标题/歌手、上一首/进度/下一首/红心/`词`、输出设备 chip）与 Silent 系统通知列表；桌面独立槽位的 4×2 播放小部件（封面、曲名歌手、进度与当前时间、prev/play/next），均不遮挡桌面图标。

---

## 5. 动效与反馈分级

| 分级 | 时长 / 曲线 | 适用动作 | 频率闸门 |
| --- | --- | --- | --- |
| **L0 即时** | 0 ms | 键盘快捷键、Esc/Back 逐层关闭的最终状态、复选框切换、文本输入过滤、搜索结果更新 | 每日上百次，绝不做整行动画 |
| **L1 微反馈** | 90–160 ms，`cubic-bezier(0.23, 1, 0.32, 1)` | 按钮按压 `scale(0.92~0.95)`、心形点亮、图标切换、胶囊选中底 | 高频触摸即时感知，幅度 ≤ 8% |
| **L2 空间过渡** | 220–360 ms，弹性曲线 `cubic-bezier(0.22, 0.9, 0.3, 1.12)` 或 ease-out | 迷你播放器切歌回弹、底 Tab 切换、BottomSheet 上滑（240ms）、弹窗淡入缩放、R1 行左滑吸附（240ms） | 可打断、手势优先跟手，松手再过渡 |
| **L3 体验氛围（仅播放态）** | 连续慢相位（光丝频谱）、卡拉 OK 逐字/逐行进度填充、封面柔和光晕 | Listening Room 光丝、播放页光晕、桌面/悬浮歌词卡拉 OK | **仅 `playing && visualizer && !reduceMotion`** 运行；暂停/关闭即定格最后一帧，不跳变归零 |

---

<!-- SETTINGS-MAP:BEGIN -->
## 6. 逐项设置映射表（全量保留核对清单）

> 依据原生 `model.rs::Settings`（PC Rust 持久化字段）、Android `data/SettingsStore.kt`（SharedPreferences 键名）与原型两端实际渲染代码逐项核对。
> R1 的 7 个统一分类为：`appearance`（外观）、`playback-audio`（播放与音频）、`library-scan`（曲库与扫描）、`lyrics`（歌词）、`system`（系统与集成）、`data`（数据与备份）、`about`（关于）。
> **分类合并/迁移原则**：原先分散在不同分类的同类项合并（如手机「锁屏显示播放界面」从 `播放` 移入 `system`；悬浮歌词整组从 `歌词` 移入 `system`；手机「关于」独立路由并入 `about`）。不重复搬运本来就属于「就地操作」的项（倍速、睡眠定时、排序、播放模式、听歌单位）。

### 6.1 设置分类总览对照

| R1 分类 ID | 中文名 | 收纳的原 PC 设置标签页 | 收纳的原 Android 设置分类 |
| --- | --- | --- | --- |
| `appearance` | 外观 | 通用（外观组：皮肤、明暗、强调色、壁纸、语言） | 通用 General（外观与语言） |
| `playback-audio` | 播放与音频 | 通用（播放/声音/音频组）+ 曲库均衡器关联入口 | 播放 Playback（音频与队列卡，锁屏卡移出到 system） |
| `library-scan` | 曲库与扫描 | 曲库 Library（全部） | 曲库 Library（全部：规则、失效、重复、设备扫描） |
| `lyrics` | 歌词 | 歌词 Lyrics（全部） | 歌词 Lyrics 中的歌词卡与在线歌词卡（悬浮歌词卡移出到 system） |
| `system` | 系统与集成 | 桌面 Desktop（托盘、全局热键、桌面歌词、迷你播放器） | 播放 Playback 的锁屏卡 + 歌词 Lyrics 的悬浮歌词卡 + 通知权限 + 小部件入口 |
| `data` | 数据与备份 | 数据 Data（已移除恢复、备份恢复、开发者模式） | 数据 Data（已移除恢复、备份恢复） |
| `about` | 关于 | 关于 About + 快捷键弹窗入口 | 原独立「关于」路由 AboutScreen 全部内容 |

### 6.2 PC（Rust 桌面端）逐项设置映射

| 设置项 | 原生字段（`model.rs::Settings`） | Baseline 现状位置 | Baseline 控件 | R1 分类与分组 | R1 控件与说明 |
| --- | --- | --- | --- | --- | --- |
| 外观：主题皮肤 | theme_pack / ThemePack | 设置 → 通用 → 外观 | 6 皮肤卡片 | appearance → 外观 | 皮肤预览卡（6 套，带色板缩略与勾选框） |
| 外观：明暗模式 | theme / ThemeMode | 设置 → 通用 → 外观（Classic 皮肤时显示） | 浅色/深色/纯黑/昼夜/跟随系统 分段 | appearance → 外观 | 分段控件；R1 浅色自动压暗强调色保 ≥4.5 对比 |
| 外观：强调色 | accent / Accent | 设置 → 通用 → 外观（Classic） | 5 色圆点（ember/sage/rose/cobalt/gold） | appearance → 外观 | 统一 6 色圆点（ember/sage/cobalt/rose/gold/violet） |
| 外观：自定义壁纸与取色 | custom_theme_image | 设置 → 通用 → 外观（My Wallpaper 皮肤时） | 选择壁纸文件 / 清除 | appearance → 外观 | 文件选择 + 清除按钮（R1 原型支持本地 FileReader 即时预览） |
| 外观：语言 | language / Language | 设置 → 通用 → 外观 | English / 中文 | appearance → 外观 | English / 中文 分段 |
| 外观：歌词界面字号/透明度预览 | lyrics_font_size / lyrics_opacity | 设置 → 歌词（独立分类） | 字号/透明度滑条与预览 | lyrics → 歌词显示 | 归入「歌词」分类统一管理（分类聚合改动，见映射说明） |
| 声音输出：输出设备与试听 | output_device | 设置 → 通用 → 声音输出 | 设备下拉（系统默认/扬声器/USB DAC）+ 试听 | playback-audio → 播放与音频 →「声音输出」行 | 下拉选择（复用 `select-change`/`output-device` 处理器）+ 试听按钮，完整保留 |
| 播放：无缝播放 | gapless | 设置 → 通用 → 播放 | 开关 | playback-audio → 播放与音频 | 开关（PC 保留） |
| 播放：上一首按钮行为 | previous_always | 设置 → 通用 → 播放 | 10 秒后重播 / 总是上一首 | playback-audio → 播放与音频 | 分段选择 |
| 播放：播放时淡入 | fade_in_ms | 设置 → 通用 → 播放 | 0–4000 ms 滑条（步进 250） | playback-audio → 播放与音频 | 滑条（原生保留真实 FADE_MAX_MS=4000 / FADE_STEP_MS=250 持久化范围） |
| 播放：暂停时淡出 | fade_out_ms | 设置 → 通用 → 播放 | 0–4000 ms 滑条（步进 250） | playback-audio → 播放与音频 | 滑条（原生保留 0–4000 ms 范围） |
| 播放：计入播放的阈值 | min_play_percent | 设置 → 通用 → 播放 | 10% / 30% / 50% / 90% | playback-audio → 播放与音频 | 胶囊选择 |
| 播放：队列同名时 | queue_conflict | 设置 → 通用 → 播放 | 替换 / 合并 | playback-audio → 队列 | 分段选择 |
| 播放：记住队列位置 | resume_other_queues（PC 原生字段！UI 文案 Remember queue positions，与手机 remember_queue_positions 对应） | 设置 → 通用 → 播放 | 开关 | playback-audio → 队列 | 开关（原型内部统一 flag 名 rememberQueuePositions；迁移到 PC Rust 绑回 resume_other_queues） |
| 播放：跳转到下一个队列 | jump_queues（及 resume_other_queues） | 设置 → 通用 → 播放 | 开关 | playback-audio → 队列 | 开关（PC 保留） |
| 音频：ReplayGain 音量 | normalize | 设置 → 通用 → 音频 | 开关 | playback-audio → 播放与音频 | 开关（PC 保留） |
| 音频：按设备保存均衡器 | eq_per_device | 设置 → 通用 → 音频（另 EQ 页设备胶囊） | 开关 + EQ 页设备选择 | playback-audio → 播放与音频（开关）+ 均衡器页（按设备胶囊/PC 设备行） | 设置开关保留；EQ 页本机设备选择一并归入「播放与音频」上下文 |
| 音频：均衡器全部参数 | eq_enabled / eq_device / eq gains / preamp / bass / virtualizer / balance | 侧栏「均衡器」独立页 | 10 段推子、22 预设、前级/低音/环绕/平衡 | playback-audio → 播放与音频首行「均衡器」入口 + 独立 EQ 页 | R1 EQ 页有响应曲线（两端都有）、手机补「推子/滑条」切换；未开启时滑条仍可调，曲线实时联动 |
| 音频：音频可视化 | audio_visualizer | 设置 → 通用 → 音频 | 开关 | playback-audio → 播放与音频 | 开关（文案明确「暂停时静止」） |
| 曲库：曲库根目录 / 添加文件夹 / 立即重扫 | library roots / scan action | 设置 → 曲库 → 文件夹列表 + 添加文件夹 + 立即重扫 | 根目录列表 + 按钮 | library-scan → 扫描与文件夹 | 设备扫描行（路径数/可见曲数副标）+ 添加文件夹/重新扫描按钮 + 根目录清单 |
| 曲库：文件夹结构（层级/平铺） | folder_hierarchical | 设置 → 曲库 | 层级 / 平铺 分段 | library-scan → 扫描与文件夹 | 分段选择（平铺/层级，PC 保留） |
| 曲库：扫描隐藏文件夹 | scan_hidden | 设置 → 曲库 | 开关 | library-scan → 扫描与文件夹 | 开关（PC 保留） |
| 曲库：启动时扫描 | scan_on_start | 设置 → 曲库 | 开关 | library-scan → 扫描与文件夹 | 开关（PC 保留） |
| 曲库：仅扫描指定文件夹 | only_included | 设置 → 曲库 | 开关 | library-scan → 扫描与文件夹 | 开关（对应手机「仅包含指定文件夹」） |
| 曲库：排除 / 包含文件夹规则 | excluded / included 规则列表 | 设置 → 曲库 → 排除文件夹 / 包含文件夹 | 路径列表 + 添加/移除 | library-scan → 扫描与文件夹规则块（PC）/ library-scan →「文件夹规则」页入口（手机） | PC 内联列表与增删按钮；手机保留独立 RulesScreen 入口并显示规则计数 |
| 曲库：忽略短于 | min_duration_seconds / scan_small_files | 设置 → 曲库 | 秒数数字输入 | library-scan → 扫描与文件夹（PC） | 数字输入（秒） |
| 曲库：失效文件 | missing files 状态 | 设置 → 曲库 → 查看失效文件 / 底条提示 | Modal / 列表 | library-scan → 曲库维护 →「失效文件」 | 带计数徽章的入口；PC 打开弹窗（可重关联），手机进 MissingScreen |
| 曲库：重复歌曲 | duplicates 扫描结果 | 设置 → 曲库 → 查找重复歌曲 | Modal / 页面 | library-scan → 曲库维护 →「重复歌曲」 | 入口（副标注明「仅报告，绝不删除音频文件」） |
| 歌词：字号 / 透明度 / 恢复默认 | lyrics_font_size / lyrics_opacity | 设置 → 歌词 | 滑条 + 双语实时预览 + 恢复默认 | lyrics → 歌词显示 | 滑条 + 实时预览 + 恢复默认（PC px / 手机 sp 各自单位不变） |
| 歌词：播放时获取歌词（在线歌词） | online_lyrics | 设置 → 歌词 → 在线歌词 | 开关（乱码原文在 rawBugs 模式复现） | lyrics → 在线歌词 | 开关（R1 默认正确中文文案 + 隐私副标「仅发送歌名/歌手/专辑/时长」） |
| 歌词：首选歌词源 | lyrics_provider | 设置 → 歌词 | 下拉选择 自动/网易云/QQ/LRCLIB | lyrics → 在线歌词 | 胶囊选择（自动/网易云/QQ音乐/LRCLIB） |
| 歌词：转换为简体中文 | lyrics_simplified | 设置 → 歌词 | 开关 | lyrics → 在线歌词 | 开关 |
| 歌词：显示翻译 | lyrics_translation | 设置 → 歌词 | 开关 | lyrics → 在线歌词 | 开关（副标说明 // 译文行规则） |
| 歌词：歌词缓存清理 | lyrics cache 计数 | 设置 → 歌词 | 计数文本 + 清理缓存按钮 | lyrics → 在线歌词 →「歌词缓存」行 | 计数副标 + 清理按钮 |
| 桌面集成：关闭到托盘 | close_to_tray | 设置 → 桌面 | 开关 | system → 桌面集成 | 开关 |
| 桌面集成：最小化到托盘 | minimize_to_tray | 设置 → 桌面 | 开关 | system → 桌面集成 | 开关 |
| 桌面集成：全局热键与热键表 | global_hotkeys | 设置 → 桌面（另快捷键弹窗） | 开关 + 只读热键列表 | system → 桌面集成 | 开关 + 热键说明表 +「键盘快捷键」弹窗按钮 |
| 桌面歌词：开关 / 锁定 | desktop_lyrics / desktop_lyrics_locked | 设置 → 桌面 | 两个开关 | system → 桌面歌词与迷你播放器 | 两个开关 |
| 桌面歌词：字号 | desktop_lyrics_font_size | 设置 → 桌面 | A− / A+ 步进 + 滑条 | system → 桌面歌词与迷你播放器 | A−/A+ 步进按钮 + 滑条（18–56px） |
| 桌面歌词：已播放/未播放颜色 | desktop_lyrics_played_color / desktop_lyrics_unplayed_color | 设置 → 桌面 | 色板取色 + 重置 | system → 桌面歌词与迷你播放器 | 原生取色器 + 重置按钮 + 双色文字预览 |
| 迷你播放器：开关与预览 | mini_player | 设置 → 桌面 → 迷你播放器 | 开关 + 预览按钮 | system → 桌面歌词与迷你播放器 | 开关 + 伴随窗预览按钮（桌面歌词/迷你播放器独立预览） |
| 伴随窗几何与位置 | main_window_* / desktop_lyrics_* / mini_player_* (position/size/maximized) | 窗口拖拽/缩放自动持久化（非设置项） | 自动记忆 | 不变（不进设置分类） | 原生持久化字段保持不变 |
| 数据：已移除的歌曲恢复 | removed songs 列表 | 设置 → 数据 → 已移除的歌曲 | 计数 + 恢复按钮 | data → 已移除的歌曲（有数据时显示） | 计数 + 恢复按钮（空列表时自动隐藏整组，与现状一致） |
| 数据：导出 / 恢复备份 | backup JSON 导入导出 | 设置 → 数据 → 备份与恢复 | 两个主/次按钮（恢复需确认） | data → 备份与恢复 | 两个入口行（导出 JSON / 恢复前确认弹窗） |
| 数据：开发者模式 | developer_mode | 设置 → 数据 → 开发者 | 开关 | data → 开发者 | 开关（副标说明本地诊断用途） |
| 关于：版本号 / 检查更新 / 关于此版本 | updateState / app version | 设置 → 关于 / 关于弹窗 | 版本信息 + 检查更新 + 关于此版本 | about → 关于 | 版本头部 + 内联更新状态机（idle/checking/latest/error）+ 检查更新按钮 |
| 关于：键盘快捷键弹窗 | — | 设置 → 关于 → 键盘快捷键 | 弹窗 Modal | about → 关于 →「键盘快捷键」入口（同时保留 system → 桌面集成入口） | 双入口可达同一快捷键弹窗 |
| 关于/授权：联网与隐私说明 | 隐私行为（非持久化设置项） | 权限页说明 / 在线歌词设置文案 | 段落文案 | about → 隐私与联网说明 | 明确列出三个联网边界（在线歌词、夸克 WebView、手动检查更新），修正误导文案且不复活 AI 歌词 |
| 非设置页内联：听歌统计时长单位 | stats_unit（Rust）/ stats_unit（Android stats_unit） | 排行榜/首页听歌统计卡直接点击单位切换 | auto/minutes/hours 切换 | 保留在原听歌统计卡内联切换（首页今日听歌卡 / 排行榜页） | 不搬进设置页，保持现状原地快捷切换 |
| 非设置页内联：倍速 / 睡眠定时 / 播放模式 / 随机范围 | speed / sleep_* / shuffle / repeat / shuffle_scope_all | 播放条/播放页速度弹窗、定时弹窗、模式按钮；随机范围在菜单 | 弹窗/按钮 | 不变（归入播放控制层与 R1 工具聚合层） | 不重复堆进设置页，保持就地操作 |

### 6.3 Android（Kotlin `SettingsStore`）逐项设置映射

| 设置项 | 原生 SharedPreferences 键 / 状态流 | Baseline 现状位置 | Baseline 控件 | R1 分类与分组 | R1 控件与说明 |
| --- | --- | --- | --- | --- | --- |
| 外观：主题皮肤 | theme_pack / themePack | 设置 → 通用 → 外观 | 6 皮肤胶囊 | appearance → 外观 | 2 列皮肤预览卡（视觉缩略 + 选中描边与勾） |
| 外观：主题明暗 | theme | 设置 → 通用 → 外观（Classic） | 纯黑/深色/浅色/跟随系统 胶囊（设置页显示 4 项） | appearance → 外观 | 5 项分段（补全昼夜 day_night 与 Classic 对齐） |
| 外观：强调色 | accent | 设置 → 通用 → 外观（Classic） | 5 色圆点（含 sky） | appearance → 外观 | 统一 6 色圆点（cobalt 替代 sky 名，旧值自动映射 sky→cobalt） |
| 外观：自定义壁纸 | custom_theme_image / customThemeImage | 设置 → 通用 → 外观（Custom 皮肤） | 选择壁纸 / 清除 | appearance → 外观 | 选择壁纸 + 清除按钮 |
| 外观：语言 | language / language | 设置 → 通用 → 语言卡 | English / 中文 胶囊 | appearance → 外观 →「语言」行 | 分段选择 |
| 曲库：仅包含指定文件夹 | include_only / includeOnly | 设置 → 曲库 | 开关 | library-scan → 扫描与文件夹 | 开关 |
| 曲库：文件夹规则（排除/包含） | Folder rules 列表（独立规则存储） | 设置 → 曲库 → 文件夹规则 | 跳转 RulesScreen | library-scan → 扫描与文件夹 →「文件夹规则」入口行 | 入口行显示「N 条排除 · M 条包含」副标，点击进入规则页 |
| 曲库：失效文件 | missing entries | 设置 → 曲库 → 失效文件 | 跳转 MissingScreen | library-scan → 曲库维护 →「失效文件」入口行 | 带失效数量徽章的入口行 |
| 曲库：重复歌曲 | duplicates | 设置 → 曲库 → 重复歌曲 | 跳转 DuplicatesScreen | library-scan → 曲库维护 →「重复歌曲」入口行 | 入口行（副标承诺不删音频文件） |
| 曲库：设备扫描 / 重新扫描 | MediaStore rescan action | 设置 → 曲库 → 设备扫描行 | 扫描计数副标 + 重新扫描按钮 | library-scan → 扫描与文件夹 →「设备扫描」行 | 状态副标 + 重新扫描按钮 |
| 音频：均衡器 | EQ profile（Room/独立存储） | 设置 → 播放 → 音频 → 均衡器 | 跳转 EqualizerScreen | playback-audio → 播放与音频 → 首行「均衡器」入口 | 显示开启状态/预设副标，点击进入 R1 EQ 页（含响应曲线 + 推子/滑条切换） |
| EQ 布局切换（新增可选键） | eq_layout（新增可选键，默认 faders，旧配置无此键自动用默认值） | 无（Baseline EQ 仅一种布局） | 无 | EQ 页顶部「推子 / 滑条」胶囊（不进设置页） | R1 新增可选键，仅追加不改动既有键名；推子/滑条两种布局均可实时拖动且暂停可编辑 |
| 播放：上一首按钮 | previous_always / previousAlways | 设置 → 播放 → 音频 | 10 秒后重播 / 总是上一首 | playback-audio → 播放与音频 | 分段选择 |
| 播放：计入播放的阈值 | min_play_percent / minPlayPercent | 设置 → 播放 → 音频 | 10/30/50/90% 胶囊 | playback-audio → 播放与音频 | 胶囊选择 |
| 播放：播放淡入 / 暂停淡出 | fade_in_ms, fade_out_ms | 设置 → 播放 → 音频 | 0–4000 ms 滑条 | playback-audio → 播放与音频 | 滑条（步进 250 ms，与现状一致） |
| 音频：音频可视化 | audio_visualizer / visualizer | 设置 → 播放 → 音频 | 开关 | playback-audio → 播放与音频 | 开关（副标「光丝频谱在暂停时静止」） |
| 播放：播放速度（持久化上次速度） | speed / playbackSpeed | 播放器「速度」按钮/速度弹窗（不在设置页） | SpeedDialog 0.5–3.0× | 保持就地：播放页「工具」BottomSheet / 底 5 键快捷项与速度弹窗 | 不进设置页；R1 工具 Sheet 提供 1.00× 状态与精细调节入口 |
| 睡眠定时参数与预设历史 | sleep_hours/minutes/tracks/wait_end/fade | 播放器「定时」按钮 / SleepDialog（不在设置页） | 按时长/按曲目、步进器、等本曲结束、淡出 | 保持就地：播放器「工具」Sheet 睡眠定时组 + 快捷 chips + 自定义弹窗 | 不搬进设置页，保持播放场景就地可达 |
| 锁屏：锁屏显示播放界面 | lock_screen_player / lockScreenPlayer | 设置 → 播放 → 锁屏 | 开关（原位于「播放」分类下） | system → 锁屏与通知 →「锁屏显示播放界面」 | 开关移到「系统与集成」分类，与悬浮窗/锁屏预览聚合 |
| 锁屏：悬浮窗权限提示与去开启 | SYSTEM_ALERT_WINDOW 运行时授权状态 | 设置 → 播放 → 锁屏卡内（未授权时显示） | 权限提示文案 + 去开启按钮 | system → 锁屏与通知（未授权时条件显示）+ 悬浮歌词组同样提示 | 条件提示行 + 去授权按钮（原型可模拟权限开关与系统设置页） |
| 锁屏：预览锁屏界面 | preview action | 设置 → 播放 → 锁屏 | 文字按钮 | system → 锁屏与通知 →「预览锁屏界面」入口行 | 进入 LockScreenActivity 预览，明确「R1 左右横滑均可露出系统锁屏，不绕过（Baseline 对照保留上滑）」 |
| 队列：记住队列位置 | remember_queue_positions | 设置 → 播放 → 队列 | 开关 | playback-audio → 队列 | 开关（从「播放-队列」子卡独立为「队列」组） |
| 队列：同名队列策略 | queue_conflict / queueConflict | 设置 → 播放 → 队列 | 替换 / 合并 | playback-audio → 队列 | 分段选择 |
| 歌词：字号 / 透明度 / 恢复默认 | lyrics_font_size / lyrics_opacity | 设置 → 歌词 → 歌词卡 | 滑条 + 预览 + 恢复默认 | lyrics → 歌词显示 | 滑条 + 预览 + 恢复默认 |
| 歌词：播放时获取歌词 | online_lyrics | 设置 → 歌词 → 在线歌词 | 开关 | lyrics → 在线歌词 | 开关（副标明确发送范围） |
| 歌词：首选歌词源 | lyrics_provider | 设置 → 歌词 → 在线歌词 | 自动/网易云/QQ音乐/LRCLIB chips | lyrics → 在线歌词 | 胶囊选择 |
| 歌词：转换为简体中文 / 显示翻译 | lyrics_simplified / lyrics_translation | 设置 → 歌词 → 在线歌词 | 两个开关 | lyrics → 在线歌词 | 两个开关 |
| 歌词：清理缓存 | 歌词缓存查询计数 | 设置 → 歌词 → 在线歌词 | 清理按钮 + Cleared 反馈 | lyrics → 在线歌词 →「歌词缓存」行 | 缓存计数 + 清理按钮 + Toast |
| 悬浮歌词：在其他应用上层显示 | floating_lyrics + 悬浮窗权限 | 设置 → 歌词 → 悬浮歌词卡（原位于「歌词」分类） | 开关 + 权限提示 | system → 悬浮歌词组 | 开关移到「系统与集成」（与锁屏/通知聚合），权限提示保留 |
| 悬浮歌词：锁定位置与控件 | floating_lyrics_locked | 设置 → 歌词 → 悬浮歌词卡 | 开关 | system → 悬浮歌词组 | 开关 |
| 悬浮歌词：字号 / 宽度 | floating_font_size / floating_width_dp | 设置 → 歌词 → 悬浮歌词卡 | sp 滑条 / dp 滑条 | system → 悬浮歌词组 | 滑条（sp 18–44，dp 原生真实范围 200–560 保留；原写 200–360 为文档笔误，已修正） |
| 悬浮歌词：已播放/未播放颜色 | floating_played_color / floating_unplayed_color | 设置 → 歌词 → 悬浮歌词卡 | 颜色圆钮 + 默认重置 + 颜色对话框 | system → 悬浮歌词组 | 颜色圆钮 + 默认重置 + ColorPicker 弹窗 + 实时预览条 |
| 小部件：添加主屏小部件 | AppWidget pin request | 设置 → 歌词 → 悬浮歌词卡底部 | 入口行 | system → 悬浮歌词组 →「添加主屏小部件」入口 | 跳转小组件场景展示（Android 原生走 pinAppWidget 系统确认框） |
| 排序持久化（非设置页项） | library_sort(_desc) / favorite_sort(_desc) | 歌曲/我喜欢页顶部排序下拉（不在设置页） | 9 种排序 + 升降序 | 保留在列表页排序下拉与 R1 排序胶囊/菜单 | 不进设置页 |
| 数据：已移除的歌曲恢复 | removed songs 记录 | 设置 → 数据 → 已移除的歌曲（有数据时） | 计数 + 恢复 | data → 已移除的歌曲（条件显示） | 条件显示组，恢复按钮 |
| 数据：导出 / 恢复备份 | backup JSON | 设置 → 数据 → 备份与恢复 | 导出/恢复文字行 + 恢复确认弹窗 | data → 备份与恢复 | 入口行 + 恢复确认弹窗（原型支持恢复确认流程演示） |
| 通知权限 | POST_NOTIFICATIONS / NotificationManager.areNotificationsEnabled()（系统真实状态） | 系统通知授权/播放服务申请（现状无独立设置开关） | 系统权限弹窗 | system → 锁屏与通知 →「通知权限」行（原生真实状态 + 跳转系统设置） | 原生落地为真实系统通知开关状态（Enabled/Enable）+ 点击跳 `ACTION_APP_NOTIFICATION_SETTINGS`，不伪造本地偏好键 |
| 关于：版本与软件更新 | versionName / updateState | 设置 → 底部「关于」独立路由 → AboutScreen | Lilt 0.2.6 大字 + 检查更新按钮与状态 | about → 关于 | 内联在 7 分类的「关于」页（不再需要跳出独立 About 路由，Back 直接返回上一层） |
| 关于：隐私与本地数据说明 | 隐私说明文案 | AboutScreen → 隐私与本地数据卡 | 段落说明 | about → 隐私与联网说明 | 升级为「联网边界」三清单（修正夸克联网范围说明） |

> **原生落地实现注记（已完成原生迁移）**：
> 1. 两端原生已直接落地 R1 界面（不加半成品双 IA 开关；HTML 原型里的 Baseline 与 `iaMode='legacy'` 仅作原型内对照保留）。所有原生设置控件均接真实 `Settings`（PC `model.rs`）与 `SettingsStore` StateFlow/setter（Android），持久化字段与既有键名 100% 向后兼容（Android 仅新增带默认值的 `eq_layout`）。
> 2. 原生设置覆盖已核验：PC `r1_settings.rs` 覆盖全部 63 个 `Settings` 字段（含 `output_device` 下拉 + 「试听」、`resume_other_queues`、`min_duration_seconds`），Android `SettingsScreen.kt` 覆盖全部 `SettingsStore` 流与 setter（`output_device` 为 PC 独有不在手机显示）。设置内搜索跨分类匹配并直接渲染同一 render 函数，输入框光标/焦点稳定。
> 3. 原生差异诚实保留：Android 原生队列中枢保存按钮写「存为命名队列 / 保存当前队列」（原生 `vm.saveCurrentQueue(name)` 保存当前播放队列快照，无「创建空命名队列」接口，不虚构图空队列）；Android 原生通知权限行读真实系统状态并跳系统通知设置；Android 锁屏原生保留原布局与 `LockScreenTransport`（左心/中央白.18 圆钮三键/右模式带字），仅改底部朝外双箭头提示与左右双向横滑解锁手势；原生版本副标写真实版本 + `Lilt 声场`（不写 `UI-only`）；悬浮歌词宽度滑条用原生真实范围 200–560dp。
<!-- SETTINGS-MAP:END -->

---

## 7. 旧 IA → 新 IA 入口与动作映射表

### 7.1 PC 侧栏与页面入口

| 原 Baseline PC 入口（13 项侧栏） | R1 新 IA 去向（默认） | 说明 / 动作保持 |
| --- | --- | --- |
| 文件夹 `folders` | 首页 → 快捷宫格「文件夹」、曲库/搜索分组「文件夹」、侧栏「曲库」内文件夹胶囊 | 保留树形/平铺浏览、面包屑与子目录歌曲表（`folders-sub` 场景） |
| 歌单 `playlists` | 侧栏独立「歌单」（6 项主导航之一） | 新建、重命名、删除确认、详情多选移除撤销、M3U 导出全部保留 |
| 歌曲 `songs` | 侧栏「曲库」→ 胶囊「歌曲」（首屏第 1 胶囊） | 9 排序、A–Z 索引轨、全选/多选、排序菜单 |
| 专辑 `albums` | 侧栏「曲库」→ 胶囊「专辑」 | 网格浏览 → 封面渐变 Hero 详情页 |
| 艺术家 `artists` | 侧栏「曲库」→ 胶囊「艺术家」 | 头像列表 → 详情页（专辑网格 + 曲目表） |
| 我喜欢 `favorites` | 侧栏「曲库」→ 胶囊「我喜欢」（首屏第 4 胶囊） | 独立排序、空态「去曲库看看」直达按钮保留 |
| 排行榜 `leaderboard` | 首页 → 8 宫格「排行榜」（或曲库次级胶囊） | 听歌统计卡（今日/本周/全部与单位切换）+ 播放次数排行 |
| 最近添加 `recent` | 首页 → 8 宫格「最近添加」 | 按入库时间排序的歌曲表 |
| 播放历史 `history` | 首页 → 8 宫格「历史」 | 保留清空历史确认弹窗 |
| 书签 `bookmarks` | 首页 → 8 宫格「书签」 | 笔记列表 + 点击跳转时间点播放 |
| 队列 `queues` | 侧栏「队列」/ 上下文停靠栏 `队列` 页签 / 聆听室 `队列` 页签 | 当前播放队列 + 命名队列（上限 20）统一管理 |
| 均衡器 `equalizer` | 侧栏底部「均衡器」（保留一级快捷直达）+ 设置「播放与音频」首行入口 | 双入口同一 EQ 页 |
| 设置 `settings` | 侧栏底部「设置」 | 7 分类 + 设置内全文搜索 |
| 顶栏搜索框 | 顶部命令栏中央宽搜索框（`Ctrl K` / `Ctrl F` 聚焦） | 搜索分组胶囊 `全部/歌曲/专辑/艺术家/文件夹/歌单` 保留 |
| 顶栏夸克链接图标 | 顶栏链接按钮 / 首页「夸克链接解码」入口卡 | 打开 `quark-link` 本地解码弹窗（三种结果分支：识别成功 / 仅详情页提示 / 未识别） |

### 7.2 Android 底部入口与分区

| 原 Baseline Android 入口 | R1 新 IA 去向（`iaMode = 'new'`） |
| --- | --- |
| Home 仪表盘（今日听歌、4 快捷入口、最近播放、前三排行、最近添加） | 底 Tab「首页」重构为本地数据首页（统计卡 + 8 宫格 + 快速播放 + 最近播放横架 + 你的队列 + 常听排行 + 夸克链接卡） |
| Home 内跳转的歌曲/专辑/艺术家/最近/排行/历史/书签（`Library` 分区 + 顶部分段） | 底 Tab「曲库」首屏前 4 胶囊 `歌曲 / 专辑 / 艺术家 / 我喜欢`；其余 5 项由首页 8 宫格与曲库横滑胶囊直达 |
| 独立的「我喜欢」顶级分区（`Favorites`） | 曲库第 4 胶囊「我喜欢」（或首页 8 宫格「我喜欢」），不再单独占一个主导航分区 |
| 「歌单」顶级分区（`Playlists`）与「文件夹」顶级分区（`Folders`） | 曲库胶囊（横滑第 5、6 个）+ 首页 8 宫格「歌单」「文件夹」一键直达 |
| 迷你条上方常驻的 `QueueButton` 横条 | **取消常驻横条**；改为悬浮迷你播放器（上滑/点击进播放页）+ 底 Tab「队列」（队列中枢，含 `当前队列` 与 `命名队列` 双分段）+ 播放页底 5 键「队列」与 `当前播放队列` Sheet |
| 底部搜索入口 | 底 Tab「搜索」 |
| 设置齿轮 | 首页右上设置齿轮 + 曲库右上设置 + 底 Tab 体系外的 `settings` 路由（Back 返回上一层） |
| 播放器右上 14 项溢出菜单 + 底 5 键（`定时/速度/添加到/队列/词`） | 底 5 键升级为 **`工具 / 歌词 / 队列 / 添加到 / 词`**，其中 `工具` BottomSheet 聚合原 14 项菜单全部能力；右上 `⋮` 保留完整菜单习惯入口 |

### 7.3 共享动作与持久化保持不变（原生迁移零逻辑重写）

以下核心逻辑在原型中直接复用同一状态机实现，迁移到原生时**沿用现有 ViewModel / `LiltApp` 方法签名，只替换调用它的 UI 位置**：

| 能力 | 原型动作标识（`data-act`） | 原生对应方法 / 文件锚点（迁移时不改逻辑只改调用点） |
| --- | --- | --- |
| 播放/暂停/上一首/下一首 | `toggle-play` / `prev-track` / `next-track` | PC `app.rs` 播放控制与 `audio.rs`；Android `LiltViewModel.kt` + `playback/PlaybackService.kt` |
| 四态模式循环 | `cycle-mode` | PC `PlaybackMode`（Sequential / RepeatAll / RepeatOne / Shuffle，`shuffle`+`repeat` 存储）；Android `normalizeRepeatMode` + `shuffle` |
| 加入队列 / 下一首播放 | `add-to-queue` / `play-next-key` | PC `app.rs` 队列插入；Android `LiltViewModel` 队列接口 |
| 收藏（单首/批量） | `toggle-favorite` / `toggle-favorite-current` / `sel-favorite` | 固定 `#E8323C` 红心，沿用现有 favorites 存储 |
| 排序与升降序 | `set-sort` / `sort-direction` / 排序菜单动作 | 9 种排序与拼音索引（原型 `data.js` 移植自 `common.rs`/排序模型）；Android `library_sort` / `favorite_sort` |
| 歌单 CRUD / 同名队列上限 20 / 撤销 | `submit-name-prompt` / `atp-confirm` / `addsongs-confirm` / `undo-last` | `namedQueues.length >= 20` 拒绝并提示（`queuesMax`）；移除歌单记录 `{key, pos}` 快照按原位置插回（`undoLast`） |
| 歌词导入/保存/偏移 | `file-import-lrc` / `save-lyrics-route-android` / `save-lyrics-modal` / `lrc-offset-slider` | LRC `//` 译文合并解析对齐原生 LRC 模型；偏移 `lyricsOffsetMs` |
| 夸克链接本地解码 | `quark-input-live` / `quark-run-local-decode` | `data.js::parseQuarkInput` 逐行移植 `base/app/src/quark_link.rs`（`/dp/` Base64 标准与 URL-safe、可选填充、`pan.quark.cn/s/` 提取、`提取码`/`pwd=` 提取、`/music/{数字}` 详情页引导分支）——已与 Rust 单测向量逐一比对一致 |

---

## 8. 原生文件级迁移实施记录（已落地）

> **落地状态**：下表各层已全部在原生代码中落地（R1 直接作为原生界面，不加 `r1_ia` 双 IA 开关）。PC 新增模块集中在 `base/app/src/ui/r1_home.rs`、`r1_library.rs`、`r1_dock.rs`、`r1_popovers.rs`、`r1_room.rs`、`r1_settings.rs`（旧 `now_playing.rs` 仅作转发入口）；Android 新增/升级模块集中在 `ui/R1Shell.kt`、`ui/R1Components.kt`、`ui/ToolsSheet.kt`、`library/R1Logic.kt`、`library/R1ThemeSpec.kt` 及各 Stage-2 页面/弹窗文件，外层路由与底部壳统一由 `MainActivity.kt` + `R1AppShell` 托管（各屏幕自身不再挂 `PlayerQueueBar`）。

### 8.1 PC（Rust · egui 0.37）

| 迁移层 | 目标文件（只读锚点 → 待改位置） | 具体迁移任务 | 复用 / 禁止事项 |
| --- | --- | --- | --- |
| Token 与主题 | `base/app/src/model.rs`（`Accent` 枚举与 `Settings`）、`base/app/src/theme.rs`（`Palette`、`Density`、`Palette::for_pack`） | 扩展统一 6 强调色（`Accent::Cobalt` 别名兼容 `sky`、补 `Violet` 到 PC 可选列表；`sky` 持久化值反序列化映射为 `Cobalt`）；在 `Palette` 上增 `surface_low` / `surface_highest` / `accent` 对比度兜底（复用浅色压暗映射表）；R1 `Density` 采用本规范 3.1 的圆角与 padding | 保留 `ThemeMode` 全部 5 模式与 `ThemePack` 全部 6 包持久化字段不变，旧配置 JSON 反序列化不得失败（`#[serde(default)]`） |
| 新 IA 开关 | `base/app/src/app.rs`（`LiltApp` 增加 `r1_ia` 或功能阶段开关；评审后决定默认新 IA 或设置项） | 增加页面枚举映射：`Page::Library` 下分 `songs/albums/artists/favorites` 子胶囊，首页独立 `Page::Home` 本地仪表盘 | 本地仪表盘数据源只用现有 `listenDays` / 播放历史 / 队列，**严禁**新增任何联网推荐接口 |
| 壳与导航 | `base/app/src/ui/shell.rs`（侧栏、`top_bar`、底 `player_bar`） | 6 项主导航（首页/曲库/歌单/队列 + 底部均衡器/设置）；宽命令栏搜索框；右侧上下文停靠栏（`正在播放/队列/详情` 合并页签，设置与均衡器页默认收起）；82px 底传输条改 `CenteredTransport`（左模式、中三键、右心形，播放圆钮几何居中） | 复用现有搜索状态与 `ComboBox` 分组逻辑；不引入新动画依赖，用 `ctx.animate_value_with_time` 短过渡 |
| 曲库 / 列表 / 详情 / 队列 | `base/app/src/ui/pages.rs`、`base/app/src/ui/common.rs`（`SongTable`、`album_grid`、`selection_bar`） | 曲库胶囊条；详情页统一封面取色渐变 Hero；R1 行右侧 `心形+更多`（PC 行保留时长+快捷入队悬停或心形+更多按最终审阅确认，原型 PC R1 行当前保留时长、心、更多，队列快捷入队收菜单/快捷键——以你审 HTML 的结论为准）；队列中枢双分段；非默认播放状态汇总徽章行 | **保持 `common.rs` 虚拟列表/行高测量与排序 `data-initial` 跳转性能**，不逐行跑持续动画 |
| 播放页 Listening Room | `base/app/src/ui/now_playing.rs` | 按本规范 `Listening Room` 重写布局分支：**默认常显水平居中歌词（不设「歌词」页签）**，右上仅保留 `队列`、`详情` 两个切换按钮；队列/详情打开时显示 `✕` 关闭按钮，点 `✕`、再点当前按钮或点右侧外空白处均收起回默认歌词（`playerTabPC` 回到 `lyrics`），左上 `⌄` 与 `Esc` 退出整个聆听室且重置为默认歌词；右区去卡片外框与所有分隔线，当前行用浅底圆角 pill 高亮、去左竖线；光丝频谱绘制 64 段快照（预分配固定数组，零堆分配），`偏移` 弹层与 `音效与工具` 聚合弹层支持点外部与 `Esc` 优先分层关闭 | **顺带修正原生已知窄头缺陷**：`now_playing.rs:1089` `action_count = 5` 却画 6 钮导致预留 174px 画 210px——迁移 R1 窄头时预留改为 6 钮 210px（原型默认即修正态，`rawBugs` 仅供对照）；修复 `pages.rs:1915–2015` 歌词设置字面 `????` 乱码字符串（R1 文案默认正确） |
| 设置与均衡器 | `base/app/src/ui/pages.rs`（`2030–3071` 设置区）、EQ 页代码 | 顶部横向 7 分类胶囊行 + 同行右侧搜索框（去掉左侧分类栏，内容区全宽；输入时仅过滤下方结果区，不重建搜索控件焦点）+ 皮肤预览卡；均衡器绘制 SVG/egui Painter 响应曲线（10 段增益插值曲线） | 按第 6 节逐项映射表核对每个 `Settings` 字段，特别注意 PC `resume_other_queues` 字段与 `output_device` 下拉/试听按钮不能漏 |
| 弹窗与菜单 | `base/app/src/ui/dialogs.rs` | S420 / M560 / L760 三档宽度 token；歌词搜索双栏（宽屏左右候选+预览）；删除歌曲改两张互斥选项卡；所有 `Modal` 复用现有 `widgets::modal` 焦点与 Esc 关闭栈 | 删除本地文件确认保留系统原生二次风险文案，不把「从曲库移除」与「删除文件」混在一个勾选里误触 |
| 伴随窗 / 托盘 / SMTC | `base/app/src/ui/companion.rs`、`base/app/src/desktop.rs` | 迷你播放器 R1 无边框样式（保留卡片 `LILT` 拖拽柄与 5 键，去掉依赖 OS 白标题条的样式）；桌面歌词 R1 单行层级样式；托盘与 SMTC 行为不变 | 桌面歌词锁定态继续用 egui `painter` 多次偏移绘制描边文本（原生 `paint_text_outline` 思路），保持点击穿透 (`WindowLevel::AlwaysOnTop` + mouse passthrough) 与系统锁屏无关逻辑不变 |

### 8.2 Android（Kotlin · Jetpack Compose Material 3）

| 迁移层 | 目标文件（均位于 `base/app/android/app/src/main/java/dev/lilt/player/`） | 具体迁移任务 | 复用 / 禁止事项 |
| --- | --- | --- | --- |
| Token 与主题 | `ui/Theme.kt`、`ui/ThemePacks.kt`、`data/SettingsStore.kt` | 在主题层提供 R1 `LiltColors` 扩展语义色（`surfaceLow`、`surfaceHighest`、`onAccent` 动态亮度选择、`accentSoft`），对 6 强调色做浅色压暗映射与 `sky→cobalt` 兼容；Classic 5 模式与 6 皮肤包全部映射到新语义 token | **不升 Compose BOM、不引入玻璃模糊库**；`SettingsStore` 持久化键名全部不变（向后兼容现有用户 `lilt_settings`） |
| 导航与新 IA 壳 | `MainActivity.kt`（NavHost、底部容器）、`ui/HomeScreen.kt` | 新 IA 下常驻 4 项 `NavigationBar`（`首页/曲库/搜索/队列`）；`queues-hub` 合并原 `QueuesScreen` 与当前队列视图（双分段）；悬浮圆角迷你播放器（`Surface` `tonalElevation`/实心 `surfaceContainerHigh`）浮于 `NavigationBar` 上方；删除 R1 常驻 QueueButton 横条（旧 IA 对照分支保留） | 路由 `route` 字符串保持不变或做别名映射，保证深链/BackStack 行为兼容；`LaunchedEffect` 处理 Back 与底 Tab 重选回到根分区 |
| 曲库与详情 | `ui/LibraryScreens.kt`、`ui/LibraryDetailScreens.kt`、`ui/PlaylistScreen.kt`、`ui/AlbumDetail`（在 `LibraryDetailScreens.kt`） | 曲库顶部 `ChoicePill` 胶囊前 4 个首屏可见；R1 歌曲行右侧只放 `心形 + 更多`（更多菜单复用 `Components.kt` DropdownMenu 项），左滑 `SwipeToDismissBox` 或自绘 `offset` 抽屉放 `下一首 / 入队`；多选用底部悬浮工具栏（`AnimatedVisibility` + `graphicsLayer`）；详情页统一封面取色渐变 Hero | `< 400dp` 宽度处理沿用 `LocalConfiguration`；多选与左滑互斥；行内按钮热区 ≥ 40dp |
| 播放页与歌词 | `ui/PlayerScreen.kt`、`ui/PlayerArt.kt`、`ui/LyricsPlayerScreen.kt`、`ui/ProgressLyricText.kt`、`ui/Playhead.kt` | `CenteredTransport` 改为 `Row` 三段等重配平（左 `weight(1f)` 单模式钮、中三键、右 `weight(1f)` 内左对齐心形，播放圆钮居中）；封面 `min(maxW-64.dp, 320.dp)` 与短屏收缩 + 上区 `verticalScroll`（子项不压缩）；居中三行夹心歌词预览（上一句/当前句/下一句，无左侧竖线，当前句更大加粗，整块点击进 `lyrics-view`，播放行变化局部刷新预览）；底部 5 键改为 `工具/歌词/队列/添加到/词`；歌词查看器改为居中大字号渐变遮罩列表（含纯文本歌词居中） | 沿用 `Playhead.kt` 进度采样与 `ProgressLyricText` 卡拉 OK 绘制（不整行 `recompose` 每帧，只刷新进度状态读取）；暂停时停止光晕动画 |
| 工具 BottomSheet 与弹层 | 新建 `ui/ToolsSheet.kt`（或放入 `Components.kt`）、`ui/AddToPlaylistSheet.kt`、`ui/AddSongsToPlaylistSheet.kt`、`ui/LyricsSearchDialog.kt`、`ui/DeleteSongDialog.kt` | 新增真 `ModalBottomSheet` `ToolsSheet` 聚合均衡器、速度、睡眠、A-B、单曲停、歌词、书签、悬浮歌词、存队列、加入歌单、标签、夸克链接、删除；将 `AddToPlaylistSheet.kt` / `AddSongsToPlaylistSheet.kt` 从 AlertDialog 迁为 `ModalBottomSheet`；`LyricsSearchDialog` 在 R1 改为 BottomSheet（窄屏 `候选/预览` 分段、宽屏双栏，支持失败重试态）；删除歌曲改两张互斥选项卡 | 简单文本输入（新建/重命名歌单）与删除确认保留 `AlertDialog`；`ModalBottomSheet` 状态用 `rememberModalBottomSheetState(skipPartiallyExpanded = true)` |
| 列表与下拉菜单锚定 | `ui/LibraryScreens.kt`、`ui/PlayerScreen.kt`、`ui/PlaylistScreen.kt`、`ui/Components.kt`（`DropdownMenu`） | Android 下拉与上下文菜单统一靠右锚定：菜单右缘对齐屏幕右侧内容边距（约 12dp，可用 `DropdownMenu` `offset` 或自定义 `PopupPositionProvider` 实现），垂直位于触发按钮下方（不足时向上翻），菜单高度限制在屏幕内可滚动；行 `⋯`、排序、播放器 `⋮`、歌单/队列 `⋯` 规则一致，不做屏幕居中弹出 | 锚定计算基于按钮在窗口中的 bounds（`boundsInWindow()`）与窗口尺寸，兼容横屏、分屏与小窗模式 |

| 设置与均衡器 | `ui/SettingsScreen.kt`、`ui/EqualizerScreen.kt`、`data/SettingsStore.kt` | 单页 7 个横向可滚分类胶囊 + 顶部圆角搜索框 + 当前分类全宽组卡片（无二级分类页栈；搜索时跨分类匹配标签/副标/关键词并直接渲染同一可操作控件、`key(id)` 保状态）；按第 6 节表把锁屏与悬浮歌词合并进 `system` 分类、About 内联进 `about` 分类（保留 `AboutScreen(vm, onBack)` wrapper 兼容 `/about` 路由）；EQ 页 `R1EqCurve` 响应曲线 + `eq_layout` 推子/滑条切换（自绘竖推子与横向 Slider，均可在 EQ 关闭时拖动） | 逐项核对 `SettingsStore` 全部 StateFlow setter 已连到新控件；`output_device` 为 PC 独有不在手机显示；`eq_layout` 为唯一新增可选键（默认 `"faders"`），既有键名零改动 |
| 锁屏、悬浮歌词、通知、小部件、权限 | `ui/LockScreenScreen.kt`、`playback/PlaybackService.kt`（悬浮窗 `WindowManager` / MediaStyle 通知）、小组件 Provider、`MainActivity.kt` 权限页 | 锁屏保留原生布局与 `LockScreenTransport`（左心、中央白.18 圆钮三键、右模式带字）与封面/5 行词/白进度条，仅将前景横向跟手改为左右双向横滑（自定义 `awaitEachGesture` 循环排除 SeekBar/传输行/提示按钮区域：横向激活 `|dx|>8dp` 且 `|dx|>|dy|`，松手 `|dx|>=104.dp` 触发 `onUnlock`、±小位移与取消弹簧回弹、纯竖直中止不触发），底部 `UnlockHint` 改为 `‹‹ 滑动解锁 ››` 单行朝外双箭头（可点击触发 `onUnlock`，`BackHandler` 也走 `onUnlock`）；`onUnlock=finish()` 绝不调用 `requestDismissKeyguard`；通知权限行走真实 `areNotificationsEnabled()` 与系统设置 Intent | **绝不绕过 Android Keyguard**；悬浮窗继续用 `TYPE_APPLICATION_OVERLAY` 与现有 `SYSTEM_ALERT_WINDOW` 流程；通知继续走 Media3 `MediaSession` 通知 |

---

## 9. 验收与回归基线

- 全量自测入口：`tools/verify_lab.py`（命令见 [`README.md`](README.md)）。
- 场景对照表：[`screen-matrix.md`](screen-matrix.md)（每条场景对应源码锚点与原生实抓参考图路径）。
- 原生基线锚点：冻结提交 `198456e474b4ec928e95c15edeadb4d24d24792a`。在原生迁移开工前与完成后，都应执行：
  ```powershell
  git diff --stat 198456e -- base/app/src base/app/android/app/src
  ```
  来核对改动边界（原生迁移阶段允许且仅允许 `base/app/src/**` 与 `base/app/android/app/src/**` 变更；`Cargo.toml`、Gradle BOM/依赖与 Room schema 保持零改动）。

### 9.1 原生落地验收实测结果（2026-12-26）

- **PC Rust（egui 0.37）**：
  - `cargo test --offline`：**157 passed / 0 failed / 5 ignored**（含 R1 调色板全矩阵对比度、三槽居中几何、底条 82px 内有/无徽章时播放圆与封面完整在条内、心形圆环网格无尖点逃逸、设置目录 38/38 字段映射、聆听室视图切换与外部点击纯函数、弹窗 S/M/L 宽度等测试）。
  - `cargo build --offline` 与 `cargo build --release --offline`：均 exit 0。
  - 无头隔离截图矩阵（`--screenshot` + 独立 `LILT_DATA_DIR`）：**90/90 场景全部出图**（覆盖壳/首页/曲库胶囊/队列中枢/详情 Hero/设置 7 分类与搜索/聆听室多态与弹层/EQ/弹窗/6 皮肤/6 强调色/`sky` 别名/窄窗），输出位于本地 gitignored `base/app/checks/native-r1-verify/pc/`。
  - 交互式实窗验证（真实鼠标点击 + 真实 Esc 键盘，独立数据目录，截图区域像素差分断言）：**11/11 通过**（聆听室默认歌词、右上仅队列/详情、三种关回默认歌词方式且不退出房间、工具弹层打开时 Esc 与点外部均只关弹层、无弹层 Esc 退出聆听室、重进默认歌词、`Ctrl+K` 聚焦搜索并输入过滤）；伴随窗口 `Lilt Mini Player` / `Lilt Lyrics` 标题与锁定黑键透明/多向描边/悬停解锁胶囊实机核验通过。
- **Android（Compose BOM `2025.04.01` 未升）**：
  - `./gradlew testDebugUnitTest`：**23 个测试套件、177 tests、0 failures / 0 errors / 0 skipped**（解析 JUnit XML 实测）。
  - `./gradlew assembleDebug` 与 `./gradlew assembleRelease`（含 R8 `minifyReleaseWithR8` 与 `lintVitalRelease`）：均 BUILD SUCCESSFUL。
  - 实机模拟器验证（**仅专用 AVD `lilt_ui_ref`**，脚本按 `emu avd name` 解析 serial，47 曲真实音频与 Room 全量夹具）：**74 项端到端检查全部通过（74/74，0 失败）**，结果在本地 gitignored `base/app/checks/native-r1-verify/android/android_r1_all_merged_results.json`——覆盖 4 底 Tab 与悬浮迷你播放器、曲库前 4 胶囊、行右心+更多无快捷入队图标、菜单右缘距屏右 12dp（实测误差 0.57dp）与点外部关闭、小位移回弹与满滑左滑入队真实队列数 `+1`、右锚定排序/播放菜单、居中三行预览及左右留白点击进歌词查看页、歌词查看页与播放页传输居中几何、工具 BottomSheet 分组与 A-B 设 A/清除真实状态环、添加到歌单/添加歌曲真 BottomSheet 写入 Room SQLite 行数 `+1`、歌词搜索 BottomSheet 候选/预览分段与关闭、删除歌曲双卡切换与取消数据库不变、EQ `eq_layout` 持久化与 Rock 预设曲线变化/重置像素归零、设置 7 分类全可达/About 内联/英文设置搜索直跳系统通知设置页、`sky` 强调色归一化、锁屏 10 项手势（左/右横滑解锁 finish、小位移/双向竖滑/SeekBar 拖动不解锁、返回键与点提示 finish）、迷你条左滑切歌与模式/心形切换。
- **持久化向后兼容审计（对比 HEAD 与工作区）**：PC `Settings` **63/63 字段零丢失、零类型变化、零丢失 `#[serde(default)]`**，`Persisted` 16/16 全保留，`ThemePack/ThemeMode/Language/RepeatMode` 枚举变体零删改，`Accent` 新增 `Violet` 并给 `Cobalt` 加 `#[serde(alias = "sky")]`；Android `lilt_settings` 全部既有 SharedPreferences 键名与读写类型零变化（仅新增 `eq_layout`）；窗口标题 `Lilt Mini Player` / `Lilt Lyrics` 不变；全代码库 `requestDismissKeyguard` 出现 0 次；`Room` schema JSON、`Cargo.toml`、Gradle `build.gradle.kts` 零改动。
- **HTML 原型自测基线未动**：`verify-report.json` 保持 `passedAll = true`、**892 条断言 / 0 失败**、543 次场景矩阵检查全过、0 外部请求/页面异常/控制台错误。
