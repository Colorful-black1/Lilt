# Lilt 界面帧率优化方案（桌面端 + Android）

- 基线提交：`cbb28df`（审计基于 `da7e65b`；行号在执行时以函数/代码锚点为准）
- 编写日期：2026-12-18
- 范围：桌面端（Rust + egui/eframe + Rodio）与 Android 端（Kotlin + Jetpack Compose + Media3 + Room）的 UI 重绘、重组、动画、绘制与构建配置。
- 方法参考本机 skills：`animation-performance`（先命名预算消耗原因、区分代码验证与需真机录制、在目标中端设备与高刷屏上验收）与 `improve-animations`（先审计后按影响/成本排序、方案可独立执行、不推翻已定设计）。本方案只写计划，不修改源码。

---

## 0. 结论摘要（先看这里）

两端各有一个"主战场"：

- **桌面端**：egui 是立即模式，任何 `request_repaint_after(16ms)` 都会触发整窗口逻辑/布局/三角化/提交。当前播放页打开后：
  1. 底下完整的主页面（侧栏、顶栏、播放条、歌曲/专辑列表）仍在布局和绘制，随后被不透明播放页完全盖住（`ui/shell.rs:30-136`）；
  2. 暂停时播放页仍以 16ms 请求重绘（`app.rs:6095-6099`），背景漂移按墙上时钟继续走（`player_theme.rs:325`），频谱峰值在暂停时继续衰减（`player_theme.rs:881`）；
  3. 播放页每帧克隆当前歌曲、完整歌词 `Vec<(f64,String)>`、活动队列，并在 `ScrollArea::show` 里对全部歌词行逐行排版、创建动画与 `String` 键（`ui/now_playing.rs:41,155,176,1435-1519,1601-1708`）；
  4. 歌曲页每帧对全库重新做拼音排序并克隆 `keys`（`pages.rs:371-384`、`app.rs:5867-5994`、`model.rs:1363-1400`），歌表每个可见行还会克隆整首 `Song`（`common.rs:274`）；
  5. 桌面歌词/迷你播放器在播放时每帧多次深拷贝整份歌词快照（`app.rs:5060-5115`、`companion.rs:236,878,1281`），且桌面歌词以 16ms 重绘 8 方向描边文字。
- **Android 端**：最主要的问题不是单个动画的 draw 开销（`Playhead`、`ProgressLyricText` 与 10Hz 背景漂移已经做过一轮优化），而是**状态粒度太粗**：
  1. `LiltViewModel` 每 500ms 把 `positionMs` 写进全新 `PlayerUiState`（`LiltViewModel.kt:354-364,419-445`），所有在顶层 `collectAsStateWithLifecycle()` 了 `vm.player` 的页面（Home / Library / Settings / Player / 专辑、艺术家详情 / Playlist / Queue / Search）每 500ms 整页重组一次；`SettingsScreen` 甚至不显示进度，却也因此 2Hz 重组整个设置页；
  2. `LibraryBrowser` 每次重组都执行未 `remember` 的全曲库标签循环（每首歌创建一个 `SimpleDateFormat`，`LibraryScreens.kt:200-217`），与上一条叠加时代价极大；
  3. `rememberLowBandEnergy` 在暂停时仍每 50ms 拷贝频谱数组并发布新能量值（`PlayerArt.kt:395-413`），暂停页面无法真正静止；
  4. `SettingsScreen` 顶层一次收集 40+ 个 Flow（`SettingsScreen.kt:163-199`），整页 `verticalScroll`；
  5. `Modifier.composed` 的按压缩放在每个可点行/按钮上创建隐藏组合与动画（`Motion.kt:74-125`），`SongRow` 每行还带 `AlbumArt` 的 `Crossfade` 与 `FavoriteButton` 的 `LaunchedEffect`；
  6. 实际分发的 APK 是 debug 构建（`package.ps1` / README），Compose debug、无 R8、无 Baseline Profile，天然比 release 慢一截。

**建议顺序**：先补测量基线（含 Android benchmarkable release build），再做桌面端的 D1/D3/D2/D5/D4 与 Android 端的 A1/A5/A4/A2/A3，最后处理桌面歌词、锁屏、列表细节与构建/基线配置。

---

## 1. 目标、约束与验收口径

### 1.1 帧预算

- 60Hz 屏幕：单帧 **16.7 ms**；120Hz 屏幕：单帧 **8.3 ms**。
- 验收按高刷屏预算设计，至少在中端 Android 真机与 Windows 核显/中端笔记本上录制验证；不在开发机上凭手感下结论。
- 目标（按场景）：
  - 滚动歌曲列表 / 专辑网格 / 歌词列表：丢帧率 < 1%，p99 帧时间 < 2× 预算；
  - 播放页播放中（含频谱与卡拉 OK 填充）：p95 ≤ 预算，无连续掉帧；
  - 播放页暂停 / 锁屏空闲 / 静止设置页：**持续帧数为 0（或仅 1Hz 时钟类更新）**，不出现 20Hz/60fps 的空转；
  - 桌面端暂停的播放页与空闲页面不应产生连续 16ms 重绘；内存分配热点应从每帧归零/近零。

### 1.2 约束

- **不改视觉设计**：六套主题、封面取色、动效节奏、毛玻璃/纸张/警示条/霓虹装饰保持；每项改动前后需用同规格截图对比（桌面 `--screenshot` 与 Android 模拟器截帧；本轮原生 release 基线参考图见本地 `base/app/checks/ui-html-lab/reference/`）。
- **不改产品边界**：仍是本地优先；不新增账号/统计/崩溃上报 SDK；测量代码只放本地开发/独立 benchmark 模块，不上传数据。
- **尊重已定设计**（见 `docs/ui-motion-system.md` 与 `prototypes/ui-lab/DESIGN-SYSTEM.md`）：
  - `Playhead` 帧时钟外推、`ProgressLyricText` 在绘制阶段读进度、`ImmersiveBackdrop` 10Hz 漂移且暂停停止、reduced motion 开关，都保留为范例，不要改回逐帧重组/状态驱动布局；
  - 桌面端 "only while now-playing / page fade / window expand active" 的 16ms 重绘约定继续遵守（本次在此基础上增加"暂停/无动画不入 16ms 循环"）。
- **隐私与权限**：Android Macrobenchmark 只在 `benchmark` 构建类型与独立模块运行；应用本体不增加权限或联网上报。

### 1.3 严重度定义

| 级别 | 含义 |
|---|---|
| P0 | 大部分场景持续消耗帧预算，或直接造成整页级卡顿/掉帧；应先做 |
| P1 | 高频交互或特定页面（桌面歌词、锁屏、长列表、设置拖动）明显卡顿 |
| P2 | 开销较小、只在特定主题/冷启动/边缘场景出现，或属于打磨 |

---

## 2. 桌面端（Rust + egui/eframe）

### 2.1 问题清单

| ID | 级别 | 位置 | 原因 | 代码验证 | 修复方向 |
|---|---|---|---|---|---|
| D1 | P0 | `ui/shell.rs:30-136` | 播放页覆盖层打开时，底层主界面（顶栏、侧栏、播放条、CentralPanel 页面）仍完整布局与绘制，随后被不透明播放页盖住 | 已验证 | `render()` 在播放页完全进场后走快路径，只画标题栏 + 播放页 + 弹窗/Toast |
| D2 | P0 | `app.rs:6095-6099`；`player_theme.rs:325,881` | 播放页可见就 16ms 重绘，暂停也如此；背景漂移用墙上时钟每帧变化，暂停时频谱峰值仍衰减 | 已验证 | 仅在播放/拖拽/进场/抽屉/菜单动画时保持帧循环；暂停冻结视觉时钟；动画期用 vsync 驱动重绘 |
| D3 | P0 | `ui/now_playing.rs:41,144-176,1435-1519,1601-1708` | 每帧克隆 Song/完整歌词/活动队列；歌词用 `ScrollArea::show` 渲染全部行，每行克隆 `song.key` 造 Id、调用动画、重复 `layout`，活动行再排版一份填充文本 | 已验证 | 共享 `Arc` 歌词/缓存当前曲与队列预览；歌词按视口虚拟化；稳定 Id；仅对活跃/邻行做动画；只对活跃行画进度副本 |
| D4 | P0 | `ui/player_theme.rs:299-530,649-673,789-996` | 每帧程序化绘制数百个形状：Zzz 扫描线约每 4px 一条、霓虹 42 星 + 网格、标题 14 段裁剪渐变文字、最多 56 根多形状频谱柱（暂停仍在算峰值衰减） | 已验证 | 精简形状/柱数、标题渐变改少段；静态背景按尺寸/主题烘焙成纹理；暂停冻结频谱 |
| D5 | P0 | `ui/pages.rs:371-384,521-527`；`app.rs:5867-5994`；`model.rs:1363-1400`；`ui/common.rs:274` | 歌曲/收藏页每帧重新过滤、拼音排序（比较器里反复加锁+克隆字符串）、重建 `keys` 与字母列表；歌表每个可见行每帧 `.cloned()` 整首 Song | 已验证 | 在 `LiltApp` 缓存排序结果/键/字母索引（按 revision 失效）；排序前预计算拼音键；行渲染借用数据或返回动作 |
| D6 | P1 | `ui/common.rs:1020-1105,1233-1304,1435,1570`；`ui/pages.rs:902,1043,1166,1511,3757,3822,3899` | 专辑网格克隆整份 `Vec<AlbumEntry>`，艺术家/歌单/文件夹/队列/搜索/书签整表克隆并全量渲染，未用 `show_rows` | 已验证 | 借用/共享缓存，改动作队列；长列表与网格按行虚拟化 |
| D7 | P1 | `app.rs:5060-5115`；`ui/companion.rs:236,878,1173-1175,1281,1558-1560,641+` | 桌面歌词播放时 16ms 重绘；快照构建、写入互斥锁、绘制前读取各深拷贝一次整份歌词；`paint_outlined_line` 每帧重新布局并画 8 份描边文字 | 已验证 | 用 `Arc` 歌词 + 只在状态变化时替换快照；位置单独原子读；缓存 galley；按"当前行是否在唱"决定是否 16ms；评估 30fps 上限或保留 16ms 但只在小层更新 |
| D8 | P1/P2 | `app.rs:6061-6075` | 播放中任何静态页面都以 100ms 请求整窗重绘（仅为进度条/时间） | 已验证 | 评估 200–250ms 或仅在播放条可见/被交互时 100ms；基准对比 CPU 与进度观感 |

### 2.2 详细方案

#### D1 播放页快路径（最高收益）

**现状证据**

- `ui/shell.rs:30-136`：固定渲染 `title_bar`、`top_bar`、`player_bar`、`sidebar`、`CentralPanel`（`pages::render_page`），再在 `132` 画 `dialogs::now_playing`（`ui/dialogs.rs:13-15` → `ui/now_playing.rs:36`）。
- `ui/now_playing.rs:226-244` 用 `egui::Area::new(...).fixed_pos(screen.min).order(Order::Foreground)` 画不透明的全窗背景，`screen = title_bar::content_rect(ctx)`，实际只保留标题栏可见。

**改动步骤**

1. 在 `shell::render` 计算播放页是否已完全进场：
   ```rust
   let enter_done = crate::ui::motion::reduce_motion()
       || app.now_playing_since
           .is_some_and(|t| t.elapsed().as_secs_f32() >= motion::PLAYER_ENTER_SECONDS);
   let player_only = app.now_playing && enter_done && app.screenshot.is_none();
   ```
2. `player_only` 时跳过 `top_bar`、`player_bar`、`sidebar`、`CentralPanel`（`pages::render_page`）、`queue_overlay`（`if !app.now_playing` 反正跳过），只保留：
   - `title_bar::render`（拖动/缩放/主题标题栏）；
   - `dialogs::now_playing`（播放页；其内部 `now_playing.rs:352,910,1199` 已负责播放页内的队列抽屉）；
   - `modals`、`draw_toast`、`title_bar::handle_resize_edges`。
3. 未完全进场的前 320ms 保留原路径，让现有交叉淡入仍有底层页面可透出；`enter_done` 后底页不可见，跳过不产生视觉差异。
4. 检查截图自动化：`LILT_START_PAGE=now`、`LILT_PLAYER_DETAILS`、`LILT_NAVIGATE_FRAME` 等路径在 `now_playing` 场景下仍正常；`--screenshot` 时保留完整渲染或确认快路径产物一致。
5. 核对 `ctx.content_rect()`、`title_bar::content_rect(ctx)` 与 `CentralPanel` 缺失后是否影响任何 `Area` 的坐标假设；`now_playing` 用固定坐标，不依赖面板可用区域。

**风险与回归**

- 播放页内弹窗/抽屉/音量弹条若依赖根 `Ui` 的某些区域，需要逐项截图验证（含窄窗音量弹条 `shell.rs:133`）。
- 键盘快捷键（`handle_shortcuts`）在 `logic()` 中与渲染无关，不受影响。
- 验收：播放页打开后 ETW/WPR 中 `pages::render_page` 与侧栏/播放条不再出现在帧采样；同一场景帧时间明显下降；`checks/` 播放页截图逐像素一致（允许抗锯齿差异）。

#### D2 重绘策略：暂停不空转、帧率由 vsync 驱动

**现状证据**

- `app.rs:6095-6099`：`if self.now_playing && !hidden { ctx.request_repaint_after(Duration::from_millis(16)); }` 不论 `app.playing`、是否正在交互。
- `ui/player_theme.rs:325`：`drift = (now * 0.018).sin() * 0.045`，`now` 来自 `ctx.input().time`，暂停时仍变化；`pulse` 为 0 但 `drift` 继续驱动背景变化。
- `ui/player_theme.rs:872-885`：`playing` 只影响相位正弦，`peaks` 在 `else if !reduce_motion` 下暂停仍按 `dt * 0.34` 衰减。
- `ui/now_playing.rs:97` 的封面呼吸由 `breath_energy` 收敛到 0，暂停最终停住；但重绘循环仍持续。

**改动步骤**

1. 维护"当前帧是否需要连续刷新"的判定（返回 bool）：
   ```rust
   fn wants_player_animation(app: &LiltApp) -> bool {
       app.now_playing
           && (app.playing
               || app.now_playing_since.map_or(false, |t| t.elapsed().as_secs_f32() < motion::PLAYER_ENTER_SECONDS)
               || app.page_transition_at.is_some()
               || app.queue_drawer_animating()
               || app.toast.is_some()
               || app.pointer_dragging_in_player) // 拖动进度/滑块期间
   }
   ```
   具体字段按实际交互补齐（egui 中可用 `ctx.is_using_pointer()` 作为兜底：按住时保持 16ms）。
2. `app.ui()`：
   - 需要连续刷新时调用 `ctx.request_repaint()`（由 eframe/winit 按显示器刷新节拍驱动；避免 16ms 定时器与 60Hz vsync 相位打拍导致偶发 33ms 帧，也允许高刷屏以刷新率走）。
   - 暂停且静止时不再请求 16ms；若仍需低频刷新（如进度文本、迷你条），沿用 `logic()` 中 `app.rs:6063-6075` 的 100ms/250ms 低频请求；完全无变化时零请求。
   - 有页面淡入（`page_transition_at`）保持连续请求直到结束（现有 6099-6102 可统一进该函数）。
3. 冻结视觉时钟：在 `LiltApp` 增加 `visual_time: f64`（或播放累计时间）：
   - `logic()` 中仅当 `app.playing`（或短时一次性动画）时推进，否则保持不变；`now_playing` 把 `now` 替换为 `self.visual_time as f32`（或 `ctx.input().time - paused_offset`）。
   - 或者把 `playing` 传入 `paint_backdrop`，暂停时用保存的 `drift_phase`（最后一次播放值），而不是墙上时钟 `now`。效果：暂停时画面完全静止但不跳变，恢复播放从原相位继续。
4. `player_spectrum`：暂停时冻结 `levels/peaks`（仅 `playing && !reduce_motion` 才做峰值衰减/平滑）；仅当 `playing` 时才平滑并重算。
5. 桌面歌词窗口（`ui/companion.rs:1173-1175`）同理：播放中 `request_repaint()` 或保留 16ms，但先用 D7 降低每帧绘制/分配；暂停时不请求。迷你播放器 `1558-1560` 的 33ms 循环改 100–250ms 或仅在拖动时高频（其进度条 3Hz 更新可接受，或仅当卡片里存在动画时）。

**验收**

- 播放页暂停后 5 秒内采样：`now_playing` 连续重绘帧数 = 0（或仅剩 1Hz 时钟类）；CPU 从持续占用降到接近系统空闲；切回播放立即恢复流畅动画，无跳帧/跳色。
- 播放中在 60Hz/120Hz/144Hz 屏上 PresentMon 帧间隔无明显"每 2–3 帧一抖"的节拍抖动。
- 现有 reduced-motion 开关仍跳过漂移/呼吸/过渡。

#### D3 播放页数据与歌词：消除每帧克隆与全量排版

**现状证据**

- `ui/now_playing.rs:41`：每帧 `app.current_song().cloned()`（Song 含多个 String/PathBuf）。
- `144-146`：每帧 `app.load_cover_texture(ctx, song)`；`load_cover_texture` 内部 `cover_key` 用 `format!` 生成 key（虽命中 HashMap，但每帧仍有分配）。
- `154-175`：每帧 `app.active_queue().cloned()` 克隆整条队列的 song key 列表，只取 8 首。
- `176`：每帧 `app.lyrics.clone().unwrap_or_default()` 深拷贝整份歌词。
- `1431-1519`：`ScrollArea::show` 遍历 `for (index, (time, line)) in lyrics.iter().enumerate()` 全部行：
  - `1448-1457` 每行构造两个 `Id::unique`，其中两次 `current.map(|song| song.key.clone())` 每行克隆 String；
  - `1458-1472` 每行调用两次 `ctx.animate_value_with_time`（即便非活跃行值不变）；
  - `1490` 每行调用 `lyric_line`，其 `1619,1627` 用 `original.to_owned()`/`translation.to_owned()` 每帧分配 String 再 `layout`；`1674` 活跃行再次排版一份 `played_galley`；`1501-1506` 每行挂 context_menu 闭包；
  - 超过视口的行也被排进布局并生成绘制形状，只是最终被 clip 掉。
- `144` 起每个渲染周期还计算 `lyrics_timed`, `lyric_colors` 等（后者轻量）；但 `active_line` 倒序扫描（小成本）。

**改动步骤**

1. **共享不可变歌词**：
   - 在 `LiltApp` 中把解析后的歌词保存为 `Option<Arc<Vec<(f64, String)>>>`（或 `Arc<LyricsSheet>` 同时带 `timed: bool`、原文/翻译拆分缓存）。`load_current_lyrics` 仅在切歌/歌词保存/在线返回时替换 Arc；
   - `now_playing`、`companion_snapshot`、桌面歌词渲染全部只 `Arc::clone`；
   - 同步修改 `ui/now_playing.rs::right_pane`、`lyric_line` 等接收 `&[(f64, String)]` 或 `&Arc<...>`，去掉每帧 `app.lyrics.clone()`。
2. **缓存当前曲显示数据**：
   - `LiltApp` 缓存 `now_playing_song: Option<(String, Song)>`（key = `current_key`，在 `track_transition_state`/切歌/标签编辑/收藏变化后失效）或直接用 `current_song()` 借用，把需要 `&mut app` 的界面回调改到渲染后统一应用；
   - `cover_key` 改为按 `song.key` + cover 版本缓存（`cover_cache` 用 song.key 或 `(album, cover_path)` 已缓存），并缓存 `current_cover_texture: Option<TextureHandle>`；切歌时更新，不要每帧 `format!` 查询。
3. **缓存队列预览**：
   - 用 `(active_queue_id, queue.index, queue_generation)` 作为缓存键，计算 `Vec<(String, String, String)>` 最多 8 项（仍按现有逻辑跳过当前后取 8 首）；只在切换歌曲/队列变更时重算。播放页 Details 和队列抽屉共用。
4. **歌词虚拟化**：
   - 预先为当前歌词建立布局缓存（例如存到 `LiltApp` 或 `ctx.data`，键：`song_key, available_width 量化到 1px, font_size 量化到 0.5, translation 开关, 主题 lyric colors`）：每行保存 `height`, `main_galley: Arc<Galley>`（以及翻译 galley、拆分出的原文/译文），只在宽度/字号/主题/歌词变化时重建。
   - 使用 `ScrollArea::vertical().show_viewport(...)`（egui 0.37 提供 `show_viewport`，闭包拿到视口矩形）：
     - 先 `ui.set_max_width(width)` 并占用总内容高度（`ui.allocate_space(Vec2::new(width, total_height))` 或用整体 `UiBuilder` 设 `max_rect` 高度）；
     - 根据 `viewport`（内容坐标）与每行 `[top, top+height]` 二分/线性定位首尾可见下标，只对可见行（加前后各 1–2 行缓冲）绘制与注册交互；
     - 自动居中：计算当前活跃行中心对应滚动偏移，使用 `ScrollArea::vertical_scroll_offset`/状态在活跃行切换时设目标，替代 `ui.scroll_to_rect(response.rect, Some(Align::Center))`（或保留 scroll_to_rect 但针对可见行附近的占位矩形），避免对不可见行测高。
   - 注意保留：点击行 seek、右键菜单、active 行 progress 填充随时间逐帧更新、`ScrollArea` 滚动位置保持、窗口缩放/字号偏移调整后的重新布局。
5. **稳定的 Id 与按需动画**：
   - 每帧只计算一次 `song_hash: u64` 或 `song_key: &str`（不要 clone），行 Id 用 `egui::Id::new(("np_lyric_size", song_hash, index))`；
   - `animate_value_with_time` 只对当前活跃行、刚失去活跃的行以及其相邻 1 行调用；其余行直接用 `lyric_size` 与固定透明度 0.76；
   - 活跃行的 `lyric_line`：先画主 galley（未播放色）；进度 >0 且 <1 时，只在裁剪矩形内绘制同一份主 galley（可提前缓存按 progress_color 排版的 `played_galley` 或直接用 `galley_with_override_text_color`，避免每帧重新 `layout`）；非活跃行不生成进度副本；
   - `lyric_line` 的 `original.to_owned()`/`translation.to_owned()` 改为只用缓存行数据的 `Arc<Galley>`，不再每帧分配文本。
6. **活跃行查找**：歌词时间有序，可用 `partition_point`/二分找到最后一个 `time <= position + 0.1` 的行，替换倒序线性扫描（小优化）。

**风险与回归**

- `ScrollArea` 虚拟化后需要重新验证：鼠标滚轮滚动到任意行、点击歌词 seek、右键"歌词搜索"、活动行自动居中（包括切歌、拖进度条跨多行、翻译行 2–3 行高度）、窗口 resize、`--screenshot` 带 `LILT_LYRICS_OFFSET=500` 的截图。
- 虚拟化时不要破坏 egui 的交互 ID 稳定性（用 `(song_hash,index)` 稳定 ID）。
- 验收：长歌词（200+ 行含翻译）播放中帧时间不再随歌词总行数增长；堆分配从每帧数百次降到常量；`LILT_LYRICS_OFFSET` 截图与改前视觉一致。

#### D4 装饰绘制：减少每帧形状与烘焙静态层

**现状证据**

- `ui/player_theme.rs:299-530` `paint_backdrop`：
  - `413-421` Zzz 扫描线 `while y < rect.bottom()` 每 4px 一条 `line_segment`（1080px 高约 270 条）；
  - `460-472` Neon 42 个星点 `circle_filled` + `473-480` 竖向网格线循环；
  - 其他主题的 `soft_orb` 每 orb 3 个圆（3–4 orb）；
  - `hazard_strip` 逐平行四边形 `convex_polygon`。
- `649-673` `paint_gradient_text`：对标题逐步裁剪绘制 `14` 份相同 galley，每份都提交一批文本形状。
- `789-996` `player_spectrum`：`count` 最多 56；每柱有渐变 quad、glow rect、峰值帽等；`881` 暂停仍衰减峰值；每帧分配/克隆 `levels/peaks` 存回 ctx data。
- `548-646` `paint_cover_aura`：Neon 每帧 3 层半透明圆角矩形带 `sin`；成本不高，可保留。

**改动步骤**

1. **静态背景烘焙**（推荐主方案）：
   - 把各主题中**不随播放变化的装饰**（Zzz 扫描线/顶部警示条、Neon 星点/网格、Genshin 金色角/风弧、Soft 纸感渐变/角落装饰、Classic 背景渐变）渲染到一张 `egui::ColorImage`/`TextureHandle` 缓存，键：`(pack, palette hash, 逻辑尺寸取整/窗口 resize 才失效, custom wallpaper id)`；使用 `ColorImage::new` 画到 CPU 像素或用 `egui::Painter` 的离屏方式生成（可接受在 resize/切主题时做一次，甚至可在后台线程生成后上传纹理）。
   - 以逻辑尺寸×`pixels_per_point`（可 0.5× 后 LINEAR 放大，暗色渐变/星点足够）生成；窗口拖动缩放时防抖 100ms 重建，避免每 resize 帧重烤。
   - 每帧 `paint_backdrop` 只画 1 张背景纹理 + 2–4 个动态光斑/脉冲圆（它们贡献封面呼吸和能量脉冲即可）。这样即使保留 60fps 动效，形状数也降一个数量级。
   - 纹理必须在切主题/切封面调色板/切壁纸/窗口尺寸变化时释放旧 `TextureHandle`，避免显存泄漏；`Custom` 壁纸沿用现有 `custom_theme.texture`，不要再复制一份。
2. **标题渐变**：
   - `paint_gradient_text` 的 14 段降到 4–6 段（或仅在 `now_playing` 大标题保留 >6 段，在紧凑布局用单色/2 段），每段间隔覆盖即可；截图对比 Genshin/Soft/Classic/Neon 下标题观感。
   - 或直接将标题 3 色渐变改为主色 `ink` + 强调下划线（需设计确认；默认仅减段，不改变外观）。
3. **频谱**：
   - 柱数上限从 56 降到 32（16 个原始频段插值仍能保持条形密度；窄窗按当前公式自然减少）；每柱保留 1 个渐变主体 + 可选峰值帽，合并 glow 到整块底板而不是每柱一个外发光矩形；
   - `levels/peaks` 改为复用持久 `Vec<f32>`（放 `LiltApp` 字段），避免每帧 `vec!`/`clone` 存回 `ctx.data`；
   - 暂停时直接按上次 levels 绘制并跳过平滑/峰值衰减；若 `!app.state.settings.audio_visualizer` 直接不绘制（当前已在 `now_playing` 里判空，保持）。
4. **`soft_orb` / `gold_corners` / `hazard_strip`**：保持视觉前提下，多 orb 可用单张径向渐变纹理替代 3 个圆；`hazard_strip` 片段可缓存为小纹理平铺（属于第 1 步烘焙范围）。

**风险与回归**

- 纹理方案需保证 DPI 缩放/多显示器移动后清晰度；窗口大尺寸下纹理内存上限（可按物理像素 × 0.5 封顶，例如最大边 2048）并记录。
- 每套主题、每种布局（≤840px 单列 / 两栏 / 最大化）各留一张改前后截图。
- 验收：播放页 60fps 下 CPU 帧时间显著下降（期望 30%+）；频谱/封面光环/漂移观感一致；暂停时画面静止。

#### D5 歌曲/收藏页缓存 + 消除行级克隆

**现状证据**

- `ui/pages.rs:371-384` 每次渲染：
  - 收藏页：构造 `rows` 并 `sort_favorite_indices`；
  - 歌曲页：`filter_and_sort(&app.songs, "", sort, desc, None, None)`；
  - 然后 `let keys: Vec<String> = indices.iter().map(|i| app.songs[*i].key.clone()).collect();`。
- `app.rs:5867-5994`：`filter_and_sort` 创建 `Vec<usize>` 并 `sort_song_indices_for`，比较器里每次调用 `pinyin_sort_key`（`model.rs:1363-1400` 全局 `Mutex<HashMap>` 查表并 `key.clone()`）；800 首歌排序约 1.6 万次比较 × 2 次加锁/克隆，发生在**每一帧**（滚动、悬停、正在播放的 10Hz 心跳、面板变化都会触发）。
- `pages.rs:521-527`：字母索引 rail 每帧遍历 `indices`，并 `letters.contains` O(字母表大小) 去重。
- `common.rs:274`：`show_rows` 的每个可见行 `app.songs.get(song_index).cloned()`；每帧可见约 15–25 行 → 每帧 15–25 次完整 Song 克隆。
- `common.rs:318-348` 等活动行画 3 个小竖条（每帧 3 个 rect，小成本，可留）；`draw_cover` 每行每帧生成渐变封面（`widgets::draw_cover`，canvas 小，成本可控，可在缓存方案后评估）。

**改动步骤**

1. 在 `LiltApp` 增加列表缓存结构（或 `egui::util::cache`/自定义）：
   ```rust
   pub struct SongListCache {
       library_rev: u64,       // 扫描/标签/收藏/排序/过滤变化时递增
       favorites: bool,
       sort: SortMode,
       desc: bool,
       indices: Vec<usize>,
       keys: Arc<[String]>,    // 播放/加入队列时 O(1) Arc clone
       letters: Vec<(char, usize)>, // 字母与首次出现位置
       total_duration: f64,
   }
   ```
   - 在 `app.rs` 维护 `library_rev`/`favorites_rev`：扫描结果应用（`apply_scan`）、标签编辑（`set_tags`）、收藏切换/批量（`toggle_favorite`/`set_favorite_keys`）、播放次数变化不需要影响排序键时可不递增；但播放次数会影响 `SortMode::Plays` 顺序，若当前 sort == Plays 或 MostPlayed 则同步递增。
   - `song_collection_page` 只读取缓存（未命中时构建一次），使用 `Arc::clone(&cache.keys)` 代替逐帧 clone；字母 rail 使用缓存 `letters`。
2. 拼音键预计算：
   - 在 `sort_song_indices_for` 里先把 `(index, title_key, artist_key, album_key, filename_key)` 计算一次再排序，避免比较器里反复 `pinyin_sort_key`；
   - 让 `pinyin_sort_key` 返回 `Arc<str>`（或缓存预先存入 `Song`/并行 Vec），不要每次从全局 HashMap 克隆 String；若保留全局缓存，至少在列表缓存构建时批量计算。
3. 行渲染去克隆：
   - 目标：`RowRenderer::rows` 渲染循环只持有 `&Song`，把点击/菜单/拖拽动作写入 `Vec<RowAction>` 或闭包局部变量，循环结束后再 `app.apply_row_actions(...)`；`is_current/selected` 已经通过 `app` 只读字段获取，`scroll_to_current` 可通过返回动作或修改已扫描标志处理。
   - 如果行内确实需要多步可变 app 操作，可先在循环里把每行渲染所需的只读字段提取为轻量 `RowView<'a>`，避免 `Song::clone()`；至少把 `app.songs.get(...).cloned()` 改为只在点击时复制。
4. `fav` 页同样走缓存，键里包含 `favorites` + `sort` + `desc`。

**验收**

- 合成 2000 首歌的曲库：进入歌曲页、连续滚动 10 秒、悬停行、播放中停留本页；改前后 PresentMon 帧时间与 WPR CPU 对比；`pinyin_sort_key` 调用次数在帧内不再出现。
- 收藏切换、排序点击、标签编辑、重扫后列表立即按新数据刷新（缓存失效正确）。
- 现有单元测试覆盖排序/收藏顺序需继续通过；新增缓存失效测试。

#### D6 其余列表虚拟化与整表克隆

**现状证据**

- `ui/common.rs:1020-1105` `album_grid`：`1024-1027` 每帧 `.filter_map(|i| app.albums.get(*i).cloned())`，把选中专辑的完整 `Vec<usize>` 克隆一次；`while index < albums.len()` 每行全部渲染。
- `1233-1304` `artist_list`：`1234` `app.artists.clone()`；全量渲染。
- `1435+` `playlist_grid`：`1436` `app.state.playlists.clone()`；`1543` `folder_grid`：`1570` `app.folders.get(path).cloned()`。
- `pages.rs:902` 队列页 `app.state.queues.clone()`；`1043/1166` 队列/歌单详情 keys clone；`1511` 书签页全量；`3757/3822/3899` 搜索页克隆全部 albums/artists/playlists；`search_results` 的构建见 `app.rs` 搜索缓存（保留现有按查询缓存策略）。
- 页面均用 `ScrollArea::vertical().show(...)`，非 `show_rows`。

**改动步骤**

1. `album_grid` / `artist_list` / `playlist_grid` / `folder_grid`：接收借用切片或 `Arc<[T]>`（而非每帧 clone）；把点击/播放动作延迟返回。
2. 虚拟化：
   - 行式列表（artists/queues/bookmarks/playlist detail/queue detail/search results）：改用 `ScrollArea::show_rows(ui, row_height, len, |ui, range| ...)`；已有歌曲表是范例（`common.rs:765-805`）。
   - 网格（albums/playlists/folders）：按列数换算 `row_count = ceil(len / cols)`，用 `show_rows(row_height, row_count, |ui, row_range|)`，每行内用 `horizontal` 只绘制 `row*cols..` 的卡片；列数随宽度变化时 `show_rows` 自动以新行高工作，注意行高含 `card_w + gap`。
   - 卡片内仍使用纯绘制（封面+两行文字）保持原有视觉。
3. `queues`/`playlists` 详情 keys：把 `Vec<String>` 改为 `Arc<[String]>`（或借用），切歌/列表未变时不每帧 clone。
4. 书签页/搜索页的过滤列表用 `remember`/缓存键（搜索查询 + 数据 revision）避免每次滚动重复构造。

**验收**：大专辑/艺术家/队列/搜索结果列表滚动时只渲染可见行；单帧内无整表 `clone`（可在 debug 断言/计数）；页面视觉与排序不变。

#### D7 桌面歌词 / 迷你播放器：快照共享与绘制降本

**现状证据**

- `app.rs:5060-5115` `companion_snapshot`：当 `desktop_lyrics` 开启，`5072-5073` 每次逻辑/绘制周期 `self.lyrics.clone().unwrap_or_default()` 深拷贝整份歌词。
- `ui/companion.rs:223-237` `sync`：接收快照后 `236` 又 `*slot = Some(snapshot.clone())` 再深拷贝一次。
- `ui/companion.rs:878` `render_lyrics` 从互斥锁读出 `slot.clone()`（再深拷贝一次）；`1281` `render_mini` 同样 clone（若同时开歌词，迷你窗也拷贝整份歌词）。
- `291/328/365` 的 `self.snapshot.clone()` 是 `Arc<Mutex<...>>` 克隆，本身不深拷贝，可保留。
- `1173-1175`：桌面歌词 `if snapshot.playing { ctx.request_repaint_after(16ms) }`；`1558-1560` 迷你窗 33ms。
- `641-...` `paint_outlined_line`：当 outline 非透明时每帧 `layout_no_wrap(text.to_owned(), ...)` 生成描边 galley，并画 8 个偏移副本 + 主文字 + 进度文本；`render_lyrics` 主行与翻译/下一行都调用它。

**改动步骤**

1. **歌词共享**：`CompanionSnapshot.lyrics` 类型改为 `Arc<LyricsSheet>`（或 `Arc<[(f64,String)]>`）；`companion_snapshot` 只 clone Arc，不再深拷贝。
2. **快照不可变共享**：把共享槽改为 `Arc<Mutex<Arc<CompanionSnapshot>>>`（或 `Arc<RwLock<Arc<...>>>`）：
   - `sync` 用 `signature`（排除仅 position 变化的部分）判断内容是否变化：只有歌曲、播放/暂停、收藏、音量、歌词、主题、字号、透明度、锁定等变化时才替换 `Arc<CompanionSnapshot>`；
   - 连续变化的 `position` 单独放在 `AtomicU64`（毫秒）或 `Arc<AtomicU64>`，渲染时读取，不再为了更新进度复制整份快照。
   - `render_lyrics` / `render_mini` 仅 `Arc::clone` 取出快照（O(1)），锁持有时间极短。
3. **重绘条件精细化**：
   - 播放中仅当"活跃歌词行进度在 (0,1) 内"或"当前曲即将在 200ms 内切换行"需要 16ms；前奏/间奏/无歌词/当前行已唱完时可降到 100–250ms 甚至只在下一次行切换时间点用 `request_repaint_after` 定时（egui 支持 `request_repaint_after` 到下一次行时间，精度足够）。
   - 若仍希望全程 60fps 卡拉 OK 填充，至少保持 16ms 但每帧成本降到只画当前行进度（见第 4 点）。迷你播放器进度条改 250ms 重绘；拖动时再提高。
4. **缓存文字 galley**：
   - 在视图状态（`ViewportMemory` 或 `ctx.data`）缓存主行/下一行/描边/填充文本的 `Arc<Galley>`，键：`(line_text, font_size, color/outline_color, wrap_width 或 max_width)`；文本、字号、颜色不变时不每帧 `layout_no_wrap`。
   - 8 方向描边可改为 4 方向（上下左右 + 加粗效果）或缓存 8 份偏移位置绘制但复用同一 galley（当前已复用同一 `stroke_galley`，主要成本是重新 layout 与 8 份文本三角化；缓存后仍会 tessellate 8 份，可评估 4 份+轻微阴影，截图对比可读性）。
   - 只在 `outline.a() > 0` 时画描边（已有条件）；锁定态可省去非活跃行。
5. **`CompanionSnapshot` 字段**：`lyrics_opacity/font_size/played_color/...` 变化频率低，保留在快照里；`volume`、`favorite`、`shuffle/repeat` 变化才换 Arc。

**验收**

- 播放中 `render_lyrics` 的 `lyrics` 深拷贝次数 = 0（可用计数/`Arc::strong_count` 或临时日志验证）；桌面歌词 60fps 时 CPU 明显下降；暂停/无歌词时窗口零重绘；进度填充仍逐帧连续（截帧验证）。
- 未播放时不做 16ms 请求。

#### D8 非播放页重绘降频（可选）

- `app.rs:6061-6075` 在 `self.playing` 时请求 100ms 整窗重绘，用于直播进度条/时间。当前 10Hz 对小列表可接受，但大专辑/搜索/设置页也有成本。可在 D6 缓存完成后实测：
  - 若 CPU 仍明显，把静态页面请求间隔放宽到 200–250ms（进度条每 4–5 帧一次变化，观感可接受），或仅当播放条/迷你条可见且当前页需要进度显示时保持 100ms。
  - 不要在 `logic()` 中每次无条件 `request_repaint`；维持 `dirty || playing || ...` 的现有条件。
- 本项作为权衡项，先测后调。

#### 桌面端构建优化（低优先级）

- `base/app/Cargo.toml` 当前只有 `[profile.dev]` 配置；可添加：
  ```toml
  [profile.release]
  lto = "thin"
  codegen-units = 1
  ```
  以降低 egui 布局/tessellation 与排序等 CPU 热点成本（编译时间会增加）；CI 的 `cargo test --locked` 不受影响。
- `main.rs:117-120` 使用 `NativeOptions::default()`，eframe 0.37 默认 `multisampling: 0`（已是最省）。不要随意开 MSAA。是否启用 vsync 由 eframe/glow 平台默认决定，用 PresentMon 观察实际呈现节拍；若发现 16ms 定时打拍抖动，D2 的 `request_repaint()` 连续刷新即解决。

---

## 3. Android 端（Kotlin + Jetpack Compose + Media3）

### 3.1 问题清单

| ID | 级别 | 位置 | 原因 | 代码验证 | 修复方向 |
|---|---|---|---|---|---|
| A10 | P0 | `app/build.gradle.kts:30-41`；`package.ps1`；`README.md` | 分发的 APK 是 debug 构建；release 也未开 R8，无 Baseline Profile / Macrobenchmark，实测基准不真实 | 已验证 | 建 `benchmark`/profile 构建类型、R8 release、Baseline Profile、Macrobenchmark |
| A1 | P0 | `LiltViewModel.kt:354-364,419-445`；`HomeScreen.kt:112,240-293,516-529`；`LibraryScreens.kt:144-167`；`SettingsScreen.kt:184`；`PlayerScreen.kt:155`；`LibraryDetailScreens.kt:63,147` | `PlayerUiState` 每 500ms 含新 `positionMs` 发射新实例，顶层收集的页面整页 2Hz 重组；列表/设置因此反复做重活 | 已验证 | 拆分位置流与曲目/播放状态流，或页面只收集派生字段/窄流 |
| A2 | P0 | `LibraryScreens.kt:200-217,462-477`；`HomeScreen.kt:516-529` | `LibraryBrowser` 每次重组做全曲库 `SimpleDateFormat` 标签循环（未 remember）；`ordered.indexOfFirst`/stale set 每次重组 O(n) | 已验证 | 用 `remember` 缓存标签与索引，改收 `currentMediaId`；预建 ID 集合 |
| A3 | P0 | `SettingsScreen.kt:163-199,311-330,1069-1073,1258,1315` | 顶层一次收集 40+ Flow；`playerState` 仅用于一个按钮却导致 2Hz 全页重组；整页 `verticalScroll`，滑块拖动触发整页重组 | 已验证 | 移除 `playerState` 顶层收集；按卡片拆分状态收集；改 `LazyColumn` 并按 key 组织 |
| A4 | P0 | `PlayerArt.kt:53,293-311,395-413`；`PlayerScreen.kt:214,482`；`LyricsPlayerScreen.kt:171-175` | `snapshot()` 每次 `copyOf()`；`rememberLowBandEnergy` 暂停仍 20Hz 轮询且 `max(0, smooth*0.86)` 无限逼近 0 持续发新值；每个播放页另起一份 `SpectrumVisualizer` 轮询 | 已验证 | 共享 20Hz 频谱采样器（仅在播放+开关打开时运行）；`snapshot()` 返回不可变引用不拷贝；暂停衰减到阈值后停止；bars 改绘制阶段读取 |
| A5 | P0 | `PlayerScreen.kt:155,204-206,214-223,382-490` | 顶层读取整个 `state`（2Hz 全屏重组）；`songs.firstOrNull` 每次重组 O(n)；`state.positionMs` 驱动 `rememberPlayhead` 重启 | 已验证 | 对齐 `LyricsPlayerScreen` 的 `derivedStateOf`+`rememberPlayhead(playerState)` 模式；`songsById` 查当前曲 |
| A6 | P1 | `LockScreenViewModel.kt:103-130`；`LockScreenActivity.kt:64-84`；`LockScreenScreen.kt:108-123,199,370-479,640-653` | 锁屏 250ms 发布含新 `positionMs` 的整状态 → 4Hz 整屏重组；`now` 1Hz 在顶层导致整屏重组；`UnlockHint` 无限过渡在组合期读 alpha → 60fps 重组 | 已验证 | 锁屏状态去位置化 + `Playhead`；时钟拆子组件；`unlockPulseAlpha` 改 `graphicsLayer`/draw 阶段读取 |
| A7 | P1 | `Motion.kt:74-125`；`Components.kt:431-470,1225-1281,300-339,1391-1436` | `Modifier.composed` 按压缩放每个可点行创建隐藏组合/协程；`SongRow` 每行带 `Crossfade` 封面、`FavoriteButton` 的 `LaunchedEffect`/动画；`LoadingSkeleton` 无限过渡在组合期读值 | 已验证 | `Modifier.Node` 做按压缩放；列表行轻量封面/收藏；骨架屏改绘制阶段 |
| A8 | P1 | `LyricsPlayerScreen.kt:470-618`；`LyricsScreen.kt:76-77,122-258` | 歌词每项 4 个动画状态 + `graphicsLayer` + `clip`；编辑器每键同步 `parseLrc` 并重组整页预览 | 已验证 | 仅活跃/邻行动画、加 key；编辑器拆分局部状态 + 防抖解析 |
| A9 | P2 | `Theme.kt:121-128`；`ThemePacks.kt:151-190`；`ThemeBackground.kt:32-34,62` | 自定义壁纸在主线程解码两次（Theme 与 ThemeBackground 各一次）、`customColorScheme` 每次重组做 56×56 取色 | 已验证 | 单次异步解码 + 缓存 `ImageBitmap`/`ColorScheme`，CompositionLocal 共享 |

### 3.2 详细方案

#### A1 拆分 `PlayerUiState` 与位置流（Android 最高收益）

**现状证据**

- `LiltViewModel.kt:76+` `PlayerUiState` 包含 `positionMs`；`419-445` `publish(player)` 每次创建 `PlayerUiState(positionMs = player.currentPosition...)`；`354-364` 播放中每 500ms 调 `publish(it)`；其它操作（如 `playQueueIndex`、`moveCurrentQueueItem`）也会主动 `publish`。
- 顶层收集 `vm.player` 的屏幕：
  - `HomeScreen.kt:112`，并把 `player` 传给 `LibraryBrowser`/`FolderBrowser`/`MiniPlayer`（`240-293,369-433`）；
  - `LibraryScreens.kt:144-167` `LibraryBrowser` 参数本身就是 `player: PlayerUiState`；
  - `LibraryDetailScreens.kt:63,147`；
  - `SettingsScreen.kt:184`（仅 `1069-1073` 用 `mediaId` 决定锁屏预览按钮）；
  - `PlayerScreen.kt:155`（用 `rememberPlayhead` 本意是避免位置驱动重组，但父级仍读取整个 `state`）；
  - 其它 `PlaylistScreen.kt`、`QueueDetailScreen.kt`、`SearchScreen.kt` 等通过导航参数接收 `player`；`MiniPlayer` 也接收整状态。
- Compose 的 `StateFlow` 只有在 `equals` 不等时才发射，而每次新 `PlayerUiState` 因 `positionMs` 不同必定发射。

**改动步骤**

1. 在 ViewModel 拆分数据模型（保留 `PlayerUiState` 兼容旧测试或逐步迁移）：
   ```kotlin
   data class PlayerTrackInfo(
       val mediaId: Long = -1,
       val title: String = "",
       val artist: String = "",
       val album: String = "",
       val albumId: Long = -1,
       val artworkUri: Uri? = null,
       val durationMs: Long = 0,
   )
   data class PlayerTransportInfo(
       val isPlaying: Boolean = false,
       val shuffle: Boolean = false,
       val repeatMode: Int = Player.REPEAT_MODE_OFF,
       val hasNext: Boolean = false,
       val hasPrevious: Boolean = false,
       val itemCount: Int = 0,
       val index: Int = 0,
       val queueIds: List<Long> = emptyList(),
   )
   ```
   - `trackInfo: StateFlow<PlayerTrackInfo>`、`transportInfo: StateFlow<PlayerTransportInfo>`、`positionMs: StateFlow<Long>`（500ms 发布一次；或保留 `samplePositionMs` 为 `StateFlow<Long>`）。
   - `publish(player)` 只在 `trackInfo`/`transportInfo` 各自值确实变化时赋值（`_track.update { if (it == next) it else next }`），位置写入 `_positionMs.value = player.currentPosition.coerceAtLeast(0)`；`queueIds` 仅在 `queueIdsDirty` 时重建（现有逻辑保留）。
2. 兼容性：现有 `player` 可暂时保留为 `combine(trackInfo, transportInfo) { ... }` 供尚未迁移的测试使用，但**页面不得再收集带位置更新的 `player`**；或者把 `positionMs` 从 `LiltViewModel` 的 `_player` 中移除（推荐彻底方案）。需要更新读 `state.positionMs` 的少量调用点：
   - `PlayerScreen.kt:221`（改用 `rememberPlayhead(playerState, positionState)` 或 `rememberPlayhead(vm.player, vm.positionMs)`）；
   - `PlayerScreen.kt:258` 书签位置改为点击时取 `vm.currentPosition()`（新增方法返回 `controller?.currentPosition`）；
   - `Components.kt:935` `MiniPlayer` 的 `positionMs`；
   - `LockScreen` 单独处理（见 A6）。
3. 窄流/派生流：
   - `val currentMediaId: StateFlow<Long> = trackInfo.map { it.mediaId }.distinctUntilChanged().stateIn(viewModelScope, SharingStarted.Eagerly, -1L)`（或在 ViewModel 里用 `_currentMediaId` 直接更新）；
   - 列表页（Home/Library/Detail/Playlist/Queue/Search）只接收 `currentMediaId: Long` 与需要的 `isPlaying`；`SongRow(isCurrent = ...)` 不再随位置变化。
   - `SettingsScreen` 需要"是否有曲目"时用 `derivedStateOf { vm.trackInfo.value.mediaId > 0L }` 或直接 `val hasTrack by produceState...` 不读取位置。
4. `Playhead`：增加能接收"曲目/传输流 + 位置流"的重载，例如：
   ```kotlin
   @Composable
   fun rememberPlayhead(
       track: State<PlayerTrackInfo>,
       transport: State<PlayerTransportInfo>,
       position: State<Long>,
   ): Playhead
   ```
   在 `LaunchedEffect` 内用 `snapshotFlow { PlayheadSample(position.value, transport.value.isPlaying, track.value.durationMs) }`，位置每 500ms 或事件变化时 snap 一次，其余由 `withFrameNanos` 外推。现有 `rememberPlayhead(State<PlayerUiState>)` 可保留用于测试或过渡。
5. 验证：用 Layout Inspector 的 recomposition counts 或给关键 Composable 临时加 `SideEffect` 计数：播放中停留 Home/Settings/LibraryDetail/Playlist 页面，每秒重组次数应为 0（除非有新扫描/设置改变）；PlayerScreen 仅在切歌/播放暂停/时长变化时重组。

#### A2 `LibraryBrowser` / `FolderBrowser` 缓存与去全表扫描

**现状证据**

- `LibraryScreens.kt:200-217`：
  ```kotlin
  val recentLabels = mutableMapOf<Long, String>()
  for (song in recent) {
      val date = ... SimpleDateFormat("MMM d, yyyy", Locale.getDefault()).format(Date(song.dateAdded * 1000))
      recentLabels[song.mediaId] = ...
  }
  val playLabels = mutableMapOf<Long, String>()
  for (song in mostPlayed) { ... }
  ```
  没有 `remember`，每次 `LibraryBrowser` 重组都执行；`recent` 是整个曲库按添加时间排序（可达数千首），每首新建 `SimpleDateFormat`。由于 A1 的 2Hz 发射 + 选中态/筛选变化，这段在主线程反复运行。
- `462-471`：`selected = remember(selection.ids, ordered) { ordered.filter... }`；`LaunchedEffect(ordered, selection.ids) { val stale = selection.ids - ordered.map{...}.toSet() }` 每次 `ordered` 或选择变化重建全集 Set。
- `477`：`val currentIndex = ordered.indexOfFirst { it.mediaId == player.mediaId }` 每次重组线性扫描；`HomeScreen.kt:529,646-660` FolderBrowser 同样每次重组 `indexOfFirst` 且列表项捕获 `orderedSongs.indexOf(song)`（点击时才计算，可接受）。
- `176-199` 的 `remember(songs)` 分组/排序正确，但 `songs` 为全库列表；不需要每帧重算。注意 `LibraryBrowser` 传参 `player: PlayerUiState` 让它无法跳过重组（A1 会改传 `currentMediaId`）。

**改动步骤**

1. 参数收窄：`LibraryBrowser` 改为接收 `currentMediaId: Long`（以及确实需要的 `isPlaying`），`SongListSection`、`AlbumLibraryList`、`ArtistLibraryList`、`HistorySection` 等同步收窄；`FolderBrowser` 传 `currentMediaId`。
2. 缓存标签：
   - 使用 `val dateFormatter = remember { SimpleDateFormat("MMM d, yyyy", Locale.getDefault()) }`；
   - `val recentLabels = remember(recent, language) { ... }`（`recent` 本身已 `remember(songs)`，未变化时跳过）；或更省：仅在 `recent` 展示时按索引懒生成（用 `derivedStateOf`/`remember` 映射）；`playLabels = remember(mostPlayed, states, language)`。
   - 文案 `t("Added $date", ...)` 依赖语言；把 `language` 作为 `remember` key（若 `t()` 内部读 CompositionLocal，读取发生在构建 map 时，CompositionLocal 变化会使调用处重组，记得包含当前语言值）。
3. 预计算派生集合：
   ```kotlin
   val orderedIds = remember(ordered) { ordered.map { it.mediaId }.toSet() }
   val currentIndex = remember(ordered, currentMediaId) { ordered.indexOfFirst { it.mediaId == currentMediaId } }
   ```
   `LaunchedEffect(ordered, selection.ids)` 用 `orderedIds` 做差集；`SharedSelection` 的 selected 列表可用 `remember(ordered, selection.ids)`。
4. `FolderBrowser`：`currentSongIdx` 用 `remember(orderedSongs, currentId)`；`beforeTracksTitle` 只在 folders 数量变化时计算（浅算即可）。
5. `HomeScreen` 顶层只按需收集：`songs`、`favorites`、`playlists`、`listenDays` 变化频率低保留；`player` 改 `currentMediaId`（通过 A1 的窄流）；避免顶层读 `scan` 状态驱动整页在无变化时重组（`ScanState` 通常只在扫描变化时更新，可留）。
6. 列表项回调用 `remember`/lambda 稳定化（配合 Compose 强跳过；`SongRow` 参数中的 lambda 可保持），必要时在 `LibraryBrowser` 用 `remember` 包 `onSongAction` 等回调。

**验收**：2000 首合成库、播放中停留 Library/Favorites/Recent/Leaderboard/History/Bookmarks 每个 section；Layout Inspector 重组计数 < 1/s；滚动帧率稳定；标签文案在切换语言后正确更新。

#### A3 `SettingsScreen`：拆状态作用域与列表化

**现状证据**

- `SettingsScreen.kt:154-199` 在同一个 Composable 顶部连续 `collectAsStateWithLifecycle()` 约 40 个 Flow（theme、accent、language、themePack、各种开关、AI 配置、lyrics 滑块、playerState 等）。
- `184` `val playerState by vm.player.collectAsStateWithLifecycle()`，但仅 `1069-1073` 用于判断锁屏预览按钮启用/提示；每次位置采样让整个设置页重组。
- `311-330` `Column(...verticalScroll(settingsScroll))` 一次性组合当前分类所有卡片；拖动字号/透明度滑块（`LyricsDisplaySlider` at 1258、`FadeSlider` 1315）时每一次 onValueChange 更新设置 Flow，整个 `SettingsScreen` 重组（40+ Flow 的读取处全部重新执行，当前分类所有控件全部重跑组合）。
- `AboutScreen` 也有独立 verticalScroll；`1516` 等。

**改动步骤**

1. 移除顶层 `playerState`：
   - 在需要预览按钮的局部位置使用窄状态：`val hasTrack by remember { derivedStateOf { vm.player.value.mediaId > 0L } }`（只对 `mediaId` 敏感；`derivedStateOf` 在上游 State 变化但结果相等时不通知）。更彻底：使用 A1 的 `currentMediaId` 流并 `collectAsStateWithLifecycle()` 后在局部 `mediaId > 0`。
2. 拆分组合作用域：
   - 把每个分类（`General`/`Library`/`Playback`/`Lyrics`/`Data`/`Home` 等）或每张 `SettingCard` 抽成独立 `@Composable`，只在真正使用某 Flow 的子组件里收集；
   - 滑块（`LyricsDisplaySlider`、`FadeSlider` 等）内部保持本地 `draft` 状态，拖动中仅更新本地/小型预览，`onValueChangeFinished` 或防抖 50–100ms 再提交 ViewModel；若需要实时生效，只让包含滑块与预览的子组件读取对应 Flow，不牵动整页；
   - `ChoicePill`、`SettingSwitch` 等保持 skippable（注意参数用稳定 Boolean/String/lambda）。
3. 列表化：
   - 各分类内容较多（Lyrics/Playback/Data 等）时用 `LazyColumn` 包 `items(key = ...)` / `item {}`，把 `rememberScrollState` 从 `Column.verticalScroll` 迁移到 `LazyColumn`（注意现有 `settingsScroll` 变量仅用于保存滚动位置，`rememberLazyListState` 替代）。这样初始打开只组合可见设置项，也减少打开设置页的掉帧。
   - 若保持 `verticalScroll` 以最小化改动，至少完成第 1、2 步；`LazyColumn` 作为第二步。
4. `AboutScreen`（1508+）同样只保留 `update` 状态，检查其他顶部收集；`vm.songs/allSongs` 在设置页若仅用于数量展示，用 `derivedStateOf { size }` 或只在对应卡片内收集。

**验收**：播放中打开设置页不再 2Hz 重组；拖动字号/透明度/淡入淡出滑块时只重组滑块区域（Layout Inspector）；长设置页首次打开无长帧（JankStats/Macrobenchmark 验证）；所有保存/恢复与预览行为不变。

#### A4 频谱与低音能量：暂停不轮询、共享采样、零拷贝

**现状证据**

- `Playback/AudioSpectrum.kt:47-53`：`update()` 在音频线程里 `bars = next.copyOf()`（40Hz 一次，可保留），但 `snapshot()` 每次调用又 `bars.copyOf()`（返回新数组）。
- `PlayerArt.kt:300-311` `SpectrumVisualizer`：`produceState` 每 50ms 当 `currentPlaying` 时 `AudioSpectrum.snapshot()` 拷贝数组、平滑、`value = smooth.copyOf()`（第二次拷贝）；且 `val bars by ...` 在组合阶段读取，导致 `SpectrumVisualizer` 每 50ms 重组一次（尽管 Canvas 可能只重画自身）。
- `PlayerArt.kt:395-413` `rememberLowBandEnergy`：`while (isActive)` 无论播放与否都每 50ms `AudioSpectrum.snapshot()`；暂停时 `target=0f`，`smooth = max(0f, smooth * 0.86f)` 永远大于 0（浮点渐近），`value = smooth` 每 50ms 变化，持续触发读取它绘制层/状态更新，页面永远不能 idle。
- `PlayerScreen.kt:214` 和 `LyricsPlayerScreen.kt:171` 各自又创建一份 `rememberLowBandEnergy`，播放器与歌词页过渡/同时存活时可能有双份轮询。
- 两个页面也各自在 `SpectrumVisualizer` 内创建一份轮询（但同一屏幕同时有 `SpectrumVisualizer` 与低音能量两个 20Hz 轮询）。
- `AudioSpectrum` 读取是 `@Volatile bars: FloatArray`；`update` 每次赋值新不可变数组，所以 UI 侧其实可以安全读取引用而不必 `copyOf()`。

**改动步骤**

1. **零拷贝读取**：
   ```kotlin
   // AudioSpectrum
   fun current(): FloatArray = bars // 数组在 update 时整体替换，UI 只读不修改
   ```
   保留 `snapshot()` 兼容测试/旧调用（内部仍可返回引用，标注不可修改）；检查所有调用点（搜索 `AudioSpectrum.snapshot` / `AudioSpectrum.`）确保无人修改返回数组。
2. **共享 20Hz 采样器**：
   - 新增 `@Composable fun rememberSpectrumState(playing: Boolean, enabled: Boolean): SpectrumState`，返回：
     - `bars: State<FloatArray>`（平滑后的 16 频段；不修改传入数组）
     - `lowEnergy: State<Float>`（前三段平滑能量）
   - 内部只在 `playing && enabled` 时启动 `LaunchedEffect` 轮询（每 50ms 读取 `AudioSpectrum.current()` 并更新两个 `MutableState`），**暂停时**：
     - 继续做不超过 300–400ms 的衰减，当 `lowEnergy < 0.001f` 且 bars 峰值低于阈值时直接 `snap` 到 0 并 `break`/等待 `playing` 重新变 true 再启动；
     - `bars` 暂停时按现有语义“冻结”（当前 `SpectrumVisualizer` 已只在 playing 更新）或保持最后一帧，不再每 50ms 分配/赋值；
   - `PlayerScreen`/`LyricsPlayerScreen` 各自在顶层调用一次，把返回的 `SpectrumState` 传给 `ImmersiveBackdrop`、`ArtworkStage`、`SpectrumVisualizer`，删除 `rememberLowBandEnergy` 与 `SpectrumVisualizer` 内部各自的轮询。
3. **绘制阶段读取 bars**：
   - `SpectrumVisualizer(bars: State<FloatArray>, ...)` 不要在组合体中 `val bars by ...`；把 `Canvas` 内容写成 lambda 内读取 `val values = bars.value`（`Canvas` 的 `onDraw` lambda 读取 snapshot state 只会触发绘制阶段失效，不重组），并用 `size`/`dp` 预计算常量减少每帧分配；
   - 颜色列表/笔刷在 `remember(colors, pack)` 中创建（`Brush.verticalGradient` 只在颜色变化时重建），不要每次重组新建。
4. **兼容 `ImmersiveBackdrop`/`ArtworkStage`**：两者已把 `energy: State<Float>` 在 `graphicsLayer`/`drawBehind` 中读取（设计正确，保持不变）；接入新的 `lowEnergy` 即可。
5. **音频线程**：`SpectrumAudioProcessor.queueInput` 不做额外分配；`AudioSpectrum.update` 可以继续在音频线程做 `next.copyOf()`（40Hz，很小），或使用双缓冲/对象池避免 GC 压力；若保留 `copyOf()`，确保 UI 不会跨线程修改数组（只读引用）。

**验收**：暂停播放页/歌词页 5 秒内 `rememberSpectrumState` 不再产生 20Hz 状态写入（可在 debug 计数）；`dumpsys gfxinfo` / Perfetto 与 Macrobenchmark 显示暂停页面零帧；播放中视觉条与低音光晕不变；CPU/电量下降。注意：`AudioSpectrum` 没有新的权限/线程问题。

#### A5 `PlayerScreen` 窄状态与 `Playhead`

**现状证据**

- `PlayerScreen.kt:155` `val state by vm.player.collectAsStateWithLifecycle()`；后续无处不读 `state`（标题、封面、标志、进度）。
- `204` `val current = songs.firstOrNull { it.mediaId == state.mediaId }` 每次重组 O(n)；`206` 已经建了 `songsById` 却仍用 firstOrNull。
- `214-218` `rememberLowBandEnergy`；`221` `rememberPlayhead(state.positionMs, state.isPlaying, state.durationMs)` 虽用了 `Playhead`，但由于 `state` 每 500ms 变化（`positionMs`），父 Composable 仍重组并把新的 `positionMs` 传进去，`LaunchedEffect(positionMs,...)` 也每 500ms 重启。
- 对照 `LyricsPlayerScreen.kt:114-141` 已有良好范例：持有 `State<PlayerUiState>`、`rememberPlayhead(playerState)`、用 `derivedStateOf { HeaderTrack(...) }`、`PlaybackFlags`、`durationMs` 拆窄。

**改动步骤**

1. 引入 `vm.trackInfo`/`vm.transportInfo`/`vm.positionMs`（A1）后：
   - `val track by vm.trackInfo.collectAsStateWithLifecycle()`（只随切歌/时长变化重组）；
   - `val transport by vm.transportInfo.collectAsStateWithLifecycle()`（只随播放/暂停/模式变化重组）；
   - `val position by vm.positionMs.collectAsStateWithLifecycle()` 或直接用 `State` 传给 `rememberPlayhead`（确保 `position` 值只在 `Playhead` 内部 `snapshotFlow` 读取，不在 `PlayerScreen` 组合体读取）；
   - 或者，如果 A1 暂未落地，先照 `LyricsPlayerScreen` 的写法使用 `State<PlayerUiState>` + `derivedStateOf` + `rememberPlayhead(playerState)`（接收 State 的 overload），至少消除当前 `state.positionMs` 在组合阶段的读取。
2. `val current = remember(songs, track.mediaId) { songsById[track.mediaId] }`；`songsById` 用 `remember(songs) { songs.associateBy { it.mediaId } }`（已有，直接用）。
3. 将 `state.positionMs` 的其它使用（`258` 书签菜单 `bookmarkPosition = state.positionMs`）改为点击时 `vm.currentPositionMs()`（直接取 controller 当前值）；`state.durationMs` 改 `track.durationMs`。
4. `SpectrumVisualizer` 接入 A4 的 `rememberSpectrumState`；`showSpectrum = visualizer && track.mediaId > 0`。
5. 审计 `AnimatedContent` / `rememberCoverColors` 等子组合只在目标值变化时运行；检查 `AnimatedContent(targetState = track.title to track.artist)` 与封面 `targetState = track.albumId`（现有逻辑保留，避免把位置放进 targetState）。
6. 与 `LyricsPlayerScreen` 的 `HeaderTrack`/`PlaybackFlags` 去重：可把小数据类抽到 `ui/PlayerStateNarrowing.kt` 共用。

**验收**：播放中停留 PlayerScreen，2 秒窗口内重组次数仅来自实际状态变化（不出现 4 次/2 秒的周期重组）；进度条与歌词仍逐帧平滑（`Playhead` 外推）；拖动 seek 时立刻对齐。

#### A6 锁屏页面：去 4Hz 整屏重组与无限动画

**现状证据**

- `LockScreenViewModel.kt:103-108`：`while (isActive) { controller?.let { if (it.isPlaying) publish(it) }; delay(250) }`；`publish`（111-130）每次写入新 `LockScreenState`（含 `positionMs`）。
- `LockScreenActivity.kt:64-84` `val state by vm.state.collectAsStateWithLifecycle()`，把 `state` 传给 `LockScreenScreen`，因此每 250ms 整个锁屏界面重组（即使 `Playhead` 在内部做逐帧外推）。
- `LockScreenScreen.kt:108-113`：`val now by produceState(initialValue = LocalDateTime.now()) { while(true) { value = LocalDateTime.now(); delay(1000) } }` 在 `LockScreenScreen` 顶层读取，每秒重组整屏一次。
- `LockScreenScreen.kt:641-653` `unlockPulseAlpha()`：`rememberInfiniteTransition().animateFloat` 的 `alpha` 在组合体读取（`val alpha = if (reduceMotion) 0.85f else unlockPulseAlpha()`，随后用于 3 个 `Icon` 的 tint alpha），动画持续时每秒约 60 次重组 `UnlockHint`。
- `LockScreenScreen.kt:199` 用 `rememberPlayhead(state.positionMs, ...)`，状态拆分后可以只依赖窄流。

**改动步骤**

1. 拆分 `LockScreenState` 的位置：新增 `private val _positionMs = MutableStateFlow(0L)` / `val positionMs: StateFlow<Long>`；`LockScreenState` 去掉或不再更新 `positionMs`（保留字段兼容测试的话在 `publish` 中仅在非位置变化时更新 state）；`LockScreenViewModel` 轮询可延到 500ms（`Playhead` 外推），并只在 `_track`/`_flags` 变化时更新 `_state`。
2. `LockScreenActivity` 收集 `state` + `positionMs`；`LockScreenScreen` 接收 `positionMs: State<Long>` 并传给 `rememberPlayhead`；`LockScreenProgress` 也接收 `playhead` 即可。
3. 拆分时钟：新增 `@Composable LockScreenClock(language: String)` 内部 `produceState` 每秒更新并显示日期/时间；`LockScreenScreen` 不再读 `now`，避免整屏 1Hz 重组（或只让 Clock 子树 1Hz 重组）。
4. `UnlockHint`：
   ```kotlin
   val pulse = rememberInfiniteTransition(label = "unlock")
       .animateFloat(0.4f, 1f, infiniteRepeatable(tween(1200, ...), RepeatMode.Reverse), label = "unlock-alpha")
   // 在 graphicsLayer 或 drawBehind 中读 pulse.value，不在组合体解包
   Row(modifier = Modifier.graphicsLayer { alpha = if (reduceMotion) 0.85f else pulse.value }) { ... }
   ```
   或保留 `UnlockHint` 内部组合，只读 `alpha` 于 `Icon` 的 `modifier.graphicsLayer { alpha = ... }`；`reduceMotion` 时直接常量。这样动画只失效 layer，不重组。
5. 检查 `LockScreenLyrics` 的 `AnimatedContent(targetState = focus)`（370-479）：当活跃行变化才触发过渡；拆状态后只有 `active` 变化会重组；`document` 是 `remember(lyrics?.text)` 已稳定。`Text` 颜色列表可缓存。

**验收**：播放中锁屏页不再 4Hz 整屏重组；时钟只更新自身；空闲锁屏（无歌词滚动）帧数仅来自 `UnlockHint` 的轻量 layer 更新（不会重组）；karaoke 填充与进度条仍逐帧流畅；上滑手势 `contentOffset` 保持 1:1 跟手（现有 `snap()` 设计保留）。

#### A7 交互/列表行：替换 `Modifier.composed`、轻量行组件

**现状证据**

- `Motion.kt:74-89` `Modifier.pressScale` 使用 `Modifier.composed { val pressed by interactionSource.collectIsPressedAsState(); animateFloatAsState(...); graphicsLayer { ... } }`；`liltClickable`（100-125）在每个可点元素上调用；官方明确不推荐 `composed`（每实例创建隐藏 composition，且组合期读取按压状态导致重组）。
- `SongRow`（`Components.kt:431-470`）对每行使用 `liltClickable`；列表短时可见约 10–15 行。
- `SongRow` 内每行：
  - `AlbumArt`（474）→ `produceState<Bitmap?>(initialValue = artCache.get(albumId))` 仍启动协程检查，外层 `Crossfade`（`Components.kt:300-339`）为每行创建过渡状态；
  - `FavoriteButton`（1225-1281）每行创建 `Animatable`、`LaunchedEffect(favorite)`、`animateColorAsState`、`graphicsLayer`；
  - 右侧 icon buttons 为 Material `IconButton`（正常）。
- `LoadingSkeleton`（1391-1436）无限过渡值 `pulse` 在组合体读取并用于多个 `background(alpha)` → 整个骨架列表每帧重组。
- 另外检查 `LibraryScreens.kt` 的 `FavoriteButton` 使用（Favorites 列表每行同样）。

**改动步骤**

1. **自定义 `Modifier.Node` 实现按压缩放**（示例方向，具体 API 名称按 Compose 版本调整）：
   ```kotlin
   private class PressScaleNode(
       var interactionSource: InteractionSource,
       var pressedScale: Float,
       var enabled: Boolean,
   ) : Modifier.Node() {
       private val scale = Animatable(1f)
       // 使用 coroutineScope 收集 interactionSource.interactions(Press/Release/Cancel)
       // 用 animateTo/snapTo 更新 scale，不需要 composition 重组
       // 通过 ModifierNodeElement.update/equals 保证稳定；挂到 node 的 graphicsLayer 或 draw
   }
   ```
   - 若不想引入自定义 Node 复杂度，可先改为：`@Composable fun Modifier.pressScale(...)` 中 `val pressed by interactionSource.collectIsPressedAsState()` 提到调用方组合作用域并在 `SongRow` 仅给 root 用（仍是组合期状态）；但推荐 Node 方案，或使用 `Modifier.graphicsLayer` + `Animatable` 在 `rememberCoroutineScope` 里 `LaunchedEffect` 只在按压变化时运行；核心原则：**按压只更新 layer transform，不重组整行**。
   - `liltClickable` 的 `clickable` 保留 Material ripple；`haptic != null` 的 `LaunchedEffect(interaction)` 只对状态切换型按钮使用，列表行 `SongRow` 不传 haptic（已如此）。
2. **行内组件轻量化**：
   - `AlbumArt` 增加 `animate: Boolean = false` 的列表用轻量版本：若 `artCache[albumId] != null` 直接 `Image` 绘制，不启动 `produceState` 协程、不用 `Crossfade`；播放页/详情页保留 `Crossfade`。若需要加载，用一个共享的 `ArtworkLoader`（`remember(albumId) { mutableStateOf(cache) }` + 异步加载写入 cache 并 `derivedStateOf`），避免每行协程。
   - `FavoriteButton` 增加 `animatePop: Boolean`（或 `compact` 参数）：列表行仅在点击时 `vm.toggleFavorite` 并更新 `isFavorite`（颜色可由 `animateColorAsState` 保留或直接切换），去掉每行 `LaunchedEffect(favorite)` 的 pop 动画；播放页/迷你条保留 pop。若列表点击反馈仍想要动画，可由 `remember` 的点击状态只在该行触发一次。
   - `DropdownMenu` 保持按需组合（`expanded=false` 时内容不组合，已可接受）。
3. **骨架屏**：
   ```kotlin
   val pulse = rememberInfiniteTransition(...).animateFloat(...)
   Box(Modifier.graphicsLayer { alpha = if (reduceMotion) 0.55f else pulse.value }.background(...))
   ```
   或 `Modifier.drawBehind { val a = pulse.value; drawRect(blockColor.copy(alpha = a)) }`，只在绘制/layer 阶段读值，不重组整个骨架列表；把每行的块颜色缓存。无骨架时不要创建 transition。
4. 验证：长列表快速滚动、按下/松开多行、收藏切换、下拉/弹层；Layout Inspector 显示按压不再触发 `SongRow` 重组；滚动帧时间改善。

#### A8 歌词页与歌词编辑器

**现状证据**

- `LyricsPlayerScreen.kt:470-618` `LyricsLines`：
  - `itemsIndexed(document.lines)` 无 `key`；
  - 每个可见 item 每次都创建 4 个动画状态：`size`、`emphasis`、`lineScale`（spring）、`activeBackground`；并挂 `.graphicsLayer { scaleX = lineScale }`、`.clip(RoundedCornerShape(14.dp))`、`.background(activeBackground)`；
  - 活跃行 `ProgressLyricText` 已在绘制阶段读进度（好），但活跃行切换后旧行的动画还会继续；
  - 当前实现本身非常标注重绘阶段，本项主要降低 item 数量 × 动画/图层开销，不是推倒重来。
- `LyricsScreen.kt:62-77`：`val value = draft ?: stored?.text.orEmpty(); val parsed = remember(value) { parseLrc(value) }`；`OutlinedTextField` 的 `onValueChange = { draft = it }` 每次击键触发整个 `LyricsScreen` 组合与 `parseLrc` 全量解析（长歌词时字符串扫描/正则在主线程）；`122-258` 整页 `Column.verticalScroll` 含预览卡片、说明卡片等全部组合。

**改动步骤**

1. `LyricsLines`：
   - `itemsIndexed(document.lines, key = { index, line -> "${index}:${line.timeMs}" })` 或仅 `index`（歌词文本/时间变化时重播动画可接受）；
   - 只对 `isActive` 行做 `lineScale`/背景动画与 `graphicsLayer`；非活跃行用条件：`val lineScale = if (isActive) animateFloatAsState(...).value else 1f`？注意不能在条件分支调用 composable 而不稳定——更好的写法是把活跃行单独抽取或使用 `graphicsLayer { scaleX = if (isActive) activeScale else 1f }` 并用 `animateFloatAsState` 只在活跃行/前活跃行；或者保留 2 个动画（size/emphasis）并让非活跃行不做 transform clip；实测决定。
   - 去掉每行 `.clip(RoundedCornerShape(14.dp))` 对非活跃行（非活跃行没有背景/缩放，命中裁剪无视觉必要，且避免每项 layer）；保留点击区域 `.clickable`、`padding`。
   - `activeBackground` 仅在活跃行或过渡状态需要，非活跃行用 `Color.Transparent` 直接不画背景；`animateColorAsState` 可保留在活跃行。
   - `LaunchedEffect(active, viewportPx) { listState.animateScrollToItem(...) }`：快速拖动进度条连续跨行时可能频繁启动/取消滚动；可先 `if (listState.firstVisibleItemIndex ...)` 或 debounce 16–50ms；验证快速 seek 不抖动。
2. `LyricsScreen`：
   - 把编辑器拆成 `LyricsEditorScreen(stored, mediaId, onBack, ...)`，`draft` 只在编辑器子 Composable 内维护，并在保存时提交；预览/统计使用防抖解析：
     ```kotlin
     val parsed by produceState(initialValue = parseLrc(value), value) {
         if (value.isBlank()) { this.value = LrcDocument.empty; return@produceState }
         delay(120) // 合并连续击键
         this.value = withContext(Dispatchers.Default) { parseLrc(value) }
     }
     ```
     `parseLrc` 是纯函数可放 `Dispatchers.Default`；保存按钮仍可在点击时用当前文本直接保存（或读最新解析）。
   - 若需要，将预览卡片与说明卡片用 `LazyColumn`/`remember` 分块，避免 `value` 每次击键重组整页（尤其预览只展示前 2–3 行）。`OutlinedTextField` 本身是受控组件，输入时只重建编辑器子树即可。
3. 验收：大歌词（500+ 行）下自动滚动流畅；快速拖动进度条时歌词页不卡；在编辑器连续输入 100 字符无输入延迟/掉帧；保存/偏移/导入逻辑不变。

#### A9 自定义壁纸加载与主题派生（P2）

**现状证据**

- `LiltTheme`（`Theme.kt:121-128`）：`customBitmap = remember(customWallpaper) { BitmapFactory.decodeFile(it) }` 在主线程解码；`colorScheme = customColorScheme(customBitmap)` 每次 `LiltTheme` 重组都执行（`ThemePacks.kt:126-128` → `dominantAccent` `151-190` 会创建 56×56 缩放 Bitmap 并逐像素统计）。
- `LiltThemeBackground`（`ThemeBackground.kt:28-59`）又 `remember(wallpaper) { BitmapFactory.decodeFile(it) }` 再解码一次同一文件（两份全尺寸 Bitmap 内存），并在每次组合 `bitmap.asImageBitmap()`（每次调用会新包装 Bitmap；虽然轻微，但应缓存）。
- 这会造成切到 Custom 主题/冷启动时主线程 I/O + 解码 + 像素扫描的同步尖刺。

**改动步骤**

1. 创建 `WallpaperAssets(bitmap: ImageBitmap, colors: ColorScheme)` 加载器：
   - `produceState<WallpaperAssets?>(initialValue = null, customWallpaper)` 中 `withContext(Dispatchers.IO)` 解码（必要时采样/缩放，参照保存逻辑），在后台计算 `dominantAccent` 与 `ColorScheme`；`ImageBitmap` 缓存；同一路径结果缓存（`LruCache` 或 ViewModel）。
   - `LiltTheme` 消费该资产并把 `WallpaperAssets` 通过 `CompositionLocal` 提供给 `LiltThemeBackground`，背景不再二次解码/包装。
   - 初始为 null 时用当前背景色，不阻塞首帧；切换主题非 Custom 时不加载壁纸。
2. `LiltTheme` 的 `colorScheme` 用 `remember(pack, chosen, accent, wallpaperAssets)`；`packDensityScale` 用 `remember(pack)`。
3. 验证：选 Custom 主题/换壁纸时首帧无长任务；Perfetto 主线程无 `BitmapFactory.decodeFile` 与像素循环；视觉不变。

#### A10 构建配置、Baseline Profile 与 Macrobenchmark（影响实际体感）

**现状证据**

- `base/app/android/app/build.gradle.kts:30-41`：`release` 的 `isMinifyEnabled = false`，且仍用开发签名 `keystore/lilt-debug.keystore`；`debug` 同样用开发密钥。
- `package.ps1` / `package.sh` 的 `apk` 目标运行 `assembleDebug`；`README.md` 也指导把 `Lilt-<version>-debug.apk` 拷到手机侧载。**debug 构建对 Compose 的帧率影响是系统性的**：无 R8/无资源压缩、Compose 调试开销/未被 AOT 优化的 hot path、更容易触发 JIT/验证开销。
- 仓库没有 `baseline-prof.txt`、`profileinstaller` 依赖、`benchmark` 模块或 Macrobenchmark/Jank 测量；CI（`.github/workflows/ci.yml`）目前只做 `testDebugUnitTest` + `assembleDebug`。

**改动步骤**

1. **Benchmarkable release 构建类型**（不改线上签名决策，仅本地/CI 测量）：
   - 在 `app/build.gradle.kts` 增加 `benchmark` buildType（`initWith(getByName("release"))`、`isDebuggable = false`、`signingConfig = debug/benchmark 密钥`、`matchingFallbacks += listOf("release")`、`isProfileable = true` 或 `src/benchmark/AndroidManifest.xml` 中 `<profileable android:shell="true" />`）。
   - 给 `release` 打开 `isMinifyEnabled = true`、`isShrinkResources = true`（现有 `proguard-rules.pro` 保留；需要补 Media3/Compose keep 规则并按 `assembleRelease` 验证），但 release 正式签名仍等待发布者自己的密钥（保留现有 `development` 仅 debug/benchmark 使用）。
2. **Baseline Profiles**：
   - 添加 `androidx.profileinstaller:profileinstaller:1.4.x` 依赖（或使用 Baseline Profile Gradle 插件 `com.android.baselineprofile`，AGP 8.11 支持）；
   - 新建 `baselineprofile` 模块/测试，使用 Macrobenchmark 生成覆盖：冷启动、Home 首屏、进入 Library/Songs 并滚动、打开 Player、进入全屏歌词、进入 Settings；生成并提交 `app/src/main/baseline-prof.txt`（勿提交生成的大型中间产物）；在 CI 校验构建产物。
3. **Macrobenchmark**：
   - 新建 `benchmark` 模块，依赖 `androidx.benchmark:benchmark-macro-junit4`、`androidx.benchmark:benchmark-junit4`、`androidx.test.uiautomator:uiautomator`，编写 FrameTimingMetric 基准：
     - 冷/温启动（StartupTimingMetric）；
     - 2000 首合成库 Songs 列表连续滚动（UiAutomator fling/swipe）；
     - Favorites/Albums/Artists 切换与滚动；
     - 点击进入 Player 并播放（含 Spectrum 开启）；
     - 进入全屏歌词自动滚动、快速拖动 seek；
     - Settings 打开与滚动，拖动歌词字号滑块。
   - 输出 `FrameTimingMetric` 的 P50/P90/P95/P99 与 jank 计数；每次优化前后各跑 ≥5 次，记录版本对比。
   - 可选：在 debug/developer 诊断里本地开启 `JankStats`（`androidx.metrics:metrics-performance`），只展示/记录本机日志，不上传（遵守隐私边界）。
4. **打包脚本**：
   - `package.ps1 apk` 新增 `release`/`benchmark` 目标（保持默认 `apk` 行为可讨论）；README 说明 debug APK 仅调试，日常安装/体验请用 release 包；发布前由项目所有者提供正式签名（不把开发密钥用于商店分发）。若仍要保留侧载便利，可把 release 用独立签名并在文档说明覆盖安装需先卸载旧 debug 包。
5. **Compose 编译器报告**（P2，放在 A11）：
   - 开启 Compose 编译器 metrics/reports 到 `build/compose-metrics`，检查 `PlayerUiState`、`SongEntity`、`List<SongEntity>` 等参数是否 unstable；按报告为 `List` 参数引入 `kotlinx.collections.immutable` 或 `@Immutable`，或确认 Kotlin 2.1 strong skipping 已覆盖可跳过组件。
   - 避免盲目加 `@Stable`；以报告与实测为准。

**验收**：同一设备、同一场景下 release/benchmark 构建对比 debug 构建的 FrameTimingMetric 与冷启动；Baseline Profile 生效后冷启动与首屏 jank 降低；`assembleRelease`/`assembleDebug`/`testDebugUnitTest` 全部通过。

#### A11 其他可选项（视测量结果）

- `PlaybackService.kt:185-193` `overlayTicker` 在悬浮歌词可见且播放时 50ms 一次（20fps），并在 `overlayState()`（751-787）每次读多个 SharedPreferences key 与重新算 `floatingLyricProgress`；可缓存设置字段到本地字段/监听 `settingsListener` 更新，减少每 tick 的 JNI/字典查找；当前悬浮歌词是原生 View + 自绘进度，已避免每帧重组，属低优先级。
- `PlaybackService.kt:678-700` `syncOverlay` / `loadOverlayLyrics`：Room Flow 正常，无需改。
- `EqualizerScreen.kt:47-52` 每 3 秒 `vm.refreshEq()` 走自定义命令刷新峰值/状态；确认 `refreshEq` 只在状态确实变化时更新 `_eq`（若每次都发射相同值会被 StateFlow 去重，但 IPC/主线程调用仍存在）；可降到 5 秒或仅在均衡器可见时刷新（页面销毁时 `LaunchedEffect` 自动取消，已只在页面内运行）。
- `HomeScreen`/`LibraryScreens` 中 `remember(songs)` 的分组计算只在扫描/状态变化时执行（已记住），不要误改回每次重组计算。
- `Equalizer`/`Settings` 的 `horizontalScroll` 新建 `rememberScrollState` 多处，量级小；在拆分设置页时可顺便缓存。

---

## 4. 测量与验收方案（先建基线，再逐项 A/B）

### 4.1 桌面端

**采集工具**

- 帧间隔/丢帧：Windows **PresentMon**（记录 `PresentMode`、MsBetweenPresents、Dropped 统计）或 GPUView；WPR/WPA 或 ETW 采样 `lilt.exe` CPU 热点（`epaint` tessellation、`fonts`、`now_playing`、`pinyin_sort_key`、`serde` 等）。
- 应用内轻量观测：在开发者模式/环境变量（如 `LILT_PERF=1`）下统计每帧 `logic` 与 `ui` 的耗时，周期性写入 `developer.log`（不要高频写盘，每 60 帧或 1 秒聚合一次）；也可参考 `eframe::Frame::info().cpu_usage`（若当前 eframe 版本暴露）。
- 压力素材：合成 2000 首带中文标签/拼音的曲库 + 200 张专辑；200 行带翻译的 LRC；分别测试六套主题（Zzz/Neon/Genshin/Soft/Classic/Custom 壁纸）。

**测试矩阵与基线**

| 场景 | 操作 | 观测指标 |
|---|---|---|
| 空闲主页 | 暂停、无交互 10s | 重绘帧数、CPU% |
| 歌曲页滚动 | 2000 首来回滚动 10s | p95/p99 帧时间、丢帧、排序 CPU |
| 专辑/艺术家页 | 200 张专辑滚动 | 帧时间、分配/拷贝 |
| 播放页播放 | 含频谱+长歌词播放 12s | p95/p99、CPU 采样 |
| 播放页暂停 | 静止 10s | 帧数应为 0/低频 |
| 桌面歌词 | 播放含逐字填充 | 帧时间、深拷贝次数、CPU |
| 迷你播放器 | 播放 12s | 帧时间 |
| 过渡 | 打开/关闭播放页、切页淡入、队列抽屉 | 过渡帧是否连续无长帧 |

**通过标准**

- 关键路径 p95 帧时间 ≤ 预算（60Hz 16.7ms，高刷 8.3ms，具体按目标屏），p99 ≤ 2× 预算；
- 空闲/暂停播放页无连续 16ms 重绘，CPU 接近空闲；
- 各主题/布局改前后截图视觉一致；`cargo test` 全部通过；`checks/` 截图回归无差异（除抗锯齿）。

### 4.2 Android

**采集工具**

- **Macrobenchmark `FrameTimingMetric`**：在 `benchmark`（profileable、非 debuggable）构建上测真实 rollout；按 A10 先建立基线。
- **Perfetto / Android Studio CPU Profiler + systrace**：抓取 `Choreographer#doFrame`、Recomposer/Composition、measure/layout、draw、`ProfileInstaller` 初始化、Room/IO 主线程活动；确认主线程没有意外的 `SimpleDateFormat`、`BitmapFactory.decodeFile`、大列表计算。
- **Layout Inspector**：观察 Recomposition counts / skipped 状态，确认 A1/A3/A5/A6/A7 生效。
- **Compose 编译器 metrics/reports**：检查稳定性报告（参数为 unstable 的组件、可跳过性）。
- 设备：至少一台中端真机（Android 12–15，最好 90/120Hz 屏）与 API 35 模拟器各跑一遍；不要只信模拟器。

**测试矩阵**

| 场景 | 指标 |
|---|---|
| 冷启动到首页 | StartupTimingMetric、首帧 |
| 2000 首 Songs 列表连续滚动 | FrameTimingMetric P50/P90/P95/P99、jank |
| Favorites/Albums/Artists/History/Bookmarks 切换与滚动 | 同上 |
| 播放页播放（spectrum 开/关） | FrameTimingMetric、CPU、每秒重组次数 |
| 播放页暂停 10s | 帧数 ≈ 0、20Hz 轮询计数 = 0 |
| 全屏歌词自动滚动 + 快速拖动 seek | FrameTimingMetric、jank |
| 设置页打开/滚动、拖动歌词字号/透明度滑块 | FrameTimingMetric、重组次数 |
| 锁屏播放器（播放/暂停/上滑解锁） | 帧时间、重组次数 |
| 长歌词编辑器连续输入/保存 | 输入延迟、jank |
| Custom 壁纸切换 | 主线程长任务（Perfetto） |

**通过标准**

- 滚动/播放/歌词 p95 ≤ 预算（按设备刷新率），jank 率 < 5%（目标 < 2%）；
- 暂停播放页/歌词页、静止锁屏与设置页无持续重组/采样（帧数回落到 0 或时钟级）；
- 测试覆盖的交互回归通过：`./gradlew testDebugUnitTest`、`assembleDebug`、`assembleRelease`、`connectedAndroidTest`（如可运行）；
- 每个 Android 优化项改动前后各存一组 Macrobenchmark 结果与截图，记录设备型号/刷新率/构建类型。

---

## 5. 实施顺序与里程碑

| 阶段 | 内容 | 预估 | 关键产出 |
|---|---|---|---|
| Phase 0 | 建测量：桌面 `LILT_PERF` + PresentMon 场景；Android `benchmark` 模块 + profileable/release 构建 + Macrobenchmark 基线 | 0.5–1 天 | 基线数据、基准脚本/说明 |
| Phase 1（桌面 P0） | D1 播放页快路径 → D3 歌词虚拟化/去克隆 → D5 排序缓存 → D2 重绘门控 → D4 装饰减量/烘焙 | 2–3 天 | 播放页与大曲库列表帧时间显著下降；暂停零空转 |
| Phase 2（Android P0） | A10 构建/基准 → A1 流拆分 → A5 PlayerScreen 窄状态 → A4 频谱采样修复 → A2 LibraryBrowser 缓存 → A3 SettingsScreen 拆分 | 3–4 天 | 各页面播放中不再 2Hz 整页重组；暂停零采样；设置流畅 |
| Phase 3（P1） | D6 其他列表缓存/虚拟化、D7 桌面歌词快照/绘制；A6 锁屏、A7 行组件/按压、A8 歌词页与编辑器 | 2–3 天 | 长列表、桌面歌词、锁屏与歌词编辑平滑 |
| Phase 4（P2/收尾） | D8 重绘频率权衡、A9 自定义壁纸、A11 可选优化、Compose 报告/Baseline Profile 调优、文档与 CI 更新 | 1 天 | 回归通过、文档与基线产物更新 |

> 估计仅用于排期参考；每阶段结束都应先做本阶段场景的前后对比，再进入下一阶段。不要一次合并大量改动而无法归因。

---

## 6. 风险、回滚与注意事项

1. **立即模式快路径（D1）**：画面层级、输入命中、弹窗/抽屉/Toast 依赖根 `Ui` 可用区域的可能性需逐一截图验证；若任何浮层依赖底层面板坐标，保留其在快路径下渲染。快路径可放在独立开关/函数内，便于回归回退。
2. **缓存失效（D5/D6/A2）**：所有缓存必须绑定明确的 revision（扫描、标签、收藏、排序、筛选、语言、字体/宽度等）；为每个缓存补一条单元测试或调试断言（切换排序/收藏/标签后结果立即更新）。禁止用 `HashMap` 无失效策略长期驻留大对象。
3. **纹理缓存（D4/A9）**：窗口 resize、切主题、切封面、切壁纸、高 DPI 变化时必须失效并释放旧 `TextureHandle`/Bitmap；内存上限要限制，不能用缓存换 OOM。
4. **Compose 流拆分（A1/A5/A6）**：保留测试对 `PlayerUiState` 的引用兼容层，或同步更新单元测试；注意 `StateFlow` 相等性、`distinctUntilChanged`、`WhileSubscribed` 生命周期；`Playhead` 外推在新流组合下不能引入位置回跳（保持 `seek` 后的 `SEEK_HOLD_MS` 行为）。
5. **频谱跨线程（A4）**：`AudioSpectrum` 的不可变数组引用只读约定必须写清楚并在代码注释说明；不要为了省拷贝在 UI 原地修改数组；暂停衰减终止阈值避免浮点渐近永不停止。
6. **构建与签名（A10）**：开启 R8 后需跑全量功能验收（尤其 Room/反射、Media3、org.json、Download/Update 的 APK 安装）；发布签名与 debug 覆盖安装冲突属预期，由项目所有者决定发布密钥，方案不替其设置商店签名。
7. **隐私边界**：不把 JankStats/统计接入线上数据上报；Macrobenchmark/JankStats 仅测试/本地日志；保持现有无广告/无统计/无崩溃 SDK 的约定。
8. **视觉一致性**：所有主题（含 Genshin/Zzz 的装饰密度）改动都要与当前原生基线截图（`base/app/checks/ui-html-lab/reference/`，或 `--screenshot` 同规格新抓帧）比对；若形状精简改变观感，优先选"缓存烘焙"而不是删装饰。
9. **不重复已完成的优化**：Android 背景漂移 10Hz/暂停停止、逐帧歌词填充与 `Playhead` 已完成改版（现状说明见 `docs/ui-motion-system.md`），这些是本方案的基础，不要退回整屏 Compose 动画或组合期读进度的写法。

---

## 7. 参考文件索引（便于执行者查找）

### 桌面端

- 渲染入口与重绘：`base/app/src/ui/shell.rs`、`base/app/src/app.rs`（`logic`/`ui`、`update_companions`、`companion_snapshot`、`filter_and_sort`）、`base/app/src/ui/motion.rs`
- 播放页：`base/app/src/ui/now_playing.rs`、`base/app/src/ui/player_theme.rs`、`base/app/src/ui/dialogs.rs`
- 列表与页面：`base/app/src/ui/pages.rs`、`base/app/src/ui/common.rs`、`base/app/src/theme.rs`、`base/app/src/widgets.rs`
- 桌面歌词/迷你窗：`base/app/src/ui/companion.rs`、`base/app/src/desktop.rs`、`base/app/src/app.rs:5060-5184`
- 排序/拼音：`base/app/src/model.rs:1363-1400`、`base/app/src/app.rs:5867-5994`
- 构建：`base/app/Cargo.toml`、`base/app/src/main.rs`

### Android 端

- ViewModel/状态：`base/app/android/app/src/main/java/dev/lilt/player/LiltViewModel.kt`
- 播放服务/频谱：`base/app/android/app/src/main/java/dev/lilt/player/playback/PlaybackService.kt`、`AudioSpectrum.kt`
- 播放页/歌词：`ui/PlayerScreen.kt`、`ui/PlayerArt.kt`、`ui/LyricsPlayerScreen.kt`、`ui/ProgressLyricText.kt`、`ui/Playhead.kt`、`ui/Components.kt`
- 首页/列表/设置：`ui/HomeScreen.kt`、`ui/LibraryScreens.kt`、`ui/LibraryDetailScreens.kt`、`ui/SettingsScreen.kt`、`ui/LyricsScreen.kt`、`ui/ListFloatingActions.kt`
- 锁屏：`LockScreenActivity.kt`、`LockScreenViewModel.kt`、`ui/LockScreenScreen.kt`
- 主题/动效：`ui/Theme.kt`、`ui/ThemePacks.kt`、`ui/ThemeBackground.kt`、`ui/Motion.kt`
- 构建/打包：`base/app/android/app/build.gradle.kts`、`base/app/android/build.gradle.kts`、`package.ps1`、`package.sh`、`.github/workflows/ci.yml`
- 既有性能/动效记录：`docs/ui-motion-system.md`、`prototypes/ui-lab/DESIGN-SYSTEM.md`、`docs/ux-search-iteration.md`、`docs/ux-platform-alignment.md`

---

## 8. 本次分支实施记录（`perf/ui-frame-rate-optimization`）

实施日期：2026-12-18。下列改动已在分支中落地，并保持既有视觉、隐私与 reduced-motion 约定。

### 桌面端已落地

- **D1**：`ui/shell.rs` 在播放页入场完成后走快路径，只渲染标题栏、播放页、弹窗、Toast 与窗口边缘交互，跳过被完全遮盖的顶栏、侧栏、播放条和页面。
- **D2**：`app.rs` 仅在播放、进场、拖拽或页面淡入期间请求 `request_repaint()`；暂停且静止时不再 16ms 轮询。新增播放累计时钟 `visual_time`，背景漂移与封面呼吸在暂停时冻结；`player_spectrum` 暂停时不再衰减峰值；`ui()` 中非播放页的 100ms 心跳降为 200ms（播放页保持 100ms）。
- **D3**：`LiltApp.lyrics` 改为 `Arc<Vec<(f64, String)>>`；播放页通过 `prepare_now_playing_media` 缓存当前曲封面/调色板，不再每帧克隆 Song、完整歌词或活动队列；新增 `song_index` 哈希索引使 `song_by_key`/`current_song` 为 O(1)；歌词列表使用 `ScrollArea::show_viewport` 按视口绘制、预计算主/译文/活跃字号 Galley 缓存、稳定 `Id::unique`（不再每行克隆 key）、仅对活跃与上一活跃行动画，并用 `galley_with_override_text_color` 复用 Galley 绘制进度填充。
- **D4**：`player_theme.rs` 将标题渐变从 14 段降到 5 段，Zzz 扫描线步距 4→12px，Neon 星点 42→18、网格步距 72→144px，频谱柱上限 56→32，暂停冻结峰值。未引入整屏纹理烘焙（采用精简形状路线，保持主题观感）。
- **D5**：`LiltApp` 新增 `SongListCache`（按 `SongListKind`/排序/方向/`song_display_rev` 缓存 `indices`、`keys`、字母索引与总时长），歌曲、收藏、排行榜、最近添加、历史页共用；`sort_song_indices_for` 改为 `sort_by_cached_key` 预计算拼音键；`common::SongTable::rows` 改为借用 `&Song`，行内动作收集为 `MenuAction` 在循环结束后统一应用，消除可见行每帧克隆。
- **D6**：专辑、艺术家、歌单、文件夹、搜索页移除整表 `clone()`（改为借用 + 延迟动作）；艺术家列表改用 `ScrollArea::show_rows` 虚拟化。专辑/歌单/文件夹网格仍保持分块绘制结构（已无整表拷贝）。
- **D7**：桌面歌词与迷你播放器快照共享 `Arc` 歌词；快照签名加入 `Arc::as_ptr` 以感知歌词替换。保留 16ms 卡拉 OK 刷新与 8 方向描边以维持可读性（未降低到 30fps）。
- **D8/构建**：`Cargo.toml` 添加 release `lto = "thin"`、`codegen-units = 1`；新增 `LILT_PERF=1` 每秒输出 fps / logic / ui 耗时（终端与开发者日志）。

### Android 端已落地

- **A1**：`LiltViewModel` 新增独立 `positionMs: StateFlow<Long>`；`publish()` 只在曲目/播放标志等非位置字段变化时才发射 `PlayerUiState`，位置采样只更新 `positionMs`（`seekTo` 立即更新），消除播放中全应用 2Hz 整页重组。`Playhead` 增加接收独立位置 `State` 的重载；`PlayerScreen`、`LyricsPlayerScreen`、`MiniPlayer` 接入新位置流。
- **A2**：`LibraryBrowser` 的语言相关 `recentLabels`/`playLabels` 改为 `remember`，复用单一 `SimpleDateFormat`；`orderedIds` 与当前行索引改为 `remember`；`HomeScreen` 文件夹当前行索引改为 `remember`。
- **A3**：`SettingsScreen` 移除顶层 `playerState` 收集，锁屏预览按钮拆为局部 `LockScreenPreviewControl`；滑块保持本地 draft + `onValueChangeFinished` 提交，避免拖动整页重组。未将所有分类 Flow 完全拆成独立子组合，后续可继续按卡片细化。
- **A4**：`AudioSpectrum.current()` 零拷贝返回不可变数组引用；新增 `rememberSpectrumState(playing, mediaId, enabled, emitBars)` 统一 20Hz 采样，暂停时低音能量衰减到 0 后停止轮询；`SpectrumVisualizer` 接收 `State<FloatArray>` 并在 `Canvas` 绘制阶段读取，避免 20Hz 重组；播放页与全屏歌词页共用同一状态。
- **A5**：`PlayerScreen` 收集 `playerState` + 独立 `positionState`，`rememberPlayhead(playerState, positionState)`；当前曲查找改为 `remember(songs, state.mediaId)`；播放页相关频谱调用接入共享采样器。
- **A6**：`LockScreenViewModel` 拆分 `positionMs`，`publish` 仅在非位置字段变化时更新 `LockScreenState`，轮询 250→500ms；`LockScreenActivity` 传 `State<Long>` 给 `LockScreenScreen`；时钟拆为独立 `LockScreenClock`；`UnlockHint` 无限脉冲 alpha 改在 `graphicsLayer` 中读取，避免每帧重组。
- **A7**：`Motion.pressScale` 去掉 `Modifier.composed`，改为 `LaunchedEffect` 收集 `InteractionSource` + `Animatable` 并在 `graphicsLayer` 读取；`SongRow` 使用轻量收藏按钮（`compact = true`）与无 `Crossfade` 的封面；`LoadingSkeleton` 无限脉冲改在 `graphicsLayer` 中读取。
- **A8**：`LyricsPlayerScreen` 歌词列表增加稳定 key，移除非活跃行动画/`graphicsLayer`/`clip`，保留绘制阶段进度填充；`LyricsScreen` 编辑器对 `parseLrc` 做 120ms 防抖并放到 `Dispatchers.Default`。
- **A9**：`LiltTheme` 在 `Dispatchers.IO` 单次解码自定义壁纸并预计算 `ColorScheme`/`ImageBitmap`，通过 `LocalWallpaperTheme` 共享；`LiltThemeBackground` 不再二次解码；`colorScheme`/`Density` 使用 `remember`。
- **A10**：`app/build.gradle.kts` 开启 release R8 压缩与资源压缩，新增 profileable 的 `benchmark` 构建类型；添加 `androidx.profileinstaller:profileinstaller:1.4.0` 与 `src/main/baseline-prof.txt`；新增 `:benchmark` Macrobenchmark 模块（冷/温启动、列表与设置滚动 FrameTimingMetric）；`package.ps1` 增加 `release` 目标；CI 增加 release APK 与 benchmark 模块编译检查。
- **A11**：悬浮歌词 ticker 与 Equalizer 3 秒刷新等可选小项本轮未改（已确认非主要帧消耗）。

### 测试与构建记录

- 桌面：`cargo test`：126 passed，0 failed（5 ignored）；`cargo build --release`（thin LTO）成功；`--screenshot` 冒烟（默认页与 `LILT_START_PAGE=now` 播放页，1180×780）成功生成非空 PNG。
- Android：`./gradlew testDebugUnitTest`：123 tests，0 failures；`assembleDebug`、`assembleRelease`（R8，约 2.9 MB vs debug 约 21.9 MB）、`:app:assembleBenchmark`、`:benchmark:assembleBenchmark` 构建成功；已验证 release APK 内含 `assets/dexopt/baseline.prof` 与 `profileinstaller`。
- 未在本次环境中运行：真机 Macrobenchmark `connectedBenchmarkAndroidTest`、Windows PresentMon/WPR 帧间隔实机录制、全主题截图逐像素回归；这些需要连接的 Android 设备与交互式桌面会话，方法见第 4 节。
