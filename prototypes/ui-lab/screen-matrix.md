# Lilt UI Lab — 全场景页面与状态对照矩阵（Screen Matrix）

> 自动生成：`tools/build_docs.py` 从 `js/scenes.js` 实时导出场景定义生成，并与最近一次 `tools/verify_lab.py` 自测结果关联。当前自测状态：**✅ 全量自测通过**。

- 场景定义总数：**128** 条规范场景。
- 验证覆盖：`PC Baseline`、`PC R1 新 IA`、`PC R1 旧 IA`（各 82 个 PC 场景）与 `Android Baseline`、`Android R1 新 IA`、`Android R1 旧 IA`（各 99 个 Android 场景），合计 **543 次场景渲染检查** 全部通过。
- 最近一次全量自测断言：**892 条通过 / 0 条失败**，页面异常 0、控制台错误 0、外部网络请求 0（外部请求被路由拦截并计数断言）。
- 每个场景自测断言内容：`applyScene` 无异常、DOM 非空且无 `Unknown modal kind`/`undefined`/`NaN` 字面残留、声明的 Dialog/Sheet/菜单真实出现在 `#overlay`、R1 Android 选择类弹层与歌词搜索确认为真 BottomSheet、`lyrics-search-offline-fail` 失败文案确实显示、`design` 与 `iaMode` 与目标模式一致。

## 使用方式

- 在评审台 `index.html` 左侧「场景地图」直接点击任一场景名，即可在 Baseline / R1 / 并排帧中同步复现。
- 直接双击独立页也可用 URL 直达：`pc.html?clean=1&scene=player`、`mobile.html?clean=1&design=r1&scene=lockscreen`。
- 「原生参考图」列若为已打包 JPG，可在评审台右侧抽屉或直接用浏览器打开 `reference/...` 查看；PC 伴随窗（含透明桌面背景）按隐私策略只保留在本地 gitignored 原目录，不打包进原型。

## 页面与浏览（18）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **文件夹 / 首页**<br>`pc-home-folders` | 仅 PC | 路由 `folders` | 路由 `home` | `pages.rs folders_page / PC R1 首页` | PC: `reference/pc/02-folders-default-zh.jpg` | 默认 |
| **首页仪表盘**<br>`home-dashboard` | 仅 Android | 路由 `home` | 路由 `home` | `HomeScreen.kt HomeDashboard` | 手机: `reference/android/10-home-dashboard-zh.jpg` | 默认 |
| **首页下滚（排行榜/最近添加）**<br>`home-scrolled` | 仅 Android | 路由 `home` | 路由 `home` | `HomeScreen.kt HomeDashboard LazyColumn` | 手机: `reference/android/11-home-dashboard-scrolled-zh.jpg` | 默认 |
| **歌单列表**<br>`playlists` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `playlists` | `pages.rs playlists_page / HomeScreen PlaylistBrowser` | PC: `reference/pc/03-playlists.jpg`<br>手机: `reference/android/26-playlists-section-zh.jpg` | 默认 |
| **歌曲列表**<br>`songs` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `songs` | `common.rs SongTable / LibraryScreens SongListSection` | PC: `reference/pc/04-songs.jpg`<br>手机: `reference/android/14-library-songs-zh.jpg` | 默认 |
| **我喜欢（有数据）**<br>`favorites` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `favorites` | `pages.rs favorites / LibraryScreens Favorites` | PC: `reference/pc/05-favorites-zh.jpg`<br>手机: `reference/android/12-favorites-zh.jpg` | 默认 |
| **专辑浏览**<br>`albums` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `albums` | `common.rs album_grid / AlbumLibraryList` | PC: `reference/pc/07-albums.jpg`<br>手机: `reference/android/18-library-albums-grid.jpg` | 默认 |
| **艺术家列表**<br>`artists` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `artists` | `common.rs artist_list / ArtistLibraryList` | PC: `reference/pc/09-artists.jpg`<br>手机: `reference/android/19-library-artists.jpg` | 默认 |
| **排行榜与听歌统计**<br>`leaderboard` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `leaderboard` | `pages.rs MostPlayed / LibraryScreens MostPlayed` | PC: `reference/pc/14-leaderboard.jpg`<br>手机: `reference/android/21-library-leaderboard.jpg` | 默认 |
| **最近添加**<br>`recent` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `recent` | `pages.rs Recent / LibraryScreens Recent` | PC: `reference/pc/15-recent.jpg`<br>手机: `reference/android/20-library-recent.jpg` | 默认 |
| **播放历史**<br>`history` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `history` | `pages.rs History / LibraryScreens History` | PC: `reference/pc/16-history.jpg`<br>手机: `reference/android/22-library-history.jpg` | 默认 |
| **书签与笔记**<br>`bookmarks` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `bookmarks` | `pages.rs bookmarks_page / BookmarkSection` | PC: `reference/pc/17-bookmarks.jpg`<br>手机: `reference/android/23-library-bookmarks.jpg` | 默认 |
| **文件夹浏览（嵌套目录）**<br>`folders-sub` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `folders` | `pages.rs folder tree / HomeScreen FolderBrowser` | PC: `reference/pc/clean-folder-nested.jpg`<br>手机: `reference/android/33-folders-nested.jpg` | 默认 |
| **歌曲多选操作栏**<br>`multiselect` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>补丁 selectionMode=True | 路由 `songs`<br>补丁 selectionMode=True | `common.rs selection_bar / LibraryScreens selection` | 手机: `reference/android/16-library-multiselect-bar-zh.jpg` | 默认 |
| **文件夹规则页**<br>`folder-rules` | 仅 Android | 路由 `rules` | 路由 `rules` | `RulesScreen.kt` | 手机: `reference/android/54-folder-rules-zh.jpg` | 默认 |
| **失效文件页**<br>`missing-page` | 仅 Android | 路由 `missing` | 路由 `missing` | `MissingFilesScreen.kt` | 手机: `reference/android/55-missing-files-zh.jpg` | 默认 |
| **重复歌曲页**<br>`duplicates-page` | 仅 Android | 路由 `duplicates` | 路由 `duplicates` | `DuplicatesScreen.kt` | 手机: `reference/android/57-duplicates-zh.jpg` | 默认 |
| **标签编辑页 (tags/{id})**<br>`tag-editor-page` | 仅 Android | 路由 `tags` | 路由 `tags` | `TagEditorScreen.kt` | 手机: `reference/android/59-tag-editor-zh.jpg` | 默认 |

## 状态与异常（9）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **我喜欢（空状态）**<br>`favorites-empty` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）` | 路由 `favorites` | `EmptyState Favorites` | PC: `reference/pc/06-favorites-empty.jpg` | 默认 |
| **设置 · 歌词乱码原始缺陷**<br>`settings-lyrics-raw` | 仅 PC | 路由 `settings`<br>补丁 rawBugs=True | 路由 `settings`<br>补丁 rawBugs=True | `pages.rs:1915–2015 literal ????` | PC: `reference/pc/26-settings-lyrics-raw-defect.jpg` | 默认 |
| **空态：音乐被文件夹规则隐藏**<br>`empty-hidden-rules` | 仅 Android | 路由 `home` | 路由 `home` | `EmptyLibraryGuide hiddenByRules` | 手机: `reference/android/91-empty-hidden-by-rules-zh.jpg` | 默认 |
| **空态：零歌曲引导页**<br>`empty-zero-songs` | 仅 Android | 路由 `home` | 路由 `home` | `EmptyLibraryGuide zero songs` | 手机: `reference/android/92-empty-zero-songs-zh.jpg` | 默认 |
| **非默认状态汇总（A-B/倍速/定时/EQ）**<br>`non-default-states` | PC + Android | 路由 `player` | 路由 `player` | `—` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **窄头预留 5 画 6 缺陷复现**<br>`narrow-raw-bugs` | 仅 PC | 路由 `player`<br>补丁 rawBugs=True, trackId=t40 | 路由 `player`<br>补丁 rawBugs=True, trackId=t40 | `now_playing.rs compact_header action_count=5 draws 6` | PC: `reference/pc/34-now-min-720x540.jpg` | `720×540` |
| **紧凑手机 360×640 首页**<br>`compact-viewport-note` | 仅 Android | 路由 `home` | 路由 `home` | `—` | 手机: `reference/android/81-compact-360x640-home.jpg` | `360×640` |
| **紧凑手机 360×640 播放页**<br>`compact-player-360` | 仅 Android | 路由 `player` | 路由 `player` | `—` | 手机: `reference/android/82-compact-360x640-player.jpg` | `360×640` |
| **Classic 浅色强调色低对比问题**<br>`android-classic-light-contrast-issue` | 仅 Android | 路由 `home`<br>补丁 pack=classic, theme=light, accent=ember | 路由 `home`<br>补丁 pack=classic, theme=light, accent=ember | `Classic light primary #EAA574 1.96:1 on bg` | 手机: `reference/android/74-library-en-light.jpg` | 默认 |

## 详情页（6）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **专辑详情**<br>`album-detail` | PC + Android | 路由 `album-detail`<br>参数 `{"albumName": "夜航西飞", "artist": "林岚"}` | 路由 `album-detail`<br>参数 `{"albumName": "夜航西飞", "artist": "林岚"}` | `common.rs album_detail / LibraryDetailScreens` | PC: `reference/pc/08-album-detail.jpg`<br>手机: `reference/android/25-album-detail-zh.jpg` | 默认 |
| **艺术家详情**<br>`artist-detail` | PC + Android | 路由 `artist-detail`<br>参数 `{"artistName": "林岚"}` | 路由 `artist-detail`<br>参数 `{"artistName": "林岚"}` | `common.rs artist_detail / LibraryDetailScreens` | PC: `reference/pc/10-artist-detail.jpg`<br>手机: `reference/android/38-artist-detail-zh.jpg` | 默认 |
| **歌单详情**<br>`playlist-detail` | PC + Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}` | 路由 `playlist-detail`<br>参数 `{"detailId": 101}` | `pages.rs playlist_detail / PlaylistScreen` | PC: `reference/pc/13-playlist-detail.jpg`<br>手机: `reference/android/28-playlist-detail-zh.jpg` | 默认 |
| **歌单多选态**<br>`playlist-selecting` | 仅 Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>补丁 selectionMode=True | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>补丁 selectionMode=True | `PlaylistScreen selecting` | 手机: `reference/android/30-playlist-selecting-zh.jpg` | 默认 |
| **歌单批量移除 + 撤销条**<br>`playlist-undo-snackbar` | 仅 Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}` | 路由 `playlist-detail`<br>参数 `{"detailId": 101}` | `PlaylistScreen Snackbar Undo` | 手机: `reference/android/30b-playlist-remove-undo-snackbar.jpg` | 默认 |
| **歌单调整顺序**<br>`playlist-reorder` | PC + Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>补丁 reorderMode=True | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>补丁 reorderMode=True | `PlaylistScreen reordering` | 手机: `reference/android/31-playlist-reordering-zh.jpg` | 默认 |

## 队列（4）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **队列页 / 命名队列**<br>`queues` | PC + Android | 路由 `queues` | 路由 `queues` | `pages.rs queues_page / QueuesScreen` | PC: `reference/pc/11-queues.jpg`<br>手机: `reference/android/35-queues-screen-zh.jpg` | 默认 |
| **队列详情**<br>`queue-detail` | PC + Android | 路由 `queue-detail`<br>参数 `{"detailId": 201}` | 路由 `queue-detail`<br>参数 `{"detailId": 201}` | `pages.rs queue_detail / QueueDetailScreen` | PC: `reference/pc/12-queue-detail.jpg`<br>手机: `reference/android/36-queue-detail-zh.jpg` | 默认 |
| **队列调整顺序**<br>`queue-reorder` | PC + Android | 路由 `queue-detail`<br>参数 `{"detailId": 201}`<br>补丁 reorderMode=True | 路由 `queue-detail`<br>参数 `{"detailId": 201}`<br>补丁 reorderMode=True | `QueueDetailScreen reordering` | 手机: `reference/android/37-queue-reordering-zh.jpg` | 默认 |
| **R1 队列中枢 · 当前队列段**<br>`queues-live-seg`<br><small>R1 专属场景</small> | 仅 Android | 映射到对应 Baseline 原生设置/队列入口（不渲染 R1 专属组件） | 路由 `queues-hub（底 Tab 队列中枢）` | `R1 mobile queues-hub segment` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |

## 菜单与下拉（5）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **排序下拉菜单**<br>`sort-menu` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>下拉/上下文菜单 `sort` | 路由 `songs`<br>下拉/上下文菜单 `sort` | `common.rs sort ComboBox / SortMenu` | PC: `reference/pc/20-sort-menu-open.jpg`<br>手机: `reference/android/15-library-sort-menu-zh.jpg` | 默认 |
| **歌曲行 ··· 菜单**<br>`row-more-menu` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>下拉/上下文菜单 `song-row` | 路由 `songs`<br>下拉/上下文菜单 `song-row` | `common.rs MenuAction / Components.kt DropdownMenu` | PC: `reference/pc/73-row-more-menu.jpg`<br>手机: `reference/android/58-song-row-menu-zh.jpg` | 默认 |
| **播放器溢出菜单（14 项）**<br>`player-overflow-menu` | 仅 Android | 路由 `player`<br>下拉/上下文菜单 `player-overflow` | 路由 `player`<br>下拉/上下文菜单 `player-overflow` | `PlayerScreen.kt DropdownMenu` | 手机: `reference/android/63-player-overflow-menu-zh.jpg` | 默认 |
| **顶栏主题皮肤下拉**<br>`pc-theme-menu` | 仅 PC | 路由 `songs`<br>下拉/上下文菜单 `theme` | 路由 `songs`<br>下拉/上下文菜单 `theme` | `shell.rs theme_menu` | PC: `reference/pc/65-theme-menu-open.jpg` | 默认 |
| **歌单顶栏更多菜单**<br>`playlist-overflow-menu` | 仅 Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>下拉/上下文菜单 `playlist-overflow` | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>下拉/上下文菜单 `playlist-overflow` | `PlaylistScreen More DropdownMenu` | 手机: `reference/android/29-playlist-overflow-menu.jpg` | 默认 |

## 搜索与夸克（5）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **搜索历史 / 聚焦态**<br>`search-history` | 仅 Android | 路由 `search` | 路由 `search` | `SearchScreen.kt mode 0` | 手机: `reference/android/39-search-history-autofocus.jpg` | 默认 |
| **搜索结果（高亮）**<br>`search-results` | PC + Android | 路由 `search` | 路由 `search` | `pages.rs search_page / SearchScreen` | PC: `reference/pc/21-search-overview.jpg`<br>手机: `reference/android/40-search-results-highlighted.jpg` | 默认 |
| **搜索无结果**<br>`search-empty` | PC + Android | 路由 `search` | 路由 `search` | `SearchScreen no matches` | PC: `reference/pc/22-search-no-results.jpg`<br>手机: `reference/android/41-search-no-matches.jpg` | 默认 |
| **搜索分组：专辑**<br>`search-albums-group` | 仅 PC | 路由 `search` | 路由 `search` | `pages.rs SearchGroup::Albums` | PC: `reference/pc/23-search-group-albums.jpg` | 默认 |
| **夸克在线找歌（WebView 状态）**<br>`quark-offline` | 仅 Android | 路由 `quark-finder` | 路由 `quark-finder` | `QuarkFinderScreen.kt` | 手机: `reference/android/42-quark-finder-offline-connecting.jpg` | 默认 |

## 播放与歌词（14）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **全屏播放页（暂停）**<br>`player` | PC + Android | 路由 `player`<br>补丁 playing=False | 路由 `player`<br>补丁 playing=False | `now_playing.rs / PlayerScreen.kt` | PC: `reference/pc/31-now-wide-paused.jpg`<br>手机: `reference/android/62-player-screen-zh.jpg` | 默认 |
| **播放中（频谱动态）**<br>`player-playing` | PC + Android | 路由 `player`<br>补丁 playing=True | 路由 `player`<br>补丁 playing=True | `now_playing spectrum / PlayerScreen SpectrumVisualizer` | PC: `reference/pc/30-now-wide-playing.jpg` | 默认 |
| **PC 播放页 · 详情页签**<br>`pc-now-details` | 仅 PC | 路由 `player` | 路由 `player` | `now_playing.rs Details pane` | PC: `reference/pc/32-now-details.jpg` | 默认 |
| **PC 播放页 · 单列紧凑态**<br>`pc-now-single-col` | 仅 PC | 路由 `player` | 路由 `player` | `now_playing.rs compact_header (<840 content width)` | PC: `reference/pc/34-now-min-720x540.jpg` | `720×540` |
| **PC 队列抽屉**<br>`pc-queue-drawer` | 仅 PC | 路由 `songs` | 路由 `songs` | `shell.rs queue_overlay` | PC: `reference/pc/35-queue-drawer.jpg` | 默认 |
| **全屏歌词查看器 (lyrics-view)**<br>`lyrics-viewer` | 仅 Android | 路由 `lyrics-view` | 路由 `lyrics-view` | `LyricsPlayerScreen.kt` | 手机: `reference/android/69-fullscreen-lyrics-viewer-zh.jpg` | 默认 |
| **歌词阅读页签（PC）**<br>`lyrics-viewer-pc-tab` | 仅 PC | 路由 `player` | 路由 `player` | `now_playing right_pane Lyrics` | PC: `reference/pc/31-now-wide-paused.jpg` | 默认 |
| **歌词编辑器路由 (lyrics/{id})**<br>`lyrics-editor-page` | 仅 Android | 路由 `lyrics-edit` | 路由 `lyrics-edit` | `LyricsScreen.kt` | 手机: `reference/android/70-lyrics-editor-zh.jpg` | 默认 |
| **歌词编辑器 · 时间校准与预览**<br>`lyrics-editor-scrolled` | 仅 Android | 路由 `lyrics-edit` | 路由 `lyrics-edit` | `LyricsScreen Timing and preview` | 手机: `reference/android/70b-lyrics-editor-offset-preview-zh.jpg` | 默认 |
| **歌词状态：未找到 (t20)**<br>`lyrics-not-found` | 仅 Android | 路由 `lyrics-view`<br>补丁 trackId=t20 | 路由 `lyrics-view`<br>补丁 trackId=t20 | `LyricsMissingBlock NOT_FOUND` | 手机: `reference/android/73a-lyrics-not-found-zh.jpg` | 默认 |
| **歌词状态：多版本待选 (t23)**<br>`lyrics-ambiguous` | 仅 Android | 路由 `lyrics-view`<br>补丁 trackId=t23 | 路由 `lyrics-view`<br>补丁 trackId=t23 | `LyricsMissingBlock AMBIGUOUS` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **歌词状态：获取失败 (t24)**<br>`lyrics-error` | 仅 Android | 路由 `lyrics-view`<br>补丁 trackId=t24 | 路由 `lyrics-view`<br>补丁 trackId=t24 | `LyricsMissingBlock ERROR` | 手机: `reference/android/73c-lyrics-fetch-error-zh.jpg` | 默认 |
| **歌词状态：纯音乐 (t25)**<br>`lyrics-instrumental` | 仅 Android | 路由 `lyrics-view`<br>补丁 trackId=t25 | 路由 `lyrics-view`<br>补丁 trackId=t25 | `LyricsMissingBlock INSTRUMENTAL` | 手机: `reference/android/73b-lyrics-instrumental-zh.jpg` | 默认 |
| **歌词状态：在线歌词已关闭**<br>`lyrics-offline-off` | 仅 Android | 路由 `lyrics-view`<br>补丁 trackId=t20 | 路由 `lyrics-view`<br>补丁 trackId=t20 | `LyricsMissingBlock onlineLyrics=false` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |

## 设置与均衡器（10）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **均衡器页**<br>`equalizer` | PC + Android | 路由 `equalizer` | 路由 `equalizer` | `pages.rs Equalizer / EqualizerScreen.kt` | PC: `reference/pc/18-equalizer.jpg`<br>手机: `reference/android/53-equalizer-zh.jpg` | 默认 |
| **设置分类首页**<br>`settings` | 仅 Android | 路由 `settings` | 路由 `settings` | `SettingsScreen SettingsCategoryList` | 手机: `reference/android/46-settings-home-zh.jpg` | 默认 |
| **设置 · 通用/外观**<br>`settings-general` | PC + Android | 路由 `settings` | 路由 `settings` | `pages.rs SettingsTab::General / SettingsScreen General` | PC: `reference/pc/24-settings-general.jpg`<br>手机: `reference/android/47-settings-general-zh.jpg` | 默认 |
| **设置 · 曲库**<br>`settings-library` | PC + Android | 路由 `settings` | 路由 `settings` | `SettingsTab::Library / SettingsCategory.Library` | PC: `reference/pc/25-settings-library.jpg`<br>手机: `reference/android/48-settings-library-zh.jpg` | 默认 |
| **设置 · 播放**<br>`settings-playback` | 仅 Android | 路由 `settings` | 路由 `settings` | `SettingsCategory.Playback` | 手机: `reference/android/49-settings-playback-zh.jpg` | 默认 |
| **设置 · 歌词（含修复后中文）**<br>`settings-lyrics` | PC + Android | 路由 `settings` | 路由 `settings` | `SettingsTab::Lyrics / SettingsCategory.Lyrics` | PC: `reference/pc/26-settings-lyrics-raw-defect.jpg`<br>手机: `reference/android/50-settings-lyrics-zh.jpg` | 默认 |
| **设置 · 桌面集成**<br>`settings-desktop` | 仅 PC | 路由 `settings` | 路由 `settings` | `SettingsTab::Desktop` | PC: `reference/pc/27-settings-desktop.jpg` | 默认 |
| **R1 设置 · 系统与集成（悬浮/锁屏）**<br>`settings-system-r1`<br><small>R1 专属场景</small> | 仅 Android | 映射到对应 Baseline 原生设置/队列入口（不渲染 R1 专属组件） | 路由 `settings` | `R1 settings system category` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **设置 · 数据与备份**<br>`settings-data` | PC + Android | 路由 `settings` | 路由 `settings` | `SettingsTab::Data / SettingsCategory.Data` | PC: `reference/pc/28-settings-data.jpg`<br>手机: `reference/android/51-settings-data-zh.jpg` | 默认 |
| **关于与软件更新**<br>`about` | PC + Android | 路由 `about` | 路由 `about` | `SettingsTab::About / AboutScreen` | PC: `reference/pc/29-settings-about.jpg`<br>手机: `reference/android/52-settings-about-zh.jpg` | 默认 |

## 弹窗与面板（30）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **新建歌单弹窗**<br>`modal-new-playlist` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>`new-playlist` Dialog/Modal | 路由 `playlists`<br>`new-playlist` Dialog/Modal | `Modal::NewPlaylist / TextPromptDialog` | PC: `reference/pc/36-modal-new-playlist.jpg`<br>手机: `reference/android/27-new-playlist-dialog.jpg` | 默认 |
| **重命名歌单弹窗**<br>`modal-rename-playlist` | PC + Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>`rename-playlist` Dialog/Modal | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>`rename-playlist` Dialog/Modal | `Modal::RenamePlaylist / Rename dialog` | 手机: `reference/android/31c-rename-playlist-dialog-zh.jpg` | 默认 |
| **新建队列弹窗**<br>`modal-new-queue` | PC + Android | 路由 `queues`<br>`new-queue` Dialog/Modal | 路由 `queues`<br>`new-queue` Dialog/Modal | `Modal::NewQueue` | PC: `reference/pc/clean-modal-new-queue.jpg` | 默认 |
| **重命名队列弹窗**<br>`modal-rename-queue` | 仅 PC | 路由 `queues`<br>`rename-queue` Dialog/Modal | 路由 `queues`<br>`rename-queue` Dialog/Modal | `Modal::RenameQueue` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **添加到歌单（现状 AlertDialog vs R1 Sheet）**<br>`modal-add-to-playlist` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>添加到歌单 Dialog | 路由 `songs`<br>「添加到歌单」BottomSheet | `Modal::AddToPlaylist / AddToPlaylistSheet(AlertDialog)` | PC: `reference/pc/48-modal-add-to-playlist.jpg`<br>手机: `reference/android/17-batch-add-to-playlist-dialog.jpg` | 默认 |
| **向歌单添加歌曲**<br>`modal-add-songs` | PC + Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>添加歌曲 Dialog | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>「添加歌曲」BottomSheet | `Modal::AddSongsToPlaylist / AddSongsToPlaylistSheet` | PC: `reference/pc/49-modal-add-songs.jpg`<br>手机: `reference/android/31b-add-songs-alertdialog-zh.jpg` | 默认 |
| **装载歌单到队列**<br>`modal-load-queue` | 仅 PC | 路由 `queues`<br>`load-queue-from-playlist` Dialog/Modal | 路由 `queues`<br>`load-queue-from-playlist` Dialog/Modal | `Modal::LoadQueueFromPlaylist` | PC: `reference/pc/37-modal-load-queue.jpg` | 默认 |
| **添加书签 / 笔记**<br>`modal-bookmark` | PC + Android | 路由 `player`<br>`bookmark` Dialog/Modal | 路由 `player`<br>`bookmark` Dialog/Modal | `Modal::Bookmark / Bookmark dialog` | PC: `reference/pc/clean-modal-bookmark.jpg` | 默认 |
| **播放速度弹窗**<br>`modal-speed` | PC + Android | 路由 `player`<br>`speed` Dialog/Modal | 路由 `player`<br>`speed` Dialog/Modal | `Modal::Speed / SpeedDialog` | PC: `reference/pc/38-modal-speed.jpg`<br>手机: `reference/android/64-speed-dialog-zh.jpg` | 默认 |
| **睡眠定时弹窗**<br>`modal-sleep` | PC + Android | 路由 `player`<br>`sleep-timer` Dialog/Modal | 路由 `player`<br>`sleep-timer` Dialog/Modal | `Modal::SleepTimer / SleepDialog` | PC: `reference/pc/39-modal-sleep.jpg`<br>手机: `reference/android/65-sleep-dialog-zh.jpg` | 默认 |
| **批量编辑标签弹窗（PC）**<br>`modal-tag-editor` | 仅 PC | 路由 `songs`<br>`tag-editor` Dialog/Modal | 路由 `songs`<br>`tag-editor` Dialog/Modal | `Modal::TagEditor` | PC: `reference/pc/40-modal-tag.jpg` | 默认 |
| **编辑歌词弹窗（PC）**<br>`modal-lyrics-editor` | 仅 PC | 路由 `songs`<br>`lyrics-editor` Dialog/Modal | 路由 `songs`<br>`lyrics-editor` Dialog/Modal | `Modal::LyricsEditor` | PC: `reference/pc/41-modal-lyrics-editor.jpg` | 默认 |
| **歌词搜索（本地样例候选）**<br>`lyrics-search` | PC + Android | 路由 `player`<br>歌词搜索全屏 Dialog（Baseline 真相） | 路由 `player`<br>歌词搜索 BottomSheet（候选/预览） | `Modal::LyricsSearch / LyricsSearchDialog` | 手机: `reference/android/72-lyrics-search-dialog-offline-zh.jpg` | 默认 |
| **歌词搜索 · 断网请求失败态**<br>`lyrics-search-offline-fail` | 仅 Android | 路由 `lyrics-view`<br>`lyrics-search` Dialog/Modal | 路由 `lyrics-view`<br>歌词搜索 BottomSheet（失败态） | `LyricsSearchDialog provider failure` | 手机: `reference/android/72-lyrics-search-dialog-offline-zh.jpg` | 默认 |
| **夸克链接弹窗（初始）**<br>`modal-quark-empty` | 仅 PC | 路由 `songs`<br>`quark-link` Dialog/Modal | 路由 `songs`<br>`quark-link` Dialog/Modal | `Modal::QuarkLink` | PC: `reference/pc/42-modal-quark-empty.jpg` | 默认 |
| **夸克链接本地解码结果**<br>`modal-quark-result` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>`quark-link` Dialog/Modal | 路由 `songs`<br>`quark-link` Dialog/Modal | `quark_link.rs parse_quark_input` | PC: `reference/pc/43-modal-quark-result.jpg` | 默认 |
| **夸克 /dp/ Base64 链接解码**<br>`modal-quark-dp-base64` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>`quark-link` Dialog/Modal | 路由 `songs`<br>`quark-link` Dialog/Modal | `quark_link.rs /dp/ decode` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **删除歌曲（保留本地文件）**<br>`delete-keep` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>`delete-song` Dialog/Modal | 路由 `songs`<br>`delete-song` Dialog/Modal | `Modal::DeleteSong / DeleteSongDialog` | PC: `reference/pc/75-modal-delete-song-keep.jpg`<br>手机: `reference/android/60-delete-song-dialog-zh.jpg` | 默认 |
| **删除歌曲（永久删文件）**<br>`delete-file` | PC + Android | 路由 `home（对应 homeSection/libraryTab 分区）`<br>`delete-song` Dialog/Modal | 路由 `songs`<br>`delete-song` Dialog/Modal | `Modal::DeleteSong delete_file=true` | PC: `reference/pc/76-modal-delete-song-file.jpg`<br>手机: `reference/android/61-delete-song-dialog-file-checked-zh.jpg` | 默认 |
| **删除歌单确认框**<br>`modal-confirm-delete-pl` | PC + Android | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>`confirm` Dialog/Modal | 路由 `playlist-detail`<br>参数 `{"detailId": 101}`<br>`confirm` Dialog/Modal | `Confirm Dialog` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **重复歌曲弹窗（PC）**<br>`duplicates-modal` | 仅 PC | 路由 `settings`<br>`duplicates` Dialog/Modal | 路由 `settings`<br>`duplicates` Dialog/Modal | `Modal::Duplicates` | PC: `reference/pc/46-modal-duplicates.jpg` | 默认 |
| **失效文件弹窗（PC）**<br>`missing-modal` | 仅 PC | 路由 `settings`<br>`missing` Dialog/Modal | 路由 `settings`<br>`missing` Dialog/Modal | `Modal::MissingFiles` | PC: `reference/pc/47-modal-missing.jpg` | 默认 |
| **失效文件 · 选择替代文件弹窗**<br>`missing-relink-dialog` | 仅 Android | 路由 `missing`<br>`relink-missing` Dialog/Modal | 路由 `missing`<br>`relink-missing` Dialog/Modal | `MissingFilesScreen relink dialog` | 手机: `reference/android/56-missing-relink-dialog.jpg` | 默认 |
| **关于此版本弹窗（PC）**<br>`modal-about-pc` | 仅 PC | 路由 `settings`<br>`about` Dialog/Modal | 路由 `settings`<br>`about` Dialog/Modal | `Modal::About` | PC: `reference/pc/44-modal-about.jpg` | 默认 |
| **键盘快捷键弹窗（PC）**<br>`modal-shortcuts-pc` | 仅 PC | 路由 `settings`<br>`shortcuts` Dialog/Modal | 路由 `settings`<br>`shortcuts` Dialog/Modal | `Modal::Shortcuts` | PC: `reference/pc/45-modal-shortcuts.jpg` | 默认 |
| **悬浮歌词颜色选择对话框**<br>`color-picker-modal` | 仅 Android | 路由 `settings`<br>`color-picker` Dialog/Modal | 路由 `settings`<br>`color-picker` Dialog/Modal | `LyricsColorDialog` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **恢复备份确认框**<br>`restore-backup-confirm` | 仅 Android | 路由 `settings` | 路由 `settings` | `SettingsScreen pendingRestore dialog` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **当前播放队列 BottomSheet**<br>`queue-bottom-sheet` | 仅 Android | 路由 `player`<br>BottomSheet `queue` | 路由 `player`<br>BottomSheet `queue` | `Components.kt QueueSheet (ModalBottomSheet)` | 手机: `reference/android/67-queue-bottom-sheet-zh.jpg` | 默认 |
| **队列 BottomSheet · 编辑态**<br>`queue-sheet-editing` | 仅 Android | 路由 `player`<br>BottomSheet `queue` | 路由 `player`<br>BottomSheet `queue` | `QueueSheet edit mode` | 手机: `reference/android/68-queue-sheet-editing-zh.jpg` | 默认 |
| **R1 工具 BottomSheet（聚合全部功能）**<br>`tools-bottom-sheet-r1`<br><small>R1 专属场景</small> | 仅 Android | 等价原生入口：播放器右上角 14 项 `player-overflow` 菜单 | 路由 `player`<br>BottomSheet `tools` | `R1 Tools aggregation sheet` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |

## 主题皮肤（11）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **Classic 浅色**<br>`theme-classic-light` | PC + Android | 补丁 pack=classic, theme=light, accent=ember | 补丁 pack=classic, theme=light, accent=ember | `theme.rs light / Theme.kt light` | PC: `reference/pc/50-theme-classic-light.jpg`<br>手机: `reference/android/74-library-en-light.jpg` | 默认 |
| **Classic 纯黑**<br>`theme-classic-black` | PC + Android | 补丁 pack=classic, theme=black | 补丁 pack=classic, theme=black | `ThemeMode::Black` | PC: `reference/pc/51-theme-classic-black.jpg`<br>手机: `reference/android/75-songs-en-black.jpg` | 默认 |
| **提瓦特皮肤（Genshin）**<br>`theme-genshin` | PC + Android | 补丁 pack=genshin, theme=light | 补丁 pack=genshin, theme=light | `ThemePack Genshin` | PC: `reference/pc/52-theme-genshin-songs.jpg`<br>手机: `reference/android/76-genshin-home.jpg` | 默认 |
| **提瓦特皮肤 · 播放页**<br>`theme-genshin-player` | 仅 PC | 路由 `player`<br>补丁 pack=genshin | 路由 `player`<br>补丁 pack=genshin | `PlayerTheme Genshin` | PC: `reference/pc/53-theme-genshin-player.jpg` | 默认 |
| **新艾利都皮肤（ZZZ）**<br>`theme-zzz` | PC + Android | 补丁 pack=zzz, theme=dark | 补丁 pack=zzz, theme=dark | `ThemePack Zzz` | PC: `reference/pc/54-theme-zzz-songs.jpg`<br>手机: `reference/android/77-zzz-songs.jpg` | 默认 |
| **新艾利都皮肤 · 播放页**<br>`theme-zzz-player` | 仅 PC | 路由 `player`<br>补丁 pack=zzz | 路由 `player`<br>补丁 pack=zzz | `PlayerTheme Zzz` | PC: `reference/pc/55-theme-zzz-player.jpg` | 默认 |
| **霓虹皮肤（Neon）**<br>`theme-neon` | PC + Android | 补丁 pack=neon, theme=dark | 补丁 pack=neon, theme=dark | `ThemePack Neon` | PC: `reference/pc/56-theme-neon-songs.jpg`<br>手机: `reference/android/78-neon-player.jpg` | 默认 |
| **霓虹皮肤 · 播放页**<br>`theme-neon-player` | 仅 PC | 路由 `player`<br>补丁 pack=neon | 路由 `player`<br>补丁 pack=neon | `PlayerTheme Neon` | PC: `reference/pc/57-theme-neon-player.jpg` | 默认 |
| **简约 · 轻松皮肤（Soft）**<br>`theme-soft` | PC + Android | 补丁 pack=soft, theme=light | 补丁 pack=soft, theme=light | `ThemePack Soft` | PC: `reference/pc/58-theme-soft-songs.jpg`<br>手机: `reference/android/79-soft-home.jpg` | 默认 |
| **Soft 皮肤 · 播放页**<br>`theme-soft-player` | 仅 PC | 路由 `player`<br>补丁 pack=soft | 路由 `player`<br>补丁 pack=soft | `PlayerTheme Soft` | PC: `reference/pc/59-theme-soft-player.jpg` | 默认 |
| **自定义壁纸皮肤（Custom）**<br>`theme-custom-wallpaper` | PC + Android | 补丁 pack=custom, theme=dark | 补丁 pack=custom, theme=dark | `ThemePack Custom` | PC: `reference/pc/60-theme-custom-wallpaper.jpg`<br>手机: `reference/android/80-custom-wallpaper-home.jpg` | 默认 |

## 伴随窗与系统（6）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **PC 迷你播放器（含实测白标题条）**<br>`pc-mini-player` | 仅 PC | 路由 `mini-player` | 路由 `mini-player` | `companion.rs render_mini` | PC: 本地未打包隐私原图 `base/app/checks/ui-html-lab/reference/pc/clean-02-mini-player-current.png` | 默认 |
| **PC 迷你播放器（无边框纯卡片）**<br>`pc-mini-player-clean` | 仅 PC | 路由 `mini-player` | 路由 `mini-player` | `companion.rs render_mini borderless` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **PC 桌面歌词 · 解锁工具条**<br>`pc-dl-unlocked` | 仅 PC | 路由 `desktop-lyrics`<br>补丁 desktopLyrics=True, desktopLyricsLocked=False | 路由 `desktop-lyrics`<br>补丁 desktopLyrics=True, desktopLyricsLocked=False | `companion.rs render_lyrics unlocked` | PC: 本地未打包隐私原图 `base/app/checks/ui-html-lab/reference/pc/clean-01-desktop-lyrics-unlocked.png` | 默认 |
| **PC 桌面歌词 · 锁定描边态**<br>`pc-dl-locked` | 仅 PC | 路由 `desktop-lyrics`<br>补丁 desktopLyrics=True, desktopLyricsLocked=True | 路由 `desktop-lyrics`<br>补丁 desktopLyrics=True, desktopLyricsLocked=True | `companion.rs locked + outline` | PC: 本地未打包隐私原图 `base/app/checks/ui-html-lab/reference/pc/clean-03-desktop-lyrics-locked.png` | 默认 |
| **PC 桌面歌词 · 悬停解锁胶囊**<br>`pc-dl-unlock-puck` | 仅 PC | 路由 `desktop-lyrics`<br>补丁 desktopLyrics=True, desktopLyricsLocked=True | 路由 `desktop-lyrics`<br>补丁 desktopLyrics=True, desktopLyricsLocked=True | `render_lyrics_unlock puck` | PC: 本地未打包隐私原图 `base/app/checks/ui-html-lab/reference/pc/clean-04-desktop-lyrics-hover-unlock.png` | 默认 |
| **PC 系统托盘与 SMTC 示意**<br>`pc-tray-smtc` | 仅 PC | 路由 `smtc` | 路由 `smtc` | `desktop.rs tray / SMTC` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |

## Android 外围与权限（10）

| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |
| --- | --- | --- | --- | --- | --- | --- |
| **音频权限请求页**<br>`permission-prompt` | 仅 Android | 路由 `permission-request`<br>补丁 perm=granted | 路由 `permission-request`<br>补丁 perm=granted | `MainActivity PermissionScreen` | 手机: `reference/android/00-permission-request-en.jpg` | 默认 |
| **系统音频权限弹窗**<br>`permission-system-dialog` | 仅 Android | 路由 `permission-request`<br>补丁 perm=granted | 路由 `permission-request`<br>补丁 perm=granted | `READ_MEDIA_AUDIO system dialog mock` | 手机: `reference/android/01-system-audio-permission-dialog.jpg` | 默认 |
| **音频权限被拒绝页**<br>`permission-denied` | 仅 Android | 路由 `permission-denied`<br>补丁 perm=denied | 路由 `permission-denied`<br>补丁 perm=denied | `PermissionScreen denied=true` | 手机: `reference/android/02-permission-denied-en.jpg` | 默认 |
| **悬浮歌词需悬浮窗权限提示**<br>`overlay-permission-needed` | 仅 Android | 路由 `player`<br>补丁 floatingLyrics=False | 路由 `player`<br>补丁 floatingLyrics=False | `PlayerScreen overlayPermissionNeeded` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **锁屏播放界面（LockScreenActivity）**<br>`lockscreen` | 仅 Android | 路由 `lockscreen`<br>参数 `{"underlying": "keyguard"}`<br>补丁 lockRevealed=False | 路由 `lockscreen`<br>参数 `{"underlying": "keyguard"}`<br>补丁 lockRevealed=False | `LockScreenActivity / LockScreenScreen` | 手机: `reference/android/85-lock-screen-player-preview.jpg` | 默认 |
| **锁屏滑动后露出模拟系统锁屏**<br>`lockscreen-swipe-keyguard` | 仅 Android | 路由 `lockscreen`<br>参数 `{"underlying": "keyguard"}`<br>补丁 lockRevealed=True | 路由 `lockscreen`<br>参数 `{"underlying": "keyguard"}`<br>补丁 lockRevealed=True | `onUnlock = finish() (never bypasses keyguard); Baseline swipe-up / R1 left-or-right horizontal swipe` | —（R1 新设计或无独立参考图，直接并排看 HTML） | 默认 |
| **悬浮歌词 · 未锁定（桌面之上）**<br>`floating-unlocked` | 仅 Android | 路由 `floating-lyrics`<br>补丁 floatingLyrics=True, floatingLyricsLocked=False | 路由 `floating-lyrics`<br>补丁 floatingLyrics=True, floatingLyricsLocked=False | `FloatingLyricsOverlay unlocked` | 手机: `reference/android/87-floating-lyrics-unlocked-over-launcher.jpg` | 默认 |
| **悬浮歌词 · 锁定态**<br>`floating-locked` | 仅 Android | 路由 `floating-lyrics`<br>补丁 floatingLyrics=True, floatingLyricsLocked=True | 路由 `floating-lyrics`<br>补丁 floatingLyrics=True, floatingLyricsLocked=True | `FloatingLyricsOverlay locked` | 手机: `reference/android/88-floating-lyrics-locked-over-launcher.jpg` | 默认 |
| **系统媒体通知与通知栏**<br>`media-notification` | 仅 Android | 路由 `notification` | 路由 `notification` | `PlaybackService MediaStyle notification` | 手机: `reference/android/84-media-notification-card.jpg` | 默认 |
| **主屏 4×2 小部件**<br>`home-widget` | 仅 Android | 路由 `widget` | 路由 `widget` | `widget_lilt.xml / LiltWidgetProvider` | 手机: `reference/android/90-widget-on-home-screen.jpg` | 默认 |
