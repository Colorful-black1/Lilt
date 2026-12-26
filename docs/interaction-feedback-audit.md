# 交互反馈审计：PC 与 Android（2026-12-10）

> 范围：两端的**可点击表面**——按钮、图标按钮、开关、自绘控件、列表行、标签页、悬浮窗、通知栏与小部件；只审计「按下 / 状态 / 禁用 / 后果是否看得见」，不改代码。
> 方法：读代码逐处核对（PC：`base/app/src`，Android：`base/app/android/.../dev/lilt/player`），并在 `lilt35` 模拟器上用 `input motionevent` 按住截帧 + 逐像素对比实测（脚本 `base/app/checks/interaction-feedback/pixel_diff.py`）。
> 结论只包含能在代码行或截图上指认的现象；文末列出「已经做得好的」清单，避免下一轮误改。

> **更新（2026-12-10）**：本文档 §4.1 的 P0（批量收藏心形不随选中项变化）与「我喜欢」相关的颜色问题已修复——两端新增跨主题的**收藏红**（Android `ui/Theme.kt: FavoriteRed`，PC `theme.rs: FAVORITE_RED`），Android 歌曲行心形统一改用 `FavoriteButton`，批量选择条心形按选中项推导并可双向切换，全屏歌词页心形改为按播放曲 id 判断。其余条目**均未改动**，仍是待办。

> **批次 1 已落地（2026-12-10 第二轮）**：§6 批次 1 的原语修复全部完成——
> PC：按压动画改为按 `response.id` 取动画 Id（`icons.rs` / `widgets.rs`，同一容器里每个按钮都能自己响应），新增 `icon_button_toggle(_scaled)` 与 `ghost_button_active` 的「开启」外观，`theme.rs` 打开 `interact_cursor`，按钮时长统一走 `motion::PRESS_SECONDS`；已用到心形、桌面歌词心形、A-B / 单曲停止 / 桌面歌词 / 倍速、播放条队列与迷你播放器开关。
> Android：新增统一的 `Modifier.liltClickable`（涟漪 + 按压缩放 + 可选触觉，取代名不副实的 `clickableNoRipple`）；`QuickAction` 开启态改为填充胶囊 + 颜色动画 + 触觉；歌曲行、迷你播放器、上一首/下一首、`RoundAction`、`AddChip`、最近播放卡都接入按压缩放；`CenteredTransport` 增加 `enabled` 并在无曲目时整体置灰，`RoundAction` 与播放页「添加到 / 队列」补禁用态；`FavoriteButton`、`PlaybackModeButton`、`词` 开关加轻触觉。
> 验收：PC `cargo test` 113 项通过；Android 99 项单元测试与 `assembleDebug` 通过；模拟器实测「词」按下时快捷栏区域 10.6% 像素变化（基线 0）、开启后显示填充胶囊，歌曲行按下 78.9% 像素变化，行内的心形与多选在悬浮窗关闭后均正常。证据见 `base/app/checks/interaction-feedback/qa*`、`ra0/ra1`。

> **批次 2 已落地（2026-12-10 第三轮）**：
> Android：`词` 缺权限时不再 Toast + 跳系统设置，而是在播放页就地展开一行「允许显示在其他应用上层 · 去开启」，并在 Activity 恢复且权限已授予时自动打开悬浮歌词；通知栏「词」按钮新增开启态图标（`ic_notification_lyrics_on`，词字外套一圈）与「关闭悬浮歌词」名称，随开关经 `setMediaButtonPreferences` 刷新；悬浮窗的锁定/关闭按钮从 `background = null` 改为系统 ripple + 按压缩放，触摸区从 26 dp 增至 30 dp；**悬浮歌词本体变成可点**（点击打开 Lilt，拖动仍移动窗口，用 touch slop 区分两者，`openApp()` 不再是死代码）。
> PC：桌面歌词锁定态的「解锁」胶囊补上按压反馈（按压缩小 6% + 描边加亮，遵循减少动态设置）。锁定按键本身仍然没有「已锁定」外观——因为锁定时整条标题栏和工具栏都会隐藏，这是设计取舍，解锁入口是悬停出现的胶囊与设置页。
> 更正上一批记录：悬浮窗开启时会挡住它覆盖区域的应用点击，这是覆盖窗口的正常行为（窗口只覆盖卡片本身），不是缺陷。
> 验收：模拟器实测「词」缺权限时停留应用内并出现提示行（`b2`）、授权后恢复自动开启（`b3`）、通知栏图标开/关两态（`n1`/`n2` 裁剪对比）、点击悬浮歌词把应用带回前台、悬浮窗按钮按下 31% 像素变化（`o0`/`o1`）、拖动仍生效（`o3`）。

> **批次 3 已落地（2026-12-10 第四轮）**：
> PC：新增 `widgets::text_button`（hover 胶囊 + 手型光标），替换面包屑、搜索清除、语言切换、搜索结果里的艺术家/文件夹/歌单这三类无边框文字按钮；分段控件未选中段也改用它；歌词行 hover 从 5 alpha 白提升到 `theme.ink` 16；队列抽屉右侧删除区在 hover 时画出 accent 底色并把 × 染成 accent；专辑卡片按下 2% 缩放；A–Z 轨 hover 出现胶囊且手型光标；强调色圆点 hover 放大；播放条封面与歌名 hover 有描边/下划线 + tooltip「打开播放页」；设置开关的点击区从 34×19 扩到 44×30（开关本身仍是 34×19）。
> Android：锁屏上滑时整块内容跟手位移（`animateFloatAsState`，拖动用 `snap()` 保持 1:1，松手用 spring 回落，位移夹在阈值 1.6 倍以内），锁屏大播放键加按压缩放；A–Z 索引每个字母从约 11 dp 命中区增至 22×18 dp 并加按下缩放；小部件在按钮动作完成后立即 `WidgetRenderer.restore()` 重绘播放/暂停图标；播放页「存为队列」在空队列时置灰。
> 验收：模拟器实测锁屏拖动中内容区 5.7% 像素位移、松手回落至基线（`lo0`/`lo1`/`lo2`，对比图 `lo012`），完整上滑仍能退出到系统锁屏；A–Z 字母实测 18.7 dp 高；PC `cargo test` 113 项、Android 99 项与 `assembleDebug` 通过。
> 仍有意保留、未做的两条：设置行「整行可点」（需要给 19 处 `setting_row` 传动作，收益小于改动面，已改成扩大开关命中区）；点击正在播放的歌曲行会重新从头播放（这是可用的行为，不属于无反馈缺陷）。

> **后续新增（2026-12-11）：歌曲列表悬浮「置顶 / 定位」按钮**——两端所有歌曲列表页右下角新增一组悬浮按钮：上方「置顶」回到列表顶部，下方「定位」滚动到当前播放行。正常隐藏，滑动时出现，停下约 5 秒淡出，再次滑动重现；置顶仅在已向下滚动时出现、定位仅在存在可播放歌曲时出现，避免无效点击。同时移除原先位于列表头部/顶栏的「定位」入口（Android 曲库头部与主页顶栏、PC 列表页头与顶部工具栏）。Android 在出现 A–Z 字母索引时把悬浮组左移避让。验证见 `base/app/checks/floating-actions/`：模拟器实测节点显隐、置顶回到首行、定位到当前曲均正确；PC `cargo test` 113 项、Android 99 项与 `assembleDebug` 通过。

---

## 0. 结论摘要

反馈机制不是没有，而是**共享原语把它们做坏了**：

1. **PC 有个系统性 bug**：`icons::icon_button_scaled`（以及 `ghost_button`/`chip`/`primary_button`）的按压动画用 `ui.scope_id()` 当 egui 动画 Id。同一个 `Ui` 容器里所有这类按钮共用一个 Id，而 egui 的 `animate_bool_with_time` 每帧只对同一 Id 积分一次（`egui-0.37 animation_manager.rs:49-64`）——于是**只有每帧第一个按钮能驱动动画**：桌面歌词窗口里只有 Close 按下会动，而且是七个图标一起缩；点「我喜欢」什么都不会动。
2. **PC 的图标按钮没有「开启」外观**：`icon_button` 只有 `color/hover`，`ghost_button` 没有 `active`。于是 A-B 循环、单曲后停止、桌面歌词这些开关只能靠**文字末尾加 ✓**（`now_playing.rs:2040-2081`）或图标换色来表达状态，还要顺带改变按钮宽度。
3. **Android 的批量收藏图标不由选中项决定**：曲库/我喜欢/历史的批量选择条恒画实心心形（`LibraryScreens.kt:631-643`），歌单多选条直接写死 `Icons.Rounded.Favorite`（`PlaylistScreen.kt:137`）。实测点击批量收藏后，应用栏与列表**逐像素零变化**——这就是「我喜欢按钮点了颜色没有任何改变」。
4. **Android 的「词」在最常见的情况下会把人踢出应用**：没有悬浮窗权限时，点一下立刻 Toast + 跳系统「显示在其他应用上层」页（`PlayerScreen.kt:564-578`），应用内的唯一反馈是一个 21 dp 图标换色，等用户从系统设置回来才看得到。
5. 两端都缺两层普遍性的反馈：Android **全仓没有任何触觉反馈**（grep `Haptic|Vibrat` = 0）；PC **从未设置 `style.visuals.interact_cursor`**，全仓只有 1 处 `on_hover_cursor(PointingHand)`。

---

## 1. 判定标准（本次审计用同一把尺）

| 维度 | 合格线 |
|---|---|
| 按下 | 手指/鼠标按下 100 ms 内出现本地变化：底色、缩放、图标位移至少一项；不能只在松手后靠远端变化 |
| 状态 | on/off 必须在**原地**可读：形状或填充变化，不能只换色相，更不能依赖另一个窗口/另一块屏 |
| 后果 | 结果发生在视线附近；主窗口 toast、通知栏、别的悬浮窗不算即时反馈 |
| 禁用 | 外观必须与可用态不同，点击不能无声失败 |
| 破坏性 | 有 hover/按下提示，最好能撤销；热区不能藏在无提示的角落 |

---

## 2. 手机端实测证据

| # | 场景 | 期望 | 实测 | 证据 |
|---|---|---|---|---|
| 1 | 曲库多选 → 点「收藏」（批量收藏） | 心形变实心/变灰、或出现计数、或条目反馈 | **应用栏区域 0 像素变化**（57200 像素全部相同），**列表区域 0 像素变化**（1080000 像素全部相同）；退出多选后 3 行心形才变成实心 | `s4-selection-heart-before.png` / `s5-selection-heart-after.png` / `s6-rows-filled-after-batch.png`，`pixel_diff.py` 输出 `changed(>8)=0` |
| 2 | 播放页点「词」，且未授予悬浮窗权限 | 按钮立刻反映开启状态 | 立刻离开应用进入系统「显示在其他应用上层」；返回后「词」才变绿 | `s2-words-no-permission-jumps-out.png`、`s3-words-on-after-return.png`、`s1-words-off.png` |
| 3 | 按住歌曲行 | 行按下反馈 | 行底色明显变化（正常） | `press-row.png`（对照 `idle-row.png`） |
| 4 | 按住迷你播放器 | 按下反馈 | 有，但只有 Material 状态层的淡色水波纹：6.6% 像素、最大通道差 16（基线噪声 0） | `b2.png` → `m2-mini-pressed.png` |

结论：#1、#2 是用户所说的「点了颜色没有任何改变」的两条真实路径；#3 说明列表行的按下反馈本身没问题，不需要重做。

---

## 3. PC 问题清单

### 3.1 根因原语（改这三处等于修几十个按钮）

| 严重度 | 位置 | 现状（代码证据） | 为什么像坏了 | 修法 |
|---|---|---|---|---|
| **P0** | `icons.rs:614-618` | 按压动画 Id = `ui.scope_id().with("icon-press")`，不是 `response.id` | 同一容器内共用一个 Id；egui 每帧只积分一次 → 只有第一个按钮驱动，其余按下完全不动（详见 §5 的 egui 源码引用） | 改为 `response.id.with("press")`，时长走 `motion::PRESS_SECONDS` |
| **P0** | `widgets.rs:162-166` | `ghost_button` 按压 Id = `ui.scope_id().with("ghost-press")` | 同上；而且它没有「开启」外观，A-B/单曲后停止/桌面歌词只能改文字 | 同一 Id 修法 + 增加 `active: bool`（accent 底 + accent 字） |
| **P0** | `icons.rs:581-590` | `icon_button` 只有 `color/hover`，没有 `active` | 开关只能靠 26–44 px 图标换色表达状态 | 加 `active: bool` → 画 `accent_soft` 底 + `accent` 图标 |
| **P1** | `theme.rs:703-744` | 从未设置 `style.visuals.interact_cursor` | 手绘可点区域（行、封面、卡片、树）没有手型光标，全仓只有 `companion.rs:1210` 一处 `PointingHand` | style 里加 `interact_cursor = Some(PointingHand)` |
| **P1** | `ui/common.rs:65-71`、`ui/shell.rs:183-194`、`ui/shell.rs:220-231`、`ui/pages.rs:3643-3707` | `Button::new(RichText::color(…)).frame(false)`：无边框 + 固定文字色 | egui 无边框按钮本来就不画 hover 底，固定色又覆盖 `hovered.fg_stroke` → 面包屑、搜索清除、语言切换、搜索结果的艺术家/文件夹/歌单**零 hover 零按下** | 去掉固定色让主题 hover 生效，或写一个统一的「文字按钮」画 hover 胶囊 |
| **P2** | `widgets.rs:265-286` | `toggle_switch` 只有 0.16 s 滑块动画，无 hover、无按下 | 读起来像静态胶囊，点下去只有滑块动 | hover 时给 `accent@40` 描边 |
| **P2** | `widgets.rs:100`、`widgets.rs:225` | `primary_button` / `chip` 同样用 `ui.scope_id()` 做按压 Id | 一行 22 个预设 chip 里只有第一个会缩 | 改成 `response.id` |

### 3.2 具体控件

| 严重度 | 位置 | 控件 | 现状 | 为什么像坏了 |
|---|---|---|---|---|
| **P0** | `ui/companion.rs:745-867` | 桌面歌词 7 个按钮（RTL：Close→Lock→Expand→Next→Play→Prev→Heart） | 全部 `icon_button_scaled`，共用一个按压 Id | 只有 Close 按下会动，且七个图标一起缩；点 Heart/Lock/Prev 完全没反应。hover 只有 `WHITE@34`（`icons.rs:606-613`），窗口本身 84 % 不透明，几乎看不见 |
| **P0** | `ui/companion.rs:758-770` | 桌面歌词「锁定」 | 图标与颜色恒为 `Lock` + `WHITE@210`，从不变化 | 开关没有任何状态显示；唯一结果是点完卡片和工具栏一起消失（等于按钮把自己删了） |
| **P0** | `ui/now_playing.rs:865-949` | 全屏播放页封面下 5 个图标（心形/加入歌单/…） | 心形排在第一个 | 按心形 → 五个图标一起缩；按其余四个 → 什么都不动 |
| **P1** | `ui/shell.rs:1071-1089` | 底部播放条封面（打开播放页） | `Sense::click()` 后不查 `hovered()` | 一张图悄悄变成按钮：无 hover、无手型、无 tooltip |
| **P1** | `ui/shell.rs:1102-1114` | 底部播放条歌名（打开播放页） | `Label::sense(Sense::click())`，颜色不变 | 看起来是纯文字，点开播放页属于「猜出来的」 |
| **P1** | `ui/shell.rs:1493-1512` | 队列抽屉行右侧「×」 | 点击右侧 30 px 直接移除；「×」是 `alpha 110` 的静态字形 | 破坏性热区无 hover 提示、无 tooltip、无撤销 |
| **P1** | `ui/now_playing.rs:2040-2081`、`2104-2156`、`2251-2324` | A-B 循环 / 单曲后停止 / 桌面歌词（`ghost_button`） | 状态 = 文字末尾加「✓」 | 反馈在标签最远端，还让按钮变宽、邻居位移；开启状态没有色块 |
| **P1** | `ui/now_playing.rs:1648-1654` | 歌词行（点击跳转） | hover = `WHITE@5`（约 2 % 白） | 基本不可见，也没有手型光标 |
| **P1** | `ui/pages.rs:2325-2340` | 强调色圆点 | 24 px 点击区、8 px 圆点；无 hover、无 tooltip | 点选色板时没有任何悬停提示 |
| **P2** | `ui/common.rs:1423-1447` | 设置行 | 只有右侧 34×19 的开关可点 | 整行看起来可点，实际只有开关响应 |
| **P2** | `ui/common.rs:1399-1410` | 分段控件 | `.fill()/.stroke()` 写死，覆盖主题 hover | 未选中段没有 hover |
| **P2** | `ui/common.rs:784-792` | 专辑卡片 | hover = `accent@12`，无按下、无光标 | 5 % 水洗，按下无变化 |
| **P2** | `ui/pages.rs:521-527` | A–Z 轨 | 只有文字颜色变化 | 6.5–9 px 字号下几乎看不出 |
| **P2** | `ui/common.rs:588-602` | 歌曲行 | 点「当前正在播放」的行会重新 `play_context` | 行看上去已经是当前曲，点了却没有可见变化（静默重启） |

---

## 4. Android 问题清单

### 4.1 跨切面

| 严重度 | 位置 | 现状 | 为什么像坏了 | 修法 |
|---|---|---|---|---|
| **P0** | `ui/LibraryScreens.kt:631-643`、`ui/PlaylistScreen.kt:132-138` | 批量收藏图标由**页面标志** `favoriteRemoval` 决定（曲库页恒为实心 `Favorite`；歌单条直接写死 `Icons.Rounded.Favorite`） | 点击批量收藏后按钮外观不变；实测整屏 0 像素变化（§2 #1） | 由选中项推导：`if (selected.all { it.mediaId in favoriteIds }) Favorite else FavoriteBorder`，并换成 `FavoriteButton` |
| **P1** | 全仓 | `Haptic|haptic|Vibrat` 命中 0：没有任何触觉反馈 | 词/心形/模式切换/批量删除/长按多选都没有 tick，在手里「没感觉」 | `Motion.kt` 增加 `Modifier.liltPress(interactionSource, haptic = true)`（`HapticFeedbackType.ToggleOn/Confirm`） |
| **P1** | `ui/Motion.kt:67`（仅 `Components.kt:1057`、`LibraryScreens.kt:980` 使用） | `pressScale` 只用在播放键和专辑卡 | 其余自绘按钮（迷你播放器、快捷动作、上一首/下一首、RoundAction、最近播放卡）按下只靠水波纹 | 按批次铺开 |
| **P2** | `ui/HomeScreen.kt:754-755` | `clickableNoRipple` 的实现就是 `clickable(onClick)`（有涟漪） | 名字与行为相反，后续维护容易误判 | 删掉，统一用 `liltPress` |
| **P2** | `ui/PlaylistScreen.kt:421-429`、`ui/PlayerScreen.kt:542-555`、`ui/PlayerScreen.kt:481-500` | 禁用态不变灰：`RoundAction` 只是去掉 clickable；「添加到」「队列」在无当前曲/空队列时仍原样可点；（`PlaybackModeButton` 反而正确置灰到 `.38f`） | 点了没反应，且看不出为什么 | 复用 `PlaybackModeButton` 的 `.38f` 置灰写法，必要时补一句原因 |

### 4.2 具体控件

| 严重度 | 位置 | 控件 | 现状 | 为什么像坏了 |
|---|---|---|---|---|
| **P0** | `ui/PlayerScreen.kt:556-579` + `1240-1270` | 播放页「词」 | 状态只体现为 21 dp 图标 + 9.5 sp 文字的色相切换（无底色/无缩放/无震动）；无悬浮窗权限时 Toast 后立刻跳系统设置 | 在应用里「点了没反应」，回来才发现变色（§2 #2） |
| **P1** | `ui/LyricsPlayerScreen.kt:176`、`699-703` | 全屏歌词页心形 | `favorite = song != null && song.mediaId in favoriteIds` | 播放曲不在 `vm.allSongs`（被文件夹规则过滤、恢复会话后重扫）时**永远是空心**：点了写库但图标不变 |
| **P1** | `playback/LiltMediaNotificationProvider.kt:72-79` | 通知栏「词」 | `ICON_UNDEFINED` + 固定 `ic_notification_lyrics` | 通知栏上开启/关闭完全一样（心形那边是正确的 filled/unfilled） |
| **P1** | `playback/FloatingLyricsOverlay.kt:60`、`272-312`；`PlaybackService.kt:183` | 悬浮歌词本体点击 | `openApp()` 已声明并实现，但**从未被调用**；歌词只挂了拖拽 | 点悬浮歌词没有任何反应 |
| **P1** | `playback/FloatingLyricsOverlay.kt:426-441` | 悬浮窗锁定/关闭按钮 | `ImageButton` + `background = null`，无 ripple、无按下态 | 两个 26 dp 图标按钮按下去毫无变化 |
| **P1** | `ui/LockScreenScreen.kt:120-139` | 锁屏上滑解锁 | `dragDistance` 只累积、只在 `onDragEnd` 里判阈值，没有任何位移绘制 | 手指拖了 100 dp，画面纹丝不动；不拖够就看不出「差多少」 |
| **P2** | `ui/Components.kt:484-494` | 列表行心形 | 普通 `IconButton`：只有瞬时换色，无弹跳、无动效 | 与播放页/迷你播放器的 `FavoriteButton` 不是同一种反馈 |
| **P2** | `ui/LibraryScreens.kt:587-601` | A–Z 索引 | 9 sp 文字 + `3 dp/1 dp` 内边距 → 约 11 dp 命中 | 频繁误触，命中后也只有滚动 |
| **P2** | `ui/LockScreenScreen.kt:575-589` | 锁屏大播放键 | `clip→background→clickable`，无缩放；禁用时外观不变 | 锁屏上最大的按钮按下去只靠水波纹 |
| **P2** | `widget/WidgetRenderer.kt:153-168`、`WidgetActionReceiver.kt:35-53` | 桌面小部件 | RemoteViews 无按下态；上一首/下一首用完不自刷新，播放图标靠服务下一轮推送 | 小部件按下去「没动」；播放/暂停图标慢一拍 |
| **P2** | `ui/PlayerScreen.kt:217-219` | 播放页「存为队列」 | 恒可点，空队列才在菜单里有判断 | 点完打开一个空队列保存框 |
| **P2** | `ui/Components.kt:886-895` | 迷你播放器 | 实测有淡色状态层（Δ16）、无缩放 | 可接受，但作为全 App 最常点的表面，值得加 `pressScale` |

---

## 5. 为什么 PC 只有每帧第一个按钮能动（源码依据）

`egui-0.37.0/src/animation_manager.rs:49-64`：

```rust
Some(anim) => {
    let current_time = input.time;
    let elapsed = ((current_time - *last_tick) as f32).at_most(input.stable_dt);
    let new_value = *last_value + (end - start) * elapsed / animation_time;
    ...
    *last_tick = current_time;
    *last_value
}
```

同一 Id 在一帧内被调用第二次时 `elapsed == 0`，返回的仍是第一个调用者的值。而 `icons.rs:614` 用的是 `ui.scope_id()`——同一 `Ui` 里所有 `icon_button` 共享它。桌面歌词工具栏（`companion.rs:745`）在一个 `with_layout` 里连放 7 个按钮，因此：

- 只有 RTL 第一个（Close）的 `is_pointer_button_down_on` 能改变这个 Id 的目标；
- 其余六个按下时读到的永远是同一个值（≈0）→ 视觉上完全没动；
- 按 Close 时七个图标**同时**缩 12%。

---

## 6. 修复批次建议

**批次 1（原语，一次修几十处）**
- PC：`icons.rs` 按压 Id 改 `response.id`；`icon_button` 加 `active`；`widgets.rs` 的 `ghost_button`/`chip`/`primary_button` 同改并加 `active`；`theme.rs` 开 `interact_cursor`；统一 `motion::PRESS_SECONDS`。
- Android：`Motion.kt` 新增 `liltPress`（涟漪 + 缩放 + 触觉）；`QuickAction` 开启态画 `primary@14` 底；批量收藏心形改为按选中项推导并换成 `FavoriteButton`；禁用态统一 `.38f`。

**批次 2（用户点名的两条流程）**
- Android：`词`——无权限时先在原位显示「未授权，点这里去开启」而不是直接跳走；通知栏「词」加 on/off 图标；悬浮窗锁定/关闭按钮加按下态；歌词本体接 `openApp()`。
- PC：桌面歌词「锁定」加 `active` 外观（或锁定态换 `Unlock` 图标）；7 个按钮逐一恢复按压；心形/锁定走 `active` 填充。

**批次 3（细节补齐）**
- PC：frameless 文字按钮（面包屑/搜索清除/语言/搜索结果）、歌词行 hover、队列行删除热区、设置整行可点、分段控件 hover。
- Android：全屏歌词页心形状态、锁屏上滑位移、锁屏大播放键缩放、A–Z 命中区、小部件自刷新。

**验收方式**
- Android：`input motionevent DOWN` + `screencap` 前后逐像素对比（本目录 `pixel_diff.py`），要求「按下帧」与「松手后帧」都能指认差异；状态类要求**松手后**仍有差异。
- PC：手工点按截帧对比（hover / 按下 / 松手三态各一张），并确认手型光标。
- 每批完成后跑 `:app:testDebugUnitTest`（现 99 项）与 `assembleDebug`；PC 跑 `cargo test` 保持全绿。

---

## 7. 已经做得好的（不要动）

**Android**
1. `CenteredTransport` 播放键：`MutableInteractionSource` + `pressScale(0.92)` + 涟漪 + 90 ms 图标交叉淡入（`Components.kt:1039-1081`）。
2. `FavoriteButton`：弹簧弹跳 `0.78→1.16→1` + 220 ms 颜色过渡 + 禁用 `.38f`（`Components.kt:1172-1210`）。
3. `PlaybackModeButton`：图标形状 + 颜色 + 9 sp 文字三重表达状态（`Components.kt:1113-1143`）。
4. `ChoicePill`/`RuleChip`：选中填充 `primary`/`error`，一眼可读（`SettingsScreen.kt:1438-1447`、`RulesScreen.kt:130-136`）。
5. `AddToPlaylistSheet` 行：整行可点 + 被动 `Checkbox`，一次点击一个明确状态（`AddToPlaylistSheet.kt:221-249`）。
6. 设置页的 `Switch` 与「预览锁屏」的禁用说明（`SettingsScreen.kt:1452-1463`、`1031-1053`）。

**PC**
1. 标题栏按钮：hover 底色 + 按下**另一种**底色 + 关闭红色（`ui/title_bar.rs:154-190`）。
2. `widgets::play_button`：按下缩 8 % + 阴影变浅 + hover 光环 + 播放/暂停形变（`widgets.rs:288-353`）。
3. `widgets::nav_item`：选中 = accent 底 + 3 px 竖条，hover 另有底色，折叠时给 tooltip（`widgets.rs:20-90`）。
4. `widgets::seek_bar`：hover 轨道变粗、显示刻度与拇指光晕，拖动出现时间气泡（`widgets.rs:632-836`）。
5. 解锁胶囊：hover 换底 + 描边加亮，且是全仓唯一的 `PointingHand`（`ui/companion.rs:1205-1260`）。
6. 歌曲行：hover 4.5 % 文字色、当前曲 14 % accent、选中 9 % accent（`ui/common.rs:291-329`）。
7. 睡眠定时 / 倍速：图标在非默认值时染 accent（`ui/shell.rs:1236-1255`、`ui/now_playing.rs:2330-2337`）。

---

## 8. 复现与证据

```powershell
# 证据目录（截图、逐像素对比脚本）
base/app/checks/interaction-feedback/
#   s1-words-off.png / s2-words-no-permission-jumps-out.png / s3-words-on-after-return.png
#   s4-selection-heart-before.png / s5-selection-heart-after.png / s6-rows-filled-after-batch.png
#   press-row.png / idle-row.png / b2.png / m2-mini-pressed.png / pixel_diff.py

# 复现「批量收藏 0 像素变化」
adb shell input tap 966 431            # 曲库 → 多选
adb shell input tap 400 780            # 选第 1 首
adb shell screencap -p /sdcard/a.png
adb shell input tap 568 425            # 批量收藏
adb shell screencap -p /sdcard/b.png
python pixel_diff.py a.png b.png 380 370 900 480   # changed=0

# 复现「词 无权限跳走」
adb shell appops set dev.lilt.player SYSTEM_ALERT_WINDOW ignore
adb shell input tap 924 1793           # 播放页「词」
```

---

## 9. 未覆盖 / 需真机确认

- 触觉反馈的强度与节奏必须真机验证（模拟器无马达）。
- 通知栏、桌面小部件的按下态只能在真机或 API 35 通知栏上肉眼确认。
- PC 的 hover/按下需要真实鼠标操作截帧；本次为代码级判定 + egui 源码依据，未在 Windows 上逐键录像。
