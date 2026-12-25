/* Canonical scene catalog shared by index.html page map and Playwright verification.
 * Every scene has canonical route/patch/modal/sheet/menu specs applied identically
 * on Baseline and R1 so side-by-side comparisons land on the same logical screen. */
(function () {
  'use strict';

  const SCENES = [
    // ===== PC pages (and cross-platform where shared) =====
    { id: 'pc-home-folders', platforms: ['pc'], group: '页面与浏览', zh: '文件夹 / 首页', en: 'Folders / Home', route: 'folders', refPC: '02-folders-default-zh', refR1Route: 'home', anchor: 'pages.rs folders_page / PC R1 首页' },
    { id: 'home-dashboard', platforms: ['android'], group: '页面与浏览', zh: '首页仪表盘', en: 'Home dashboard', route: 'home', refAndroid: '10-home-dashboard-zh', anchor: 'HomeScreen.kt HomeDashboard' },
    { id: 'home-scrolled', platforms: ['android'], group: '页面与浏览', zh: '首页下滚（排行榜/最近添加）', en: 'Home scrolled', route: 'home', patch: { scrollHome: true }, refAndroid: '11-home-dashboard-scrolled-zh', anchor: 'HomeScreen.kt HomeDashboard LazyColumn' },
    { id: 'playlists', platforms: ['pc', 'android'], group: '页面与浏览', zh: '歌单列表', en: 'Playlists', route: 'playlists', refPC: '03-playlists', refAndroid: '26-playlists-section-zh', anchor: 'pages.rs playlists_page / HomeScreen PlaylistBrowser' },
    { id: 'songs', platforms: ['pc', 'android'], group: '页面与浏览', zh: '歌曲列表', en: 'Songs library', route: 'songs', refPC: '04-songs', refAndroid: '14-library-songs-zh', anchor: 'common.rs SongTable / LibraryScreens SongListSection' },
    { id: 'favorites', platforms: ['pc', 'android'], group: '页面与浏览', zh: '我喜欢（有数据）', en: 'Favorites', route: 'favorites', refPC: '05-favorites-zh', refAndroid: '12-favorites-zh', anchor: 'pages.rs favorites / LibraryScreens Favorites' },
    { id: 'favorites-empty', platforms: ['pc', 'android'], group: '状态与异常', zh: '我喜欢（空状态）', en: 'Favorites empty', route: 'favorites', patch: { emptyFavorites: true }, refPC: '06-favorites-empty', anchor: 'EmptyState Favorites' },
    { id: 'albums', platforms: ['pc', 'android'], group: '页面与浏览', zh: '专辑浏览', en: 'Albums', route: 'albums', refPC: '07-albums', refAndroid: '18-library-albums-grid', anchor: 'common.rs album_grid / AlbumLibraryList' },
    { id: 'artists', platforms: ['pc', 'android'], group: '页面与浏览', zh: '艺术家列表', en: 'Artists', route: 'artists', refPC: '09-artists', refAndroid: '19-library-artists', anchor: 'common.rs artist_list / ArtistLibraryList' },
    { id: 'album-detail', platforms: ['pc', 'android'], group: '详情页', zh: '专辑详情', en: 'Album detail', route: 'album-detail', navParams: { albumName: '夜航西飞', artist: '林岚' }, refPC: '08-album-detail', refAndroid: '25-album-detail-zh', anchor: 'common.rs album_detail / LibraryDetailScreens' },
    { id: 'artist-detail', platforms: ['pc', 'android'], group: '详情页', zh: '艺术家详情', en: 'Artist detail', route: 'artist-detail', navParams: { artistName: '林岚' }, refPC: '10-artist-detail', refAndroid: '38-artist-detail-zh', anchor: 'common.rs artist_detail / LibraryDetailScreens' },
    { id: 'playlist-detail', platforms: ['pc', 'android'], group: '详情页', zh: '歌单详情', en: 'Playlist detail', route: 'playlist-detail', navParams: { detailId: 101 }, refPC: '13-playlist-detail', refAndroid: '28-playlist-detail-zh', anchor: 'pages.rs playlist_detail / PlaylistScreen' },
    { id: 'playlist-selecting', platforms: ['android'], group: '详情页', zh: '歌单多选态', en: 'Playlist multi-select', route: 'playlist-detail', navParams: { detailId: 101 }, patch: { selectionMode: true, selectedCount: 2 }, refAndroid: '30-playlist-selecting-zh', anchor: 'PlaylistScreen selecting' },
    { id: 'playlist-undo-snackbar', platforms: ['android'], group: '详情页', zh: '歌单批量移除 + 撤销条', en: 'Playlist undo snackbar', route: 'playlist-detail', navParams: { detailId: 101 }, patch: { showUndoToast: true }, refAndroid: '30b-playlist-remove-undo-snackbar', anchor: 'PlaylistScreen Snackbar Undo' },
    { id: 'playlist-reorder', platforms: ['pc', 'android'], group: '详情页', zh: '歌单调整顺序', en: 'Playlist reorder', route: 'playlist-detail', navParams: { detailId: 101 }, patch: { reorderMode: true }, refAndroid: '31-playlist-reordering-zh', anchor: 'PlaylistScreen reordering' },
    { id: 'queues', platforms: ['pc', 'android'], group: '队列', zh: '队列页 / 命名队列', en: 'Queues', route: 'queues', refPC: '11-queues', refAndroid: '35-queues-screen-zh', anchor: 'pages.rs queues_page / QueuesScreen' },
    { id: 'queue-detail', platforms: ['pc', 'android'], group: '队列', zh: '队列详情', en: 'Queue detail', route: 'queue-detail', navParams: { detailId: 201 }, refPC: '12-queue-detail', refAndroid: '36-queue-detail-zh', anchor: 'pages.rs queue_detail / QueueDetailScreen' },
    { id: 'queue-reorder', platforms: ['pc', 'android'], group: '队列', zh: '队列调整顺序', en: 'Queue reorder', route: 'queue-detail', navParams: { detailId: 201 }, patch: { reorderMode: true }, refAndroid: '37-queue-reordering-zh', anchor: 'QueueDetailScreen reordering' },
    { id: 'queues-live-seg', platforms: ['android'], group: '队列', zh: 'R1 队列中枢 · 当前队列段', en: 'R1 Queue hub live tab', route: 'queues-hub', patch: { queuesHubSeg: 'live' }, r1Only: true, anchor: 'R1 mobile queues-hub segment' },
    { id: 'leaderboard', platforms: ['pc', 'android'], group: '页面与浏览', zh: '排行榜与听歌统计', en: 'Leaderboard & stats', route: 'leaderboard', refPC: '14-leaderboard', refAndroid: '21-library-leaderboard', anchor: 'pages.rs MostPlayed / LibraryScreens MostPlayed' },
    { id: 'recent', platforms: ['pc', 'android'], group: '页面与浏览', zh: '最近添加', en: 'Recently added', route: 'recent', refPC: '15-recent', refAndroid: '20-library-recent', anchor: 'pages.rs Recent / LibraryScreens Recent' },
    { id: 'history', platforms: ['pc', 'android'], group: '页面与浏览', zh: '播放历史', en: 'History', route: 'history', refPC: '16-history', refAndroid: '22-library-history', anchor: 'pages.rs History / LibraryScreens History' },
    { id: 'bookmarks', platforms: ['pc', 'android'], group: '页面与浏览', zh: '书签与笔记', en: 'Bookmarks', route: 'bookmarks', refPC: '17-bookmarks', refAndroid: '23-library-bookmarks', anchor: 'pages.rs bookmarks_page / BookmarkSection' },
    { id: 'folders-sub', platforms: ['pc', 'android'], group: '页面与浏览', zh: '文件夹浏览（嵌套目录）', en: 'Folders nested', route: 'folders', patch: { folderPath: '华语' }, refPC: 'clean-folder-nested', refAndroid: '33-folders-nested', anchor: 'pages.rs folder tree / HomeScreen FolderBrowser' },
    { id: 'sort-menu', platforms: ['pc', 'android'], group: '菜单与下拉', zh: '排序下拉菜单', en: 'Sort menu', route: 'songs', menu: { kind: 'sort' }, refPC: '20-sort-menu-open', refAndroid: '15-library-sort-menu-zh', anchor: 'common.rs sort ComboBox / SortMenu' },
    { id: 'multiselect', platforms: ['pc', 'android'], group: '页面与浏览', zh: '歌曲多选操作栏', en: 'Multi-select bar', route: 'songs', patch: { selectionMode: true, selectedCount: 3 }, refAndroid: '16-library-multiselect-bar-zh', anchor: 'common.rs selection_bar / LibraryScreens selection' },
    { id: 'row-more-menu', platforms: ['pc', 'android'], group: '菜单与下拉', zh: '歌曲行 ··· 菜单', en: 'Song row menu', route: 'songs', menu: { kind: 'song-row', key: 't11' }, refPC: '73-row-more-menu', refAndroid: '58-song-row-menu-zh', anchor: 'common.rs MenuAction / Components.kt DropdownMenu' },

    // Search
    { id: 'search-history', platforms: ['android'], group: '搜索与夸克', zh: '搜索历史 / 聚焦态', en: 'Search history', route: 'search', patch: { searchQuery: '' }, refAndroid: '39-search-history-autofocus', anchor: 'SearchScreen.kt mode 0' },
    { id: 'search-results', platforms: ['pc', 'android'], group: '搜索与夸克', zh: '搜索结果（高亮）', en: 'Search results', route: 'search', patch: { searchQuery: '晚风' }, refPC: '21-search-overview', refAndroid: '40-search-results-highlighted', anchor: 'pages.rs search_page / SearchScreen' },
    { id: 'search-empty', platforms: ['pc', 'android'], group: '搜索与夸克', zh: '搜索无结果', en: 'Search no matches', route: 'search', patch: { searchQuery: 'zzzz-no-match' }, refPC: '22-search-no-results', refAndroid: '41-search-no-matches', anchor: 'SearchScreen no matches' },
    { id: 'search-albums-group', platforms: ['pc'], group: '搜索与夸克', zh: '搜索分组：专辑', en: 'Search group albums', route: 'search', patch: { searchQuery: 'a', searchGroup: 'albums' }, refPC: '23-search-group-albums', anchor: 'pages.rs SearchGroup::Albums' },
    { id: 'quark-offline', platforms: ['android'], group: '搜索与夸克', zh: '夸克在线找歌（WebView 状态）', en: 'Quark finder', route: 'quark-finder', refAndroid: '42-quark-finder-offline-connecting', anchor: 'QuarkFinderScreen.kt' },

    // Player & Lyrics
    { id: 'player', platforms: ['pc', 'android'], group: '播放与歌词', zh: '全屏播放页（暂停）', en: 'Player (paused)', route: 'player', patch: { playing: false, position: 23.4, playerTabPC: 'lyrics' }, refPC: '31-now-wide-paused', refAndroid: '62-player-screen-zh', anchor: 'now_playing.rs / PlayerScreen.kt' },
    { id: 'player-playing', platforms: ['pc', 'android'], group: '播放与歌词', zh: '播放中（频谱动态）', en: 'Player playing', route: 'player', patch: { playing: true, position: 25.2, playerTabPC: 'lyrics' }, refPC: '30-now-wide-playing', anchor: 'now_playing spectrum / PlayerScreen SpectrumVisualizer' },
    { id: 'pc-now-details', platforms: ['pc'], group: '播放与歌词', zh: 'PC 播放页 · 详情页签', en: 'Now playing details pane', route: 'player', patch: { playerTabPC: 'details' }, refPC: '32-now-details', anchor: 'now_playing.rs Details pane' },
    { id: 'pc-now-single-col', platforms: ['pc'], group: '播放与歌词', zh: 'PC 播放页 · 单列紧凑态', en: 'Now playing single column', route: 'player', patch: { playerTabPC: 'lyrics' }, viewportHint: { width: 720, height: 540 }, refPC: '34-now-min-720x540', anchor: 'now_playing.rs compact_header (<840 content width)' },
    { id: 'pc-queue-drawer', platforms: ['pc'], group: '播放与歌词', zh: 'PC 队列抽屉', en: 'PC queue drawer', route: 'songs', patch: { queueDrawer: true }, refPC: '35-queue-drawer', anchor: 'shell.rs queue_overlay' },
    { id: 'player-overflow-menu', platforms: ['android'], group: '菜单与下拉', zh: '播放器溢出菜单（14 项）', en: 'Player overflow menu', route: 'player', menu: { kind: 'player-overflow' }, refAndroid: '63-player-overflow-menu-zh', anchor: 'PlayerScreen.kt DropdownMenu' },
    { id: 'lyrics-viewer', platforms: ['android'], group: '播放与歌词', zh: '全屏歌词查看器 (lyrics-view)', en: 'Lyrics viewer', route: 'lyrics-view', refAndroid: '69-fullscreen-lyrics-viewer-zh', anchor: 'LyricsPlayerScreen.kt' },
    { id: 'lyrics-viewer-pc-tab', platforms: ['pc'], group: '播放与歌词', zh: '歌词阅读页签（PC）', en: 'Lyrics pane (PC)', route: 'player', patch: { playerTabPC: 'lyrics', position: 30.5 }, refPC: '31-now-wide-paused', anchor: 'now_playing right_pane Lyrics' },
    { id: 'lyrics-editor-page', platforms: ['android'], group: '播放与歌词', zh: '歌词编辑器路由 (lyrics/{id})', en: 'Lyrics editor screen', route: 'lyrics-edit', refAndroid: '70-lyrics-editor-zh', anchor: 'LyricsScreen.kt' },
    { id: 'lyrics-editor-scrolled', platforms: ['android'], group: '播放与歌词', zh: '歌词编辑器 · 时间校准与预览', en: 'Lyrics editor offset preview', route: 'lyrics-edit', patch: { scrollBottomEditor: true }, refAndroid: '70b-lyrics-editor-offset-preview-zh', anchor: 'LyricsScreen Timing and preview' },
    { id: 'lyrics-not-found', platforms: ['android'], group: '播放与歌词', zh: '歌词状态：未找到 (t20)', en: 'Lyrics not found', route: 'lyrics-view', patch: { trackId: 't20' }, refAndroid: '73a-lyrics-not-found-zh', anchor: 'LyricsMissingBlock NOT_FOUND' },
    { id: 'lyrics-ambiguous', platforms: ['android'], group: '播放与歌词', zh: '歌词状态：多版本待选 (t23)', en: 'Lyrics ambiguous', route: 'lyrics-view', patch: { trackId: 't23' }, anchor: 'LyricsMissingBlock AMBIGUOUS' },
    { id: 'lyrics-error', platforms: ['android'], group: '播放与歌词', zh: '歌词状态：获取失败 (t24)', en: 'Lyrics fetch error', route: 'lyrics-view', patch: { trackId: 't24' }, refAndroid: '73c-lyrics-fetch-error-zh', anchor: 'LyricsMissingBlock ERROR' },
    { id: 'lyrics-instrumental', platforms: ['android'], group: '播放与歌词', zh: '歌词状态：纯音乐 (t25)', en: 'Lyrics instrumental', route: 'lyrics-view', patch: { trackId: 't25' }, refAndroid: '73b-lyrics-instrumental-zh', anchor: 'LyricsMissingBlock INSTRUMENTAL' },
    { id: 'lyrics-offline-off', platforms: ['android'], group: '播放与歌词', zh: '歌词状态：在线歌词已关闭', en: 'Online lyrics off state', route: 'lyrics-view', patch: { trackId: 't20', onlineLyrics: false }, anchor: 'LyricsMissingBlock onlineLyrics=false' },

    // Equalizer & tools & settings
    { id: 'equalizer', platforms: ['pc', 'android'], group: '设置与均衡器', zh: '均衡器页', en: 'Equalizer', route: 'equalizer', refPC: '18-equalizer', refAndroid: '53-equalizer-zh', anchor: 'pages.rs Equalizer / EqualizerScreen.kt' },
    { id: 'settings', platforms: ['android'], group: '设置与均衡器', zh: '设置分类首页', en: 'Settings root', route: 'settings', patch: { settingsCategoryAndroid: 'Home' }, refAndroid: '46-settings-home-zh', anchor: 'SettingsScreen SettingsCategoryList' },
    { id: 'settings-general', platforms: ['pc', 'android'], group: '设置与均衡器', zh: '设置 · 通用/外观', en: 'Settings Appearance', route: 'settings', settingsTabPC: 'General', settingsCategoryAndroid: 'General', settingsCatR1: 'appearance', refPC: '24-settings-general', refAndroid: '47-settings-general-zh', anchor: 'pages.rs SettingsTab::General / SettingsScreen General' },
    { id: 'settings-library', platforms: ['pc', 'android'], group: '设置与均衡器', zh: '设置 · 曲库', en: 'Settings Library', route: 'settings', settingsTabPC: 'Library', settingsCategoryAndroid: 'Library', settingsCatR1: 'library-scan', refPC: '25-settings-library', refAndroid: '48-settings-library-zh', anchor: 'SettingsTab::Library / SettingsCategory.Library' },
    { id: 'settings-playback', platforms: ['android'], group: '设置与均衡器', zh: '设置 · 播放', en: 'Settings Playback', route: 'settings', settingsCategoryAndroid: 'Playback', settingsCatR1: 'playback-audio', refAndroid: '49-settings-playback-zh', anchor: 'SettingsCategory.Playback' },
    { id: 'settings-lyrics', platforms: ['pc', 'android'], group: '设置与均衡器', zh: '设置 · 歌词（含修复后中文）', en: 'Settings Lyrics (fixed)', route: 'settings', settingsTabPC: 'Lyrics', settingsCategoryAndroid: 'Lyrics', settingsCatR1: 'lyrics', refPC: '26-settings-lyrics-raw-defect', refAndroid: '50-settings-lyrics-zh', anchor: 'SettingsTab::Lyrics / SettingsCategory.Lyrics' },
    { id: 'settings-lyrics-raw', platforms: ['pc'], group: '状态与异常', zh: '设置 · 歌词乱码原始缺陷', en: 'Settings Lyrics raw ???? defect', route: 'settings', settingsTabPC: 'Lyrics', patch: { rawBugs: true }, refPC: '26-settings-lyrics-raw-defect', rawOnly: true, anchor: 'pages.rs:1915–2015 literal ????' },
    { id: 'settings-desktop', platforms: ['pc'], group: '设置与均衡器', zh: '设置 · 桌面集成', en: 'Settings Desktop', route: 'settings', settingsTabPC: 'Desktop', settingsCatR1: 'system', refPC: '27-settings-desktop', anchor: 'SettingsTab::Desktop' },
    { id: 'settings-system-r1', platforms: ['android'], group: '设置与均衡器', zh: 'R1 设置 · 系统与集成（悬浮/锁屏）', en: 'R1 System integration', route: 'settings', settingsCatR1: 'system', r1Only: true, anchor: 'R1 settings system category' },
    { id: 'settings-data', platforms: ['pc', 'android'], group: '设置与均衡器', zh: '设置 · 数据与备份', en: 'Settings Data', route: 'settings', settingsTabPC: 'Data', settingsCategoryAndroid: 'Data', settingsCatR1: 'data', refPC: '28-settings-data', refAndroid: '51-settings-data-zh', anchor: 'SettingsTab::Data / SettingsCategory.Data' },
    { id: 'about', platforms: ['pc', 'android'], group: '设置与均衡器', zh: '关于与软件更新', en: 'About & updates', route: 'about', refPC: '29-settings-about', refAndroid: '52-settings-about-zh', anchor: 'SettingsTab::About / AboutScreen' },
    { id: 'folder-rules', platforms: ['android'], group: '页面与浏览', zh: '文件夹规则页', en: 'Folder rules', route: 'rules', refAndroid: '54-folder-rules-zh', anchor: 'RulesScreen.kt' },
    { id: 'missing-page', platforms: ['android'], group: '页面与浏览', zh: '失效文件页', en: 'Missing files screen', route: 'missing', refAndroid: '55-missing-files-zh', anchor: 'MissingFilesScreen.kt' },
    { id: 'duplicates-page', platforms: ['android'], group: '页面与浏览', zh: '重复歌曲页', en: 'Duplicates screen', route: 'duplicates', refAndroid: '57-duplicates-zh', anchor: 'DuplicatesScreen.kt' },
    { id: 'tag-editor-page', platforms: ['android'], group: '页面与浏览', zh: '标签编辑页 (tags/{id})', en: 'Tag editor screen', route: 'tags', refAndroid: '59-tag-editor-zh', anchor: 'TagEditorScreen.kt' },

    // Modals / Sheets / Dialogs
    { id: 'modal-new-playlist', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '新建歌单弹窗', en: 'New playlist dialog', route: 'playlists', modal: { kind: 'new-playlist', data: { name: '', keys: [] } }, refPC: '36-modal-new-playlist', refAndroid: '27-new-playlist-dialog', anchor: 'Modal::NewPlaylist / TextPromptDialog' },
    { id: 'modal-rename-playlist', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '重命名歌单弹窗', en: 'Rename playlist', route: 'playlist-detail', navParams: { detailId: 101 }, modal: { kind: 'rename-playlist', data: { id: 101, name: '夜里循环 · Late Night' } }, refAndroid: '31c-rename-playlist-dialog-zh', anchor: 'Modal::RenamePlaylist / Rename dialog' },
    { id: 'modal-new-queue', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '新建队列弹窗', en: 'New queue dialog', route: 'queues', modal: { kind: 'new-queue', data: { name: '', keys: ['t11', 't12'] } }, refPC: 'clean-modal-new-queue', anchor: 'Modal::NewQueue' },
    { id: 'modal-rename-queue', platforms: ['pc'], group: '弹窗与面板', zh: '重命名队列弹窗', en: 'Rename queue dialog', route: 'queues', modal: { kind: 'rename-queue', data: { id: 201, name: '当前播放 · 全部精选' } }, anchor: 'Modal::RenameQueue' },
    { id: 'modal-add-to-playlist', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '添加到歌单（现状 AlertDialog vs R1 Sheet）', en: 'Add to playlist', route: 'songs', modalOrSheetAddToPl: true, modalData: { keys: ['t11', 't12'] }, refPC: '48-modal-add-to-playlist', refAndroid: '17-batch-add-to-playlist-dialog', anchor: 'Modal::AddToPlaylist / AddToPlaylistSheet(AlertDialog)' },
    { id: 'modal-add-songs', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '向歌单添加歌曲', en: 'Add songs to playlist', route: 'playlist-detail', navParams: { detailId: 101 }, modalOrSheetAddSongs: true, modalData: { playlistId: 101, query: '', selected: ['t11'] }, refPC: '49-modal-add-songs', refAndroid: '31b-add-songs-alertdialog-zh', anchor: 'Modal::AddSongsToPlaylist / AddSongsToPlaylistSheet' },
    { id: 'modal-load-queue', platforms: ['pc'], group: '弹窗与面板', zh: '装载歌单到队列', en: 'Load playlist into queue', route: 'queues', modal: { kind: 'load-queue-from-playlist', data: { queueId: 201 } }, refPC: '37-modal-load-queue', anchor: 'Modal::LoadQueueFromPlaylist' },
    { id: 'modal-bookmark', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '添加书签 / 笔记', en: 'Bookmark dialog', route: 'player', modal: { kind: 'bookmark', data: { key: 't11', position: 23.4, note: '' } }, refPC: 'clean-modal-bookmark', anchor: 'Modal::Bookmark / Bookmark dialog' },
    { id: 'modal-speed', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '播放速度弹窗', en: 'Playback speed dialog', route: 'player', modal: { kind: 'speed', data: { value: 1.0 } }, refPC: '38-modal-speed', refAndroid: '64-speed-dialog-zh', anchor: 'Modal::Speed / SpeedDialog' },
    { id: 'modal-sleep', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '睡眠定时弹窗', en: 'Sleep timer dialog', route: 'player', modal: { kind: 'sleep-timer', data: {} }, refPC: '39-modal-sleep', refAndroid: '65-sleep-dialog-zh', anchor: 'Modal::SleepTimer / SleepDialog' },
    { id: 'modal-tag-editor', platforms: ['pc'], group: '弹窗与面板', zh: '批量编辑标签弹窗（PC）', en: 'Tag editor modal (PC)', route: 'songs', modal: { kind: 'tag-editor', data: { keys: ['t11', 't12'] } }, refPC: '40-modal-tag', anchor: 'Modal::TagEditor' },
    { id: 'modal-lyrics-editor', platforms: ['pc'], group: '弹窗与面板', zh: '编辑歌词弹窗（PC）', en: 'Edit lyrics modal (PC)', route: 'songs', modal: { kind: 'lyrics-editor', data: { key: 't11' } }, refPC: '41-modal-lyrics-editor', anchor: 'Modal::LyricsEditor' },
    { id: 'lyrics-search', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '歌词搜索（本地样例候选）', en: 'Lyrics search dialog', route: 'player', modalOrSheetLyricsSearch: true, modalData: { key: 't11' }, refAndroid: '72-lyrics-search-dialog-offline-zh', anchor: 'Modal::LyricsSearch / LyricsSearchDialog' },
    { id: 'lyrics-search-offline-fail', platforms: ['android'], group: '弹窗与面板', zh: '歌词搜索 · 断网请求失败态', en: 'Lyrics search offline failure', route: 'lyrics-view', modal: { kind: 'lyrics-search', data: { key: 't11', offlineFailed: true } }, refAndroid: '72-lyrics-search-dialog-offline-zh', anchor: 'LyricsSearchDialog provider failure' },
    { id: 'modal-quark-empty', platforms: ['pc'], group: '弹窗与面板', zh: '夸克链接弹窗（初始）', en: 'Quark modal empty', route: 'songs', modal: { kind: 'quark-link', data: { input: '', keyword: '' } }, refPC: '42-modal-quark-empty', anchor: 'Modal::QuarkLink' },
    { id: 'modal-quark-result', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '夸克链接本地解码结果', en: 'Quark local decode result', route: 'songs', modal: { kind: 'quark-link', data: { input: 'https://pan.quark.cn/s/abc123DEF?pwd=x7k2', keyword: '晚风经过旧车站' } }, refPC: '43-modal-quark-result', anchor: 'quark_link.rs parse_quark_input' },
    { id: 'modal-quark-dp-base64', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '夸克 /dp/ Base64 链接解码', en: 'Quark /dp/ Base64 decode', route: 'songs', modal: { kind: 'quark-link', data: { input: '__DP_SAMPLE__', keyword: '' } }, anchor: 'quark_link.rs /dp/ decode' },
    { id: 'delete-keep', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '删除歌曲（保留本地文件）', en: 'Delete song keep file', route: 'songs', modal: { kind: 'delete-song', data: { key: 't11', deleteFile: false } }, refPC: '75-modal-delete-song-keep', refAndroid: '60-delete-song-dialog-zh', anchor: 'Modal::DeleteSong / DeleteSongDialog' },
    { id: 'delete-file', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '删除歌曲（永久删文件）', en: 'Delete song delete file', route: 'songs', modal: { kind: 'delete-song', data: { key: 't11', deleteFile: true } }, refPC: '76-modal-delete-song-file', refAndroid: '61-delete-song-dialog-file-checked-zh', anchor: 'Modal::DeleteSong delete_file=true' },
    { id: 'modal-confirm-delete-pl', platforms: ['pc', 'android'], group: '弹窗与面板', zh: '删除歌单确认框', en: 'Confirm delete playlist', route: 'playlist-detail', navParams: { detailId: 101 }, modal: { kind: 'confirm', data: { title: '删除歌单？', body: '歌曲仍会保留在曲库中。夜里循环 · Late Night', confirmLabel: '删除', confirmKind: 'danger', confirmAct: 'do-delete-playlist', confirmVal: '101' } }, anchor: 'Confirm Dialog' },
    { id: 'duplicates-modal', platforms: ['pc'], group: '弹窗与面板', zh: '重复歌曲弹窗（PC）', en: 'Duplicates modal', route: 'settings', settingsTabPC: 'Library', modal: { kind: 'duplicates', data: {} }, refPC: '46-modal-duplicates', anchor: 'Modal::Duplicates' },
    { id: 'missing-modal', platforms: ['pc'], group: '弹窗与面板', zh: '失效文件弹窗（PC）', en: 'Missing files modal', route: 'settings', settingsTabPC: 'Library', modal: { kind: 'missing', data: {} }, refPC: '47-modal-missing', anchor: 'Modal::MissingFiles' },
    { id: 'missing-relink-dialog', platforms: ['android'], group: '弹窗与面板', zh: '失效文件 · 选择替代文件弹窗', en: 'Missing relink dialog', route: 'missing', modal: { kind: 'relink-missing', data: { missingId: 'ms-1' } }, refAndroid: '56-missing-relink-dialog', anchor: 'MissingFilesScreen relink dialog' },
    { id: 'modal-about-pc', platforms: ['pc'], group: '弹窗与面板', zh: '关于此版本弹窗（PC）', en: 'About modal (PC)', route: 'settings', modal: { kind: 'about', data: {} }, refPC: '44-modal-about', anchor: 'Modal::About' },
    { id: 'modal-shortcuts-pc', platforms: ['pc'], group: '弹窗与面板', zh: '键盘快捷键弹窗（PC）', en: 'Shortcuts modal', route: 'settings', modal: { kind: 'shortcuts', data: {} }, refPC: '45-modal-shortcuts', anchor: 'Modal::Shortcuts' },
    { id: 'color-picker-modal', platforms: ['android'], group: '弹窗与面板', zh: '悬浮歌词颜色选择对话框', en: 'Lyric color picker', route: 'settings', settingsCategoryAndroid: 'Lyrics', modal: { kind: 'color-picker', data: { target: 'played', colorHex: '#7CFC00' } }, anchor: 'LyricsColorDialog' },
    { id: 'restore-backup-confirm', platforms: ['android'], group: '弹窗与面板', zh: '恢复备份确认框', en: 'Restore backup confirm', route: 'settings', settingsCategoryAndroid: 'Data', action: 'restore-backup-prompt', anchor: 'SettingsScreen pendingRestore dialog' },
    { id: 'queue-bottom-sheet', platforms: ['android'], group: '弹窗与面板', zh: '当前播放队列 BottomSheet', en: 'Queue ModalBottomSheet', route: 'player', sheet: { kind: 'queue', data: {} }, refAndroid: '67-queue-bottom-sheet-zh', anchor: 'Components.kt QueueSheet (ModalBottomSheet)' },
    { id: 'queue-sheet-editing', platforms: ['android'], group: '弹窗与面板', zh: '队列 BottomSheet · 编辑态', en: 'Queue sheet editing', route: 'player', sheet: { kind: 'queue', data: { editing: true } }, refAndroid: '68-queue-sheet-editing-zh', anchor: 'QueueSheet edit mode' },
    { id: 'tools-bottom-sheet-r1', platforms: ['android'], group: '弹窗与面板', zh: 'R1 工具 BottomSheet（聚合全部功能）', en: 'R1 Tools bottom sheet', route: 'player', sheet: { kind: 'tools', data: {} }, r1Only: true, anchor: 'R1 Tools aggregation sheet' },

    // Menus PC
    { id: 'pc-theme-menu', platforms: ['pc'], group: '菜单与下拉', zh: '顶栏主题皮肤下拉', en: 'Theme skin dropdown', route: 'songs', menu: { kind: 'theme' }, refPC: '65-theme-menu-open', anchor: 'shell.rs theme_menu' },
    { id: 'playlist-overflow-menu', platforms: ['android'], group: '菜单与下拉', zh: '歌单顶栏更多菜单', en: 'Playlist overflow menu', route: 'playlist-detail', navParams: { detailId: 101 }, menu: { kind: 'playlist-overflow', id: 101 }, refAndroid: '29-playlist-overflow-menu', anchor: 'PlaylistScreen More DropdownMenu' },

    // Theme packs & Classic modes (cross platform scenes)
    { id: 'theme-classic-light', platforms: ['pc', 'android'], group: '主题皮肤', zh: 'Classic 浅色', en: 'Classic Light', route: null, patch: { pack: 'classic', theme: 'light', accent: 'ember' }, refPC: '50-theme-classic-light', refAndroid: '74-library-en-light', anchor: 'theme.rs light / Theme.kt light' },
    { id: 'theme-classic-black', platforms: ['pc', 'android'], group: '主题皮肤', zh: 'Classic 纯黑', en: 'Classic Black', route: null, patch: { pack: 'classic', theme: 'black' }, refPC: '51-theme-classic-black', refAndroid: '75-songs-en-black', anchor: 'ThemeMode::Black' },
    { id: 'theme-genshin', platforms: ['pc', 'android'], group: '主题皮肤', zh: '提瓦特皮肤（Genshin）', en: 'Teyvat skin', route: null, patch: { pack: 'genshin', theme: 'light' }, refPC: '52-theme-genshin-songs', refAndroid: '76-genshin-home', anchor: 'ThemePack Genshin' },
    { id: 'theme-genshin-player', platforms: ['pc'], group: '主题皮肤', zh: '提瓦特皮肤 · 播放页', en: 'Teyvat player', route: 'player', patch: { pack: 'genshin' }, refPC: '53-theme-genshin-player', anchor: 'PlayerTheme Genshin' },
    { id: 'theme-zzz', platforms: ['pc', 'android'], group: '主题皮肤', zh: '新艾利都皮肤（ZZZ）', en: 'New Eridu skin', route: null, patch: { pack: 'zzz', theme: 'dark' }, refPC: '54-theme-zzz-songs', refAndroid: '77-zzz-songs', anchor: 'ThemePack Zzz' },
    { id: 'theme-zzz-player', platforms: ['pc'], group: '主题皮肤', zh: '新艾利都皮肤 · 播放页', en: 'ZZZ player', route: 'player', patch: { pack: 'zzz' }, refPC: '55-theme-zzz-player', anchor: 'PlayerTheme Zzz' },
    { id: 'theme-neon', platforms: ['pc', 'android'], group: '主题皮肤', zh: '霓虹皮肤（Neon）', en: 'Neon skin', route: null, patch: { pack: 'neon', theme: 'dark' }, refPC: '56-theme-neon-songs', refAndroid: '78-neon-player', anchor: 'ThemePack Neon' },
    { id: 'theme-neon-player', platforms: ['pc'], group: '主题皮肤', zh: '霓虹皮肤 · 播放页', en: 'Neon player', route: 'player', patch: { pack: 'neon' }, refPC: '57-theme-neon-player', anchor: 'PlayerTheme Neon' },
    { id: 'theme-soft', platforms: ['pc', 'android'], group: '主题皮肤', zh: '简约 · 轻松皮肤（Soft）', en: 'Soft skin', route: null, patch: { pack: 'soft', theme: 'light' }, refPC: '58-theme-soft-songs', refAndroid: '79-soft-home', anchor: 'ThemePack Soft' },
    { id: 'theme-soft-player', platforms: ['pc'], group: '主题皮肤', zh: 'Soft 皮肤 · 播放页', en: 'Soft player', route: 'player', patch: { pack: 'soft' }, refPC: '59-theme-soft-player', anchor: 'PlayerTheme Soft' },
    { id: 'theme-custom-wallpaper', platforms: ['pc', 'android'], group: '主题皮肤', zh: '自定义壁纸皮肤（Custom）', en: 'Custom wallpaper skin', route: null, patch: { pack: 'custom', theme: 'dark' }, refPC: '60-theme-custom-wallpaper', refAndroid: '80-custom-wallpaper-home', anchor: 'ThemePack Custom' },

    // PC companions & system surroundings
    { id: 'pc-mini-player', platforms: ['pc'], group: '伴随窗与系统', zh: 'PC 迷你播放器（含实测白标题条）', en: 'PC mini player (Win11 caption)', route: 'mini-player', refPC: 'clean-02-mini-player-current', anchor: 'companion.rs render_mini' },
    { id: 'pc-mini-player-clean', platforms: ['pc'], group: '伴随窗与系统', zh: 'PC 迷你播放器（无边框纯卡片）', en: 'PC mini player borderless', route: 'mini-player', patch: { miniNativeCaption: false }, anchor: 'companion.rs render_mini borderless' },
    { id: 'pc-dl-unlocked', platforms: ['pc'], group: '伴随窗与系统', zh: 'PC 桌面歌词 · 解锁工具条', en: 'Desktop lyrics unlocked', route: 'desktop-lyrics', patch: { desktopLyrics: true, desktopLyricsLocked: false, lyricsTranslation: true }, refPC: 'clean-01-desktop-lyrics-unlocked', anchor: 'companion.rs render_lyrics unlocked' },
    { id: 'pc-dl-locked', platforms: ['pc'], group: '伴随窗与系统', zh: 'PC 桌面歌词 · 锁定描边态', en: 'Desktop lyrics locked', route: 'desktop-lyrics', patch: { desktopLyrics: true, desktopLyricsLocked: true }, refPC: 'clean-03-desktop-lyrics-locked', anchor: 'companion.rs locked + outline' },
    { id: 'pc-dl-unlock-puck', platforms: ['pc'], group: '伴随窗与系统', zh: 'PC 桌面歌词 · 悬停解锁胶囊', en: 'Unlock puck hover', route: 'desktop-lyrics', patch: { desktopLyrics: true, desktopLyricsLocked: true, companionHoverUnlock: true }, refPC: 'clean-04-desktop-lyrics-hover-unlock', anchor: 'render_lyrics_unlock puck' },
    { id: 'pc-tray-smtc', platforms: ['pc'], group: '伴随窗与系统', zh: 'PC 系统托盘与 SMTC 示意', en: 'Tray & SMTC mock', route: 'smtc', patch: { smtcOpen: true }, anchor: 'desktop.rs tray / SMTC' },

    // Android outer system surfaces & permission states
    { id: 'permission-prompt', platforms: ['android'], group: 'Android 外围与权限', zh: '音频权限请求页', en: 'Permission request', route: 'permission-request', patch: { perm: 'granted', sysPermDialog: false }, refAndroid: '00-permission-request-en', anchor: 'MainActivity PermissionScreen' },
    { id: 'permission-system-dialog', platforms: ['android'], group: 'Android 外围与权限', zh: '系统音频权限弹窗', en: 'System audio permission dialog', route: 'permission-request', patch: { perm: 'granted', sysPermDialog: true }, refAndroid: '01-system-audio-permission-dialog', anchor: 'READ_MEDIA_AUDIO system dialog mock' },
    { id: 'permission-denied', platforms: ['android'], group: 'Android 外围与权限', zh: '音频权限被拒绝页', en: 'Permission denied', route: 'permission-denied', patch: { perm: 'denied', sysPermDialog: false }, refAndroid: '02-permission-denied-en', anchor: 'PermissionScreen denied=true' },
    { id: 'overlay-permission-needed', platforms: ['android'], group: 'Android 外围与权限', zh: '悬浮歌词需悬浮窗权限提示', en: 'Overlay permission needed', route: 'player', patch: { overlayPerm: false, floatingLyrics: false, overlayPermHint: true }, anchor: 'PlayerScreen overlayPermissionNeeded' },
    { id: 'lockscreen', platforms: ['android'], group: 'Android 外围与权限', zh: '锁屏播放界面（LockScreenActivity）', en: 'Lock screen player', route: 'lockscreen', navParams: { underlying: 'keyguard' }, patch: { lockRevealed: false }, refAndroid: '85-lock-screen-player-preview', anchor: 'LockScreenActivity / LockScreenScreen' },
    { id: 'lockscreen-swipe-keyguard', platforms: ['android'], group: 'Android 外围与权限', zh: '锁屏滑动后露出模拟系统锁屏', en: 'After lock swipe -> system keyguard', route: 'lockscreen', navParams: { underlying: 'keyguard' }, patch: { lockRevealed: true }, anchor: 'onUnlock = finish() (never bypasses keyguard); Baseline swipe-up / R1 left-or-right horizontal swipe' },
    { id: 'floating-unlocked', platforms: ['android'], group: 'Android 外围与权限', zh: '悬浮歌词 · 未锁定（桌面之上）', en: 'Floating lyrics unlocked', route: 'floating-lyrics', patch: { floatingLyrics: true, floatingLyricsLocked: false, position: 27.5 }, refAndroid: '87-floating-lyrics-unlocked-over-launcher', anchor: 'FloatingLyricsOverlay unlocked' },
    { id: 'floating-locked', platforms: ['android'], group: 'Android 外围与权限', zh: '悬浮歌词 · 锁定态', en: 'Floating lyrics locked', route: 'floating-lyrics', patch: { floatingLyrics: true, floatingLyricsLocked: true, position: 33.0 }, refAndroid: '88-floating-lyrics-locked-over-launcher', anchor: 'FloatingLyricsOverlay locked' },
    { id: 'media-notification', platforms: ['android'], group: 'Android 外围与权限', zh: '系统媒体通知与通知栏', en: 'Media notification card', route: 'notification', refAndroid: '84-media-notification-card', anchor: 'PlaybackService MediaStyle notification' },
    { id: 'home-widget', platforms: ['android'], group: 'Android 外围与权限', zh: '主屏 4×2 小部件', en: 'Home screen widget', route: 'widget', refAndroid: '90-widget-on-home-screen', anchor: 'widget_lilt.xml / LiltWidgetProvider' },
    { id: 'empty-hidden-rules', platforms: ['android'], group: '状态与异常', zh: '空态：音乐被文件夹规则隐藏', en: 'Empty hidden by rules', route: 'home', patch: { hideByRules: true }, refAndroid: '91-empty-hidden-by-rules-zh', anchor: 'EmptyLibraryGuide hiddenByRules' },
    { id: 'empty-zero-songs', platforms: ['android'], group: '状态与异常', zh: '空态：零歌曲引导页', en: 'Empty zero songs guide', route: 'home', patch: { emptyLibrary: true }, refAndroid: '92-empty-zero-songs-zh', anchor: 'EmptyLibraryGuide zero songs' },

    // Non-default playback states & narrow issues
    { id: 'non-default-states', platforms: ['pc', 'android'], group: '状态与异常', zh: '非默认状态汇总（A-B/倍速/定时/EQ）', en: 'Active non-default badges', route: 'player', patch: { speed: 1.25, abA: 18.5, abB: 42.0, stopAfter: true, sleepActive: true, eqEnabled: true } },
    { id: 'narrow-raw-bugs', platforms: ['pc'], group: '状态与异常', zh: '窄头预留 5 画 6 缺陷复现', en: 'Narrow header 5-reserve 6-bug', route: 'player', viewportHint: { width: 720, height: 540 }, patch: { rawBugs: true, trackId: 't40' }, rawOnly: true, refPC: '34-now-min-720x540', anchor: 'now_playing.rs compact_header action_count=5 draws 6' },
    { id: 'compact-viewport-note', platforms: ['android'], group: '状态与异常', zh: '紧凑手机 360×640 首页', en: 'Compact 360x640 home', route: 'home', viewportHint: { width: 360, height: 640 }, refAndroid: '81-compact-360x640-home' },
    { id: 'compact-player-360', platforms: ['android'], group: '状态与异常', zh: '紧凑手机 360×640 播放页', en: 'Compact 360x640 player', route: 'player', viewportHint: { width: 360, height: 640 }, refAndroid: '82-compact-360x640-player' },
    { id: 'android-classic-light-contrast-issue', platforms: ['android'], group: '状态与异常', zh: 'Classic 浅色强调色低对比问题', en: 'Classic light accent contrast issue', route: 'home', patch: { pack: 'classic', theme: 'light', accent: 'ember' }, refAndroid: '74-library-en-light', anchor: 'Classic light primary #EAA574 1.96:1 on bg' },
  ];

  function makeDpSample() {
    // Real gequbao /dp/{base64} payloads encode the target share URL string (quark_link.rs extracts url & pwd= from decoded text).
    const targetUrl = 'https://pan.quark.cn/s/abc123DEF?pwd=x7k2';
    return 'https://www.gequbao.com/dp/' + btoa(unescape(encodeURIComponent(targetUrl)));
  }

  const R1_ONLY_BASELINE_EQUIV = {
    // R1's new aggregated Tools sheet corresponds to Baseline's 14-item player overflow menu.
    'tools-bottom-sheet-r1': { route: 'player', menu: { kind: 'player-overflow' } },
    // R1's System category merges Baseline's floating-lyrics / lock-screen settings (under Lyrics on Android, Desktop on PC).
    'settings-system-r1': { route: 'settings', settingsCategoryAndroid: 'Lyrics', settingsTabPC: 'Desktop' },
  };

  function applyScene(sceneOrId, Store, opts = {}) {
    let sc = typeof sceneOrId === 'string' ? SCENES.find((x) => x.id === sceneOrId) : sceneOrId;
    if (!sc) return false;
    const s = Store.S;
    const design = s.design;

    // Cross-platform fallback when a scene belongs exclusively to the other platform:
    // never leave stale modals/screens behind; show closest logical surface with a toast.
    if (sc.platforms && !sc.platforms.includes(s.platform)) {
      const origZh = sc.zh;
      const fallbackId = s.platform === 'pc' ? 'pc-home-folders' : 'home-dashboard';
      const fb = SCENES.find((x) => x.id === fallbackId);
      applyScene(fb, Store, opts);
      if (Store.toast) Store.toast(Store.S.lang === 'zh' ? `「${origZh}」为${s.platform === 'pc' ? '手机' : 'PC'}专属界面，已显示本平台首页` : `Platform-specific scene; showing ${s.platform} home`);
      return false;
    }

    // r1Only scenes on Baseline map to nearest native equivalent surface so side-by-side comparison is meaningful.
    if (sc.r1Only && design === 'baseline') {
      const equiv = R1_ONLY_BASELINE_EQUIV[sc.id] || {};
      const mergedPatch = Object.assign({}, sc.patch || {});
      if (equiv.patch) Object.assign(mergedPatch, equiv.patch);
      sc = Object.assign({}, sc, equiv, {
        r1Only: false,
        patch: mergedPatch,
        modalOrSheetAddToPl: false, modalOrSheetAddSongs: false, modalOrSheetLyricsSearch: false,
        modal: equiv.modal !== undefined ? equiv.modal : (equiv.menu ? null : sc.modal),
        sheet: equiv.sheet !== undefined ? equiv.sheet : (equiv.menu ? null : null),
        menu: equiv.menu || null,
      });
    }

    // Deterministic reset of all scene-mutable state (keep only lang, fontScale, reduceMotion, freeze user globals).
    s.modal = null; s.sheet = null; s.menu = null;
    s.queueDrawer = false; s.r1ToolsPop = false; s.lyricsOffsetPopover = false; s.volumePopup = false;
    s.selectionMode = false; s.selected = []; s.reorderMode = false;
    s.overlayPermHint = false; s.exitToLauncher = false; s.lockRevealed = false; s.sysPermDialog = false; s.sysAppSettingsMock = false;
    s.companionHoverUnlock = false;
    s.toastList = []; if (Store.renderToasts) Store.renderToasts();
    s.floatingLyrics = false; s.floatingLyricsLocked = false;
    s.settingsSearch = ''; s.navStack = [];
    s.pack = 'classic'; s.theme = 'dark'; s.accent = 'ember';
    s.searchQuery = ''; s.searchGroup = 'all'; s.folderPath = '';
    s.settingsTabPC = 'General'; s.settingsCategoryAndroid = 'Home'; s.settingsCatR1 = 'appearance';
    s.libraryTabR1PC = 'songs'; s.libraryTabR1M = 'songs';
    s.libraryTabAndroid = 'songs'; s.homeSectionAndroid = 'Home';
    s.desktopLyrics = false; s.desktopLyricsLocked = false; s.miniPlayerSetting = false; s.miniNativeCaption = true; s.r1MiniNativeCaption = false;
    s.playerTabPC = 'lyrics';
    s.contextDockOpen = true; s.contextDockTab = 'now';
    s.queuesHubSeg = 'named';
    s.statsUnit = 'auto'; s.statsRangeTab = 'all';
    s.pcHomeTab = 'folders'; s.albumLayoutAndroid = 'grid';
    s.overlayPerm = true; s.onlineLyrics = s.platform === 'pc' ? false : true;
    s.visualizer = true; s.perm = 'granted'; s.smtcOpen = false; s.trayOpen = false;
    s.speed = 1; s.abA = null; s.abB = null; s.stopAfter = false; s.stopAfterNotice = false;
    if (s.sleep) s.sleep.active = false;
    s.eq.enabled = false;
    s.included = []; s.excluded = []; s.includeOnly = false; s.onlyScanChosen = false;
    const defTrackId = (window.LILT_FIXTURE && window.LILT_FIXTURE.currentTrackId) || 't11';
    if (Store.track(defTrackId)) { s.currentId = defTrackId; s.duration = Store.track(defTrackId).duration; }
    s.position = 23.4; s.playing = false;
    s.kgPinDraft = ''; s.kgUnlockedDemo = false;
    s.rawBugs = sc.patch && 'rawBugs' in sc.patch ? !!sc.patch.rawBugs : false;

    // Special data-state patches (non-destructive restoration first if toggled by an earlier scene!)
    if (!Store._initialTracksSnapshot) {
      Store._initialTracksSnapshot = JSON.parse(JSON.stringify(s.tracks.map((t) => ({ id: t.id, favorite: t.favorite }))));
    }
    // Restore track favorites from snapshot when testing favorites-empty scenes later
    for (const snap of Store._initialTracksSnapshot) {
      const tr = Store.track(snap.id);
      if (tr && !sc.patch?.emptyFavorites) tr.favorite = tr.favorite; // keep user favorites unless explicitly modified
    }

    if (s.platform === 'pc' && design === 'baseline') {
      s.settingsTabPC = sc.settingsTabPC || (sc.route === 'settings' && s.settingsTabPC) || 'General';
      if (sc.settingsTabPC) s.settingsTabPC = sc.settingsTabPC;
    }
    if (s.platform === 'android' && design === 'baseline') {
      s.settingsCategoryAndroid = sc.settingsCategoryAndroid || 'Home';
    }
    if (design === 'r1') {
      if (sc.settingsCatR1) s.settingsCatR1 = sc.settingsCatR1;
      else if (sc.settingsTabPC) {
        const m = { General: 'appearance', Library: 'library-scan', Lyrics: 'lyrics', Desktop: 'system', Data: 'data', About: 'about' };
        s.settingsCatR1 = m[sc.settingsTabPC] || 'appearance';
      } else if (sc.settingsCategoryAndroid) {
        const m = { Home: 'appearance', General: 'appearance', Playback: 'playback-audio', Library: 'library-scan', Lyrics: 'lyrics', Data: 'data' };
        s.settingsCatR1 = m[sc.settingsCategoryAndroid] || 'appearance';
      }
      if (sc.route === 'settings' && sc.settingsCategoryAndroid && !sc.settingsCatR1 && !sc.settingsTabPC) {
        const m = { Home: 'appearance', General: 'appearance', Playback: 'playback-audio', Library: 'library-scan', Lyrics: 'lyrics', Data: 'data' };
        s.settingsCatR1 = m[sc.settingsCategoryAndroid] || 'appearance';
      }
    }

    // Apply patch fields
    const p = sc.patch || {};
    if ('pack' in p) s.pack = p.pack;
    if ('theme' in p) s.theme = p.theme;
    if ('accent' in p) s.accent = p.accent;
    if ('playing' in p) s.playing = p.playing;
    if ('position' in p) s.position = p.position;
    if ('playerTabPC' in p) s.playerTabPC = p.playerTabPC;
    if ('queueDrawer' in p) s.queueDrawer = p.queueDrawer;
    if ('folderPath' in p) s.folderPath = p.folderPath;
    if ('searchQuery' in p) s.searchQuery = p.searchQuery;
    if ('searchGroup' in p) s.searchGroup = p.searchGroup; else if (sc.route === 'search') s.searchGroup = 'all';
    if ('onlineLyrics' in p) s.onlineLyrics = p.onlineLyrics;
    if ('overlayPerm' in p) s.overlayPerm = p.overlayPerm;
    if ('floatingLyrics' in p) s.floatingLyrics = p.floatingLyrics;
    if ('floatingLyricsLocked' in p) s.floatingLyricsLocked = p.floatingLyricsLocked;
    if ('desktopLyrics' in p) s.desktopLyrics = p.desktopLyrics;
    if ('desktopLyricsLocked' in p) s.desktopLyricsLocked = p.desktopLyricsLocked;
    if ('companionHoverUnlock' in p) s.companionHoverUnlock = p.companionHoverUnlock;
    if ('miniNativeCaption' in p) s.miniNativeCaption = p.miniNativeCaption;
    if ('reorderMode' in p) s.reorderMode = p.reorderMode;
    if ('queuesHubSeg' in p) s.queuesHubSeg = p.queuesHubSeg;
    if ('smtcOpen' in p) s.smtcOpen = p.smtcOpen;
    if ('lockRevealed' in p) s.lockRevealed = p.lockRevealed;
    if ('perm' in p) s.perm = p.perm;
    if ('sysPermDialog' in p) s.sysPermDialog = p.sysPermDialog;
    if ('overlayPermHint' in p) s.overlayPermHint = p.overlayPermHint;
    if ('speed' in p) s.speed = p.speed; else s.speed = 1.0;
    if ('abA' in p) s.abA = p.abA; else s.abA = null;
    if ('abB' in p) s.abB = p.abB; else s.abB = null;
    if ('stopAfter' in p) s.stopAfter = p.stopAfter; else s.stopAfter = false;
    if (p.sleepActive) { s.sleep.active = true; s.sleep.mode = 'time'; s.sleep.remainingSec = 1500; } else if (!p.keepSleep) { if (s.sleep) s.sleep.active = false; }
    if (p.eqEnabled != null) s.eq.enabled = !!p.eqEnabled;

    // Special non-destructive track switching for lyrics states
    const savedCurrentId = s.currentId;
    if (p.trackId && Store.track(p.trackId)) {
      s.currentId = p.trackId;
      const t = Store.track(p.trackId);
      s.duration = t.duration; s.position = Math.min(12.0, t.duration * 0.2);
      // Keep it in live queue so play works
      if (!s.queueIds.includes(t.id)) s.queueIds.unshift(t.id);
      s.queueIndex = s.queueIds.indexOf(t.id);
    } else {
      // Deterministic canonical current track for every non-trackId scene (avoid cross-scene track leakage).
      const defId = Store._defaultCurrentId || (window.LILT_FIXTURE && window.LILT_FIXTURE.currentTrackId) || 't11';
      if (Store.track(defId)) {
        s.currentId = defId; s.duration = Store.track(defId).duration;
        if (!('position' in p)) s.position = 23.4;
      }
    }

    // Data-dependent empty states: computed via temporary filter flags read by page helpers or handled via patch values.
    if (p.emptyFavorites) {
      s._tempFavFilter = 'none';
      for (const t of s.tracks) { t._realFav = t.favorite; t.favorite = false; }
      Store._favBackupActive = true;
    } else if (Store._favBackupActive) {
      for (const t of s.tracks) { if ('_realFav' in t) { t.favorite = t._realFav; delete t._realFav; } }
      Store._favBackupActive = false;
    }

    if (p.hideByRules || p.emptyLibrary) {
      s._simEmptyMode = p.hideByRules ? 'hidden' : 'zero';
      Store._savedExcl = s.excluded.slice();
      if (p.hideByRules) {
        // Simulate hiding all folders via includeOnly + nonexistent include rule (non-destructive, reversible)
        s.includeOnly = true;
        if (!s.included.includes('Music/__nonexistent__')) s.included.push('Music/__nonexistent__');
      } else {
        // Zero-song guide without touching real tracks: set onboard override via emptyLibrary flag consumed below.
        s.tracks.length = 0;
      }
    } else if (s._simEmptyMode) {
      if (s._simEmptyMode === 'hidden') {
        s.includeOnly = false;
        s.included = s.included.filter((x) => x !== 'Music/__nonexistent__');
      }
      if (s._simEmptyMode === 'zero' && (!s.tracks || !s.tracks.length)) {
        // Restore tracks from fixture + current state backups
        const fx = window.LILT_FIXTURE.tracks || [];
        s.tracks = fx.map((orig) => {
          const existing = (Store.byId && Store.byId.get(orig.id));
          return existing || Object.assign(JSON.parse(JSON.stringify(orig)), { baseTitle: orig.title, baseArtist: orig.artist, baseAlbum: orig.album, baseYear: orig.year, baseTrack: orig.track });
        });
        for (const t of s.tracks) Store.byId.set(t.id, t);
        if (!Store.track(s.currentId) && s.tracks[0]) { s.currentId = s.tracks[0].id; s.position = 23.4; s.duration = s.tracks[0].duration; }
      }
      s._simEmptyMode = null;
    }

    // Route navigation (with per-platform special routes mapped cleanly)
    let route = sc.route;
    let navP = Object.assign({}, sc.navParams || {});
    if (route) {
      // PC Baseline/Android outer-only routes fallback cleanly
      if (s.platform === 'pc' && ['permission-request', 'permission-denied', 'lockscreen', 'floating-lyrics', 'notification', 'widget', 'rules'].includes(route) && route !== 'rules') {
        route = design === 'r1' ? 'home' : 'folders';
      }
      if (s.platform === 'android' && ['mini-player', 'desktop-lyrics', 'tray', 'smtc'].includes(route)) {
        route = 'player';
      }
      // On Baseline PC canonical 'folders' with r1Only home? 'pc-home-folders' uses folders naturally.
      if (s.platform === 'pc' && sc.id === 'pc-home-folders') {
        if (design === 'r1' && s.iaMode !== 'legacy') route = 'home';
        else route = 'folders';
      }
      if (s.platform === 'android' && route === 'queues-hub') {
        if (design === 'baseline' || s.iaMode === 'legacy') route = 'queues';
      }
      if (s.platform === 'pc' && ['lyrics-view', 'lyrics-edit', 'tags'].includes(route)) {
        // Map mobile-only routes to PC equivalent surface + modal.
        if (route === 'lyrics-view') { Store.navigate('player', {}, { recordHistory: false }); s.playerTabPC = 'lyrics'; }
        else if (route === 'lyrics-edit') { Store.navigate('player', {}, { recordHistory: false }); Store.openModal('lyrics-editor', { key: s.currentId }); }
        else if (route === 'tags') { Store.navigate('songs', {}, { recordHistory: false }); Store.openModal('tag-editor', { keys: [s.currentId] }); }
      } else if (s.platform === 'pc' && design === 'baseline' && route === 'rules') {
        s.settingsTabPC = 'Library'; Store.navigate('settings', { settingsTab: 'Library' }, { recordHistory: false });
      } else {
        Store.navigate(route, navP, { recordHistory: false });
      }
      // After Store.navigate, re-assert specific sub-selections that navigate may map differently.
      if (s.platform === 'pc' && sc.settingsTabPC) s.settingsTabPC = sc.settingsTabPC;
      if (s.platform === 'android' && design === 'baseline') {
        if (sc.settingsCategoryAndroid && route === 'settings') s.settingsCategoryAndroid = sc.settingsCategoryAndroid;
        if (route === 'songs') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'songs'; s.route = 'home'; }
        if (route === 'favorites') { s.homeSectionAndroid = 'Favorites'; s.libraryTabAndroid = 'favorites'; s.route = 'home'; }
        if (route === 'albums') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'albums'; s.route = 'home'; }
        if (route === 'artists') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'artists'; s.route = 'home'; }
        if (route === 'recent') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'recent'; s.route = 'home'; }
        if (route === 'leaderboard') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'leaderboard'; s.route = 'home'; }
        if (route === 'history') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'history'; s.route = 'home'; }
        if (route === 'bookmarks') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'bookmarks'; s.route = 'home'; }
        if (route === 'playlists') { s.homeSectionAndroid = 'Playlists'; s.route = 'home'; }
        if (route === 'folders') { s.homeSectionAndroid = 'Folders'; s.route = 'home'; }
      }
    }

    // Re-assert flags that Store.navigate intentionally resets on normal navigation.
    if ('lockRevealed' in p) s.lockRevealed = p.lockRevealed;
    if ('reorderMode' in p) s.reorderMode = p.reorderMode;
    if ('folderPath' in p) s.folderPath = p.folderPath;
    if (s.lockRevealed === false) { s.kgPinDraft = ''; s.kgUnlockedDemo = false; }

    // Data patches applied AFTER navigate (navigate doesn't clear these except selectionMode).
    if (p.selectionMode) {
      s.selectionMode = true;
      const pool = s.tracks.slice(0, 6).map((t) => t.id);
      if (sc.route === 'playlist-detail') {
        const pl = Store.findPlaylist(navP.detailId || 101);
        if (pl && pl.songs.length) pool.splice(0, pool.length, ...pl.songs.slice(0, 3));
      }
      s.selected = pool.slice(0, p.selectedCount || 2);
    } else { s.selectionMode = false; s.selected = []; }

    // Special action triggers (snackbar etc.)
    if (p.showUndoToast) {
      Store.toast(Language_zh(s) ? '已移除 2 首歌曲' : 'Removed 2 songs', { undo: true });
    }

    // Modal / Sheet / Menu
    if (sc.modalOrSheetAddToPl) {
      const data = Object.assign({ keys: ['t11', 't12'], selected: [], favorite: false, new_name: '' }, sc.modalData || {});
      if (design === 'r1' && s.platform === 'android') Store.openSheet('add-to-playlist', Object.assign({}, data, { includeFav: false }));
      else { s.modal = Object.assign({ kind: 'add-to-playlist' }, data); Store.render({ overlayOnly: true }); }
    } else if (sc.modalOrSheetAddSongs) {
      const data = Object.assign({ playlistId: 101, query: '', selected: [] }, sc.modalData || {});
      if (design === 'r1' && s.platform === 'android') Store.openSheet('add-songs', data);
      else { s.modal = Object.assign({ kind: 'add-songs-to-playlist' }, data); Store.render({ overlayOnly: true }); }
    } else if (sc.modalOrSheetLyricsSearch) {
      const data = Object.assign({ key: s.currentId || 't11', searched: true, selectedIdx: 0, previewTab: 'candidates' }, sc.modalData || {});
      Store.openModal('lyrics-search', data);
    } else if (sc.modal) {
      const mdata = deepCopy(sc.modal.data || {});
      if (mdata.input === '__DP_SAMPLE__') mdata.input = makeDpSample();
      Store.openModal(sc.modal.kind, mdata);
    } else if (sc.sheet) {
      Store.openSheet(sc.sheet.kind, Object.assign({}, sc.sheet.data || {}));
    } else if (sc.menu) {
      const mdata = Object.assign({}, sc.menu);
      const kind = mdata.kind; delete mdata.kind;
      if (kind === 'song-row' && !mdata.key) mdata.key = s.currentId || 't11';
      if (kind === 'playlist-overflow' && !mdata.id) mdata.id = 101;
      Store.render({ full: true });
      const anchorRect = Store.findMenuAnchorRect ? Store.findMenuAnchorRect(kind, mdata) : null;
      Store.openMenu(kind, anchorRect, mdata);
    }

    if (sc.action) {
      Store.dispatchAction(sc.action, { dataset: {} }, { preventDefault() {}, stopPropagation() {} });
    }

    // Post-render scroll adjustments & specific widget triggers
    if (p.scrollHome) {
      requestAnimationFrame(() => {
        const scEl = document.querySelector('[data-scroll-id="home-dash"]');
        if (scEl) scEl.scrollTop = 430;
      });
    }
    if (p.scrollBottomEditor) {
      requestAnimationFrame(() => {
        const scEl = document.querySelector('.r1-m-scroll, .m3-scroll');
        if (scEl) scEl.scrollTop = scEl.scrollHeight * 0.65;
      });
    }

    // Ensure full render happened with final modal/sheet/menu and theme applied
    Store.render({ full: true });
    return true;
  }

  function deepCopy(v) { return JSON.parse(JSON.stringify(v)); }
  function Language_zh(s) { return s.lang === 'zh'; }

  window.LiltScenes = {
    list: SCENES,
    byId: (id) => SCENES.find((s) => s.id === id),
    forPlatform: (p) => SCENES.filter((s) => !s.platforms || s.platforms.includes(p)),
    apply: (sceneOrId, opts) => applyScene(sceneOrId, window.LiltStore, opts),
    makeDpSample,
  };
})();
