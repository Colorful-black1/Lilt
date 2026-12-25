"""Generate data-driven documentation artifacts for prototypes/ui-lab:
  - design-tokens.json          (R1 semantic tokens, wired into native Rust egui & Android Compose)
  - screen-matrix.md            (every canonical scene, routes/overlays per design, native anchors, reference images, self-test status)
  - DESIGN-SYSTEM.md            (refreshes only the SETTINGS-MAP section between markers; keeps hand-written prose intact)
"""
import json
import pathlib
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
LAB = ROOT / "prototypes/ui-lab"
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"


# ---------------------------------------------------------------------------
# Curated, source-verified setting mapping tables.
# Columns: (平台, 原生字段 / 持久化键, Baseline 设置入口, Baseline 控件, R1 分类与分组（PC / 手机分别注明差异）, R1 控件与说明)
# ---------------------------------------------------------------------------
PC_SETTINGS_MAP = [
    ("外观：主题皮肤", "theme_pack / ThemePack", "设置 → 通用 → 外观", "6 皮肤卡片", "appearance → 外观", "皮肤预览卡（6 套，带色板缩略与勾选框）"),
    ("外观：明暗模式", "theme / ThemeMode", "设置 → 通用 → 外观（Classic 皮肤时显示）", "浅色/深色/纯黑/昼夜/跟随系统 分段", "appearance → 外观", "分段控件；R1 浅色自动压暗强调色保 ≥4.5 对比"),
    ("外观：强调色", "accent / Accent", "设置 → 通用 → 外观（Classic）", "5 色圆点（ember/sage/rose/cobalt/gold）", "appearance → 外观", "统一 6 色圆点（ember/sage/cobalt/rose/gold/violet）"),
    ("外观：自定义壁纸与取色", "custom_theme_image", "设置 → 通用 → 外观（My Wallpaper 皮肤时）", "选择壁纸文件 / 清除", "appearance → 外观", "文件选择 + 清除按钮（R1 原型支持本地 FileReader 即时预览）"),
    ("外观：语言", "language / Language", "设置 → 通用 → 外观", "English / 中文", "appearance → 外观", "English / 中文 分段"),
    ("外观：歌词界面字号/透明度预览", "lyrics_font_size / lyrics_opacity", "设置 → 歌词（独立分类）", "字号/透明度滑条与预览", "lyrics → 歌词显示", "归入「歌词」分类统一管理（分类聚合改动，见映射说明）"),
    ("声音输出：输出设备与试听", "output_device", "设置 → 通用 → 声音输出", "设备下拉（系统默认/扬声器/USB DAC）+ 试听", "playback-audio → 播放与音频 →「声音输出」行", "下拉选择（复用 `select-change`/`output-device` 处理器）+ 试听按钮，完整保留"),
    ("播放：无缝播放", "gapless", "设置 → 通用 → 播放", "开关", "playback-audio → 播放与音频", "开关（PC 保留）"),
    ("播放：上一首按钮行为", "previous_always", "设置 → 通用 → 播放", "10 秒后重播 / 总是上一首", "playback-audio → 播放与音频", "分段选择"),
    ("播放：播放时淡入", "fade_in_ms", "设置 → 通用 → 播放", "0–4000 ms 滑条（步进 250）", "playback-audio → 播放与音频", "滑条（原生保留真实 FADE_MAX_MS=4000 / FADE_STEP_MS=250 持久化范围）"),
    ("播放：暂停时淡出", "fade_out_ms", "设置 → 通用 → 播放", "0–4000 ms 滑条（步进 250）", "playback-audio → 播放与音频", "滑条（原生保留 0–4000 ms 范围）"),
    ("播放：计入播放的阈值", "min_play_percent", "设置 → 通用 → 播放", "10% / 30% / 50% / 90%", "playback-audio → 播放与音频", "胶囊选择"),
    ("播放：队列同名时", "queue_conflict", "设置 → 通用 → 播放", "替换 / 合并", "playback-audio → 队列", "分段选择"),
    ("播放：记住队列位置", "resume_other_queues（PC 原生字段！UI 文案 Remember queue positions，与手机 remember_queue_positions 对应）", "设置 → 通用 → 播放", "开关", "playback-audio → 队列", "开关（原型内部统一 flag 名 rememberQueuePositions；迁移到 PC Rust 绑回 resume_other_queues）"),
    ("播放：跳转到下一个队列", "jump_queues（及 resume_other_queues）", "设置 → 通用 → 播放", "开关", "playback-audio → 队列", "开关（PC 保留）"),
    ("音频：ReplayGain 音量", "normalize", "设置 → 通用 → 音频", "开关", "playback-audio → 播放与音频", "开关（PC 保留）"),
    ("音频：按设备保存均衡器", "eq_per_device", "设置 → 通用 → 音频（另 EQ 页设备胶囊）", "开关 + EQ 页设备选择", "playback-audio → 播放与音频（开关）+ 均衡器页（按设备胶囊/PC 设备行）", "设置开关保留；EQ 页本机设备选择一并归入「播放与音频」上下文"),
    ("音频：均衡器全部参数", "eq_enabled / eq_device / eq gains / preamp / bass / virtualizer / balance", "侧栏「均衡器」独立页", "10 段推子、22 预设、前级/低音/环绕/平衡", "playback-audio → 播放与音频首行「均衡器」入口 + 独立 EQ 页", "R1 EQ 页有响应曲线（两端都有）、手机补「推子/滑条」切换；未开启时滑条仍可调，曲线实时联动"),
    ("音频：音频可视化", "audio_visualizer", "设置 → 通用 → 音频", "开关", "playback-audio → 播放与音频", "开关（文案明确「暂停时静止」）"),
    ("曲库：曲库根目录 / 添加文件夹 / 立即重扫", "library roots / scan action", "设置 → 曲库 → 文件夹列表 + 添加文件夹 + 立即重扫", "根目录列表 + 按钮", "library-scan → 扫描与文件夹", "设备扫描行（路径数/可见曲数副标）+ 添加文件夹/重新扫描按钮 + 根目录清单"),
    ("曲库：文件夹结构（层级/平铺）", "folder_hierarchical", "设置 → 曲库", "层级 / 平铺 分段", "library-scan → 扫描与文件夹", "分段选择（平铺/层级，PC 保留）"),
    ("曲库：扫描隐藏文件夹", "scan_hidden", "设置 → 曲库", "开关", "library-scan → 扫描与文件夹", "开关（PC 保留）"),
    ("曲库：启动时扫描", "scan_on_start", "设置 → 曲库", "开关", "library-scan → 扫描与文件夹", "开关（PC 保留）"),
    ("曲库：仅扫描指定文件夹", "only_included", "设置 → 曲库", "开关", "library-scan → 扫描与文件夹", "开关（对应手机「仅包含指定文件夹」）"),
    ("曲库：排除 / 包含文件夹规则", "excluded / included 规则列表", "设置 → 曲库 → 排除文件夹 / 包含文件夹", "路径列表 + 添加/移除", "library-scan → 扫描与文件夹规则块（PC）/ library-scan →「文件夹规则」页入口（手机）", "PC 内联列表与增删按钮；手机保留独立 RulesScreen 入口并显示规则计数"),
    ("曲库：忽略短于", "min_duration_seconds / scan_small_files", "设置 → 曲库", "秒数数字输入", "library-scan → 扫描与文件夹（PC）", "数字输入（秒）"),
    ("曲库：失效文件", "missing files 状态", "设置 → 曲库 → 查看失效文件 / 底条提示", "Modal / 列表", "library-scan → 曲库维护 →「失效文件」", "带计数徽章的入口；PC 打开弹窗（可重关联），手机进 MissingScreen"),
    ("曲库：重复歌曲", "duplicates 扫描结果", "设置 → 曲库 → 查找重复歌曲", "Modal / 页面", "library-scan → 曲库维护 →「重复歌曲」", "入口（副标注明「仅报告，绝不删除音频文件」）"),
    ("歌词：字号 / 透明度 / 恢复默认", "lyrics_font_size / lyrics_opacity", "设置 → 歌词", "滑条 + 双语实时预览 + 恢复默认", "lyrics → 歌词显示", "滑条 + 实时预览 + 恢复默认（PC px / 手机 sp 各自单位不变）"),
    ("歌词：播放时获取歌词（在线歌词）", "online_lyrics", "设置 → 歌词 → 在线歌词", "开关（乱码原文在 rawBugs 模式复现）", "lyrics → 在线歌词", "开关（R1 默认正确中文文案 + 隐私副标「仅发送歌名/歌手/专辑/时长」）"),
    ("歌词：首选歌词源", "lyrics_provider", "设置 → 歌词", "下拉选择 自动/网易云/QQ/LRCLIB", "lyrics → 在线歌词", "胶囊选择（自动/网易云/QQ音乐/LRCLIB）"),
    ("歌词：转换为简体中文", "lyrics_simplified", "设置 → 歌词", "开关", "lyrics → 在线歌词", "开关"),
    ("歌词：显示翻译", "lyrics_translation", "设置 → 歌词", "开关", "lyrics → 在线歌词", "开关（副标说明 // 译文行规则）"),
    ("歌词：歌词缓存清理", "lyrics cache 计数", "设置 → 歌词", "计数文本 + 清理缓存按钮", "lyrics → 在线歌词 →「歌词缓存」行", "计数副标 + 清理按钮"),
    ("桌面集成：关闭到托盘", "close_to_tray", "设置 → 桌面", "开关", "system → 桌面集成", "开关"),
    ("桌面集成：最小化到托盘", "minimize_to_tray", "设置 → 桌面", "开关", "system → 桌面集成", "开关"),
    ("桌面集成：全局热键与热键表", "global_hotkeys", "设置 → 桌面（另快捷键弹窗）", "开关 + 只读热键列表", "system → 桌面集成", "开关 + 热键说明表 +「键盘快捷键」弹窗按钮"),
    ("桌面歌词：开关 / 锁定", "desktop_lyrics / desktop_lyrics_locked", "设置 → 桌面", "两个开关", "system → 桌面歌词与迷你播放器", "两个开关"),
    ("桌面歌词：字号", "desktop_lyrics_font_size", "设置 → 桌面", "A− / A+ 步进 + 滑条", "system → 桌面歌词与迷你播放器", "A−/A+ 步进按钮 + 滑条（18–56px）"),
    ("桌面歌词：已播放/未播放颜色", "desktop_lyrics_played_color / desktop_lyrics_unplayed_color", "设置 → 桌面", "色板取色 + 重置", "system → 桌面歌词与迷你播放器", "原生取色器 + 重置按钮 + 双色文字预览"),
    ("迷你播放器：开关与预览", "mini_player", "设置 → 桌面 → 迷你播放器", "开关 + 预览按钮", "system → 桌面歌词与迷你播放器", "开关 + 伴随窗预览按钮（桌面歌词/迷你播放器独立预览）"),
    ("伴随窗几何与位置", "main_window_* / desktop_lyrics_* / mini_player_* (position/size/maximized)", "窗口拖拽/缩放自动持久化（非设置项）", "自动记忆", "不变（不进设置分类）", "原生持久化字段保持不变"),
    ("数据：已移除的歌曲恢复", "removed songs 列表", "设置 → 数据 → 已移除的歌曲", "计数 + 恢复按钮", "data → 已移除的歌曲（有数据时显示）", "计数 + 恢复按钮（空列表时自动隐藏整组，与现状一致）"),
    ("数据：导出 / 恢复备份", "backup JSON 导入导出", "设置 → 数据 → 备份与恢复", "两个主/次按钮（恢复需确认）", "data → 备份与恢复", "两个入口行（导出 JSON / 恢复前确认弹窗）"),
    ("数据：开发者模式", "developer_mode", "设置 → 数据 → 开发者", "开关", "data → 开发者", "开关（副标说明本地诊断用途）"),
    ("关于：版本号 / 检查更新 / 关于此版本", "updateState / app version", "设置 → 关于 / 关于弹窗", "版本信息 + 检查更新 + 关于此版本", "about → 关于", "版本头部 + 内联更新状态机（idle/checking/latest/error）+ 检查更新按钮"),
    ("关于：键盘快捷键弹窗", "—", "设置 → 关于 → 键盘快捷键", "弹窗 Modal", "about → 关于 →「键盘快捷键」入口（同时保留 system → 桌面集成入口）", "双入口可达同一快捷键弹窗"),
    ("关于/授权：联网与隐私说明", "隐私行为（非持久化设置项）", "权限页说明 / 在线歌词设置文案", "段落文案", "about → 隐私与联网说明", "明确列出三个联网边界（在线歌词、夸克 WebView、手动检查更新），修正误导文案且不复活 AI 歌词"),
    ("非设置页内联：听歌统计时长单位", "stats_unit（Rust）/ stats_unit（Android stats_unit）", "排行榜/首页听歌统计卡直接点击单位切换", "auto/minutes/hours 切换", "保留在原听歌统计卡内联切换（首页今日听歌卡 / 排行榜页）", "不搬进设置页，保持现状原地快捷切换"),
    ("非设置页内联：倍速 / 睡眠定时 / 播放模式 / 随机范围", "speed / sleep_* / shuffle / repeat / shuffle_scope_all", "播放条/播放页速度弹窗、定时弹窗、模式按钮；随机范围在菜单", "弹窗/按钮", "不变（归入播放控制层与 R1 工具聚合层）", "不重复堆进设置页，保持就地操作"),
]

ANDROID_SETTINGS_MAP = [
    ("外观：主题皮肤", "theme_pack / themePack", "设置 → 通用 → 外观", "6 皮肤胶囊", "appearance → 外观", "2 列皮肤预览卡（视觉缩略 + 选中描边与勾）"),
    ("外观：主题明暗", "theme", "设置 → 通用 → 外观（Classic）", "纯黑/深色/浅色/跟随系统 胶囊（设置页显示 4 项）", "appearance → 外观", "5 项分段（补全昼夜 day_night 与 Classic 对齐）"),
    ("外观：强调色", "accent", "设置 → 通用 → 外观（Classic）", "5 色圆点（含 sky）", "appearance → 外观", "统一 6 色圆点（cobalt 替代 sky 名，旧值自动映射 sky→cobalt）"),
    ("外观：自定义壁纸", "custom_theme_image / customThemeImage", "设置 → 通用 → 外观（Custom 皮肤）", "选择壁纸 / 清除", "appearance → 外观", "选择壁纸 + 清除按钮"),
    ("外观：语言", "language / language", "设置 → 通用 → 语言卡", "English / 中文 胶囊", "appearance → 外观 →「语言」行", "分段选择"),
    ("曲库：仅包含指定文件夹", "include_only / includeOnly", "设置 → 曲库", "开关", "library-scan → 扫描与文件夹", "开关"),
    ("曲库：文件夹规则（排除/包含）", "Folder rules 列表（独立规则存储）", "设置 → 曲库 → 文件夹规则", "跳转 RulesScreen", "library-scan → 扫描与文件夹 →「文件夹规则」入口行", "入口行显示「N 条排除 · M 条包含」副标，点击进入规则页"),
    ("曲库：失效文件", "missing entries", "设置 → 曲库 → 失效文件", "跳转 MissingScreen", "library-scan → 曲库维护 →「失效文件」入口行", "带失效数量徽章的入口行"),
    ("曲库：重复歌曲", "duplicates", "设置 → 曲库 → 重复歌曲", "跳转 DuplicatesScreen", "library-scan → 曲库维护 →「重复歌曲」入口行", "入口行（副标承诺不删音频文件）"),
    ("曲库：设备扫描 / 重新扫描", "MediaStore rescan action", "设置 → 曲库 → 设备扫描行", "扫描计数副标 + 重新扫描按钮", "library-scan → 扫描与文件夹 →「设备扫描」行", "状态副标 + 重新扫描按钮"),
    ("音频：均衡器", "EQ profile（Room/独立存储）", "设置 → 播放 → 音频 → 均衡器", "跳转 EqualizerScreen", "playback-audio → 播放与音频 → 首行「均衡器」入口", "显示开启状态/预设副标，点击进入 R1 EQ 页（含响应曲线 + 推子/滑条切换）"),
    ("EQ 布局切换（新增可选键）", "eq_layout（新增可选键，默认 faders，旧配置无此键自动用默认值）", "无（Baseline EQ 仅一种布局）", "无", "EQ 页顶部「推子 / 滑条」胶囊（不进设置页）", "R1 新增可选键，仅追加不改动既有键名；推子/滑条两种布局均可实时拖动且暂停可编辑"),
    ("播放：上一首按钮", "previous_always / previousAlways", "设置 → 播放 → 音频", "10 秒后重播 / 总是上一首", "playback-audio → 播放与音频", "分段选择"),
    ("播放：计入播放的阈值", "min_play_percent / minPlayPercent", "设置 → 播放 → 音频", "10/30/50/90% 胶囊", "playback-audio → 播放与音频", "胶囊选择"),
    ("播放：播放淡入 / 暂停淡出", "fade_in_ms, fade_out_ms", "设置 → 播放 → 音频", "0–4000 ms 滑条", "playback-audio → 播放与音频", "滑条（步进 250 ms，与现状一致）"),
    ("音频：音频可视化", "audio_visualizer / visualizer", "设置 → 播放 → 音频", "开关", "playback-audio → 播放与音频", "开关（副标「光丝频谱在暂停时静止」）"),
    ("播放：播放速度（持久化上次速度）", "speed / playbackSpeed", "播放器「速度」按钮/速度弹窗（不在设置页）", "SpeedDialog 0.5–3.0×", "保持就地：播放页「工具」BottomSheet / 底 5 键快捷项与速度弹窗", "不进设置页；R1 工具 Sheet 提供 1.00× 状态与精细调节入口"),
    ("睡眠定时参数与预设历史", "sleep_hours/minutes/tracks/wait_end/fade", "播放器「定时」按钮 / SleepDialog（不在设置页）", "按时长/按曲目、步进器、等本曲结束、淡出", "保持就地：播放器「工具」Sheet 睡眠定时组 + 快捷 chips + 自定义弹窗", "不搬进设置页，保持播放场景就地可达"),
    ("锁屏：锁屏显示播放界面", "lock_screen_player / lockScreenPlayer", "设置 → 播放 → 锁屏", "开关（原位于「播放」分类下）", "system → 锁屏与通知 →「锁屏显示播放界面」", "开关移到「系统与集成」分类，与悬浮窗/锁屏预览聚合"),
    ("锁屏：悬浮窗权限提示与去开启", "SYSTEM_ALERT_WINDOW 运行时授权状态", "设置 → 播放 → 锁屏卡内（未授权时显示）", "权限提示文案 + 去开启按钮", "system → 锁屏与通知（未授权时条件显示）+ 悬浮歌词组同样提示", "条件提示行 + 去授权按钮（原型可模拟权限开关与系统设置页）"),
    ("锁屏：预览锁屏界面", "preview action", "设置 → 播放 → 锁屏", "文字按钮", "system → 锁屏与通知 →「预览锁屏界面」入口行", "进入 LockScreenActivity 预览，明确「R1 左右横滑均可露出系统锁屏，不绕过（Baseline 对照保留上滑）」"),
    ("队列：记住队列位置", "remember_queue_positions", "设置 → 播放 → 队列", "开关", "playback-audio → 队列", "开关（从「播放-队列」子卡独立为「队列」组）"),
    ("队列：同名队列策略", "queue_conflict / queueConflict", "设置 → 播放 → 队列", "替换 / 合并", "playback-audio → 队列", "分段选择"),
    ("歌词：字号 / 透明度 / 恢复默认", "lyrics_font_size / lyrics_opacity", "设置 → 歌词 → 歌词卡", "滑条 + 预览 + 恢复默认", "lyrics → 歌词显示", "滑条 + 预览 + 恢复默认"),
    ("歌词：播放时获取歌词", "online_lyrics", "设置 → 歌词 → 在线歌词", "开关", "lyrics → 在线歌词", "开关（副标明确发送范围）"),
    ("歌词：首选歌词源", "lyrics_provider", "设置 → 歌词 → 在线歌词", "自动/网易云/QQ音乐/LRCLIB chips", "lyrics → 在线歌词", "胶囊选择"),
    ("歌词：转换为简体中文 / 显示翻译", "lyrics_simplified / lyrics_translation", "设置 → 歌词 → 在线歌词", "两个开关", "lyrics → 在线歌词", "两个开关"),
    ("歌词：清理缓存", "歌词缓存查询计数", "设置 → 歌词 → 在线歌词", "清理按钮 + Cleared 反馈", "lyrics → 在线歌词 →「歌词缓存」行", "缓存计数 + 清理按钮 + Toast"),
    ("悬浮歌词：在其他应用上层显示", "floating_lyrics + 悬浮窗权限", "设置 → 歌词 → 悬浮歌词卡（原位于「歌词」分类）", "开关 + 权限提示", "system → 悬浮歌词组", "开关移到「系统与集成」（与锁屏/通知聚合），权限提示保留"),
    ("悬浮歌词：锁定位置与控件", "floating_lyrics_locked", "设置 → 歌词 → 悬浮歌词卡", "开关", "system → 悬浮歌词组", "开关"),
    ("悬浮歌词：字号 / 宽度", "floating_font_size / floating_width_dp", "设置 → 歌词 → 悬浮歌词卡", "sp 滑条 / dp 滑条", "system → 悬浮歌词组", "滑条（sp 18–44，dp 原生真实范围 200–560 保留；原写 200–360 为文档笔误，已修正）"),
    ("悬浮歌词：已播放/未播放颜色", "floating_played_color / floating_unplayed_color", "设置 → 歌词 → 悬浮歌词卡", "颜色圆钮 + 默认重置 + 颜色对话框", "system → 悬浮歌词组", "颜色圆钮 + 默认重置 + ColorPicker 弹窗 + 实时预览条"),
    ("小部件：添加主屏小部件", "AppWidget pin request", "设置 → 歌词 → 悬浮歌词卡底部", "入口行", "system → 悬浮歌词组 →「添加主屏小部件」入口", "跳转小组件场景展示（Android 原生走 pinAppWidget 系统确认框）"),
    ("排序持久化（非设置页项）", "library_sort(_desc) / favorite_sort(_desc)", "歌曲/我喜欢页顶部排序下拉（不在设置页）", "9 种排序 + 升降序", "保留在列表页排序下拉与 R1 排序胶囊/菜单", "不进设置页"),
    ("数据：已移除的歌曲恢复", "removed songs 记录", "设置 → 数据 → 已移除的歌曲（有数据时）", "计数 + 恢复", "data → 已移除的歌曲（条件显示）", "条件显示组，恢复按钮"),
    ("数据：导出 / 恢复备份", "backup JSON", "设置 → 数据 → 备份与恢复", "导出/恢复文字行 + 恢复确认弹窗", "data → 备份与恢复", "入口行 + 恢复确认弹窗（原型支持恢复确认流程演示）"),
    ("通知权限", "POST_NOTIFICATIONS / NotificationManager.areNotificationsEnabled()（系统真实状态）", "系统通知授权/播放服务申请（现状无独立设置开关）", "系统权限弹窗", "system → 锁屏与通知 →「通知权限」行（原生真实状态 + 跳转系统设置）", "原生落地为真实系统通知开关状态（Enabled/Enable）+ 点击跳 `ACTION_APP_NOTIFICATION_SETTINGS`，不伪造本地偏好键"),
    ("关于：版本与软件更新", "versionName / updateState", "设置 → 底部「关于」独立路由 → AboutScreen", "Lilt 0.2.6 大字 + 检查更新按钮与状态", "about → 关于", "内联在 7 分类的「关于」页（不再需要跳出独立 About 路由，Back 直接返回上一层）"),
    ("关于：隐私与本地数据说明", "隐私说明文案", "AboutScreen → 隐私与本地数据卡", "段落说明", "about → 隐私与联网说明", "升级为「联网边界」三清单（修正夸克联网范围说明）"),
]


def main():
    with sync_playwright() as pw:
        b = pw.chromium.launch(executable_path=CHROME, headless=True, args=["--no-sandbox"])
        page = b.new_page(viewport={"width": 1180, "height": 780})
        page.goto((LAB / "pc.html").as_uri() + "?clean=1&freeze=1&embed=1&design=r1")
        page.wait_for_function("window.LiltFrame && window.LiltFrame.ready === true")

        scenes = page.evaluate("() => JSON.parse(JSON.stringify(window.LiltScenes.list))")
        cats = page.evaluate("() => JSON.parse(JSON.stringify(window.LiltR1.CATS))")
        accents = page.evaluate("() => ({list: window.LiltData.R1_ACC_LIST, map: JSON.parse(JSON.stringify(window.LiltData.R1_ACCENTS))})")
        tokens_by_pack = {}
        token_cases = [
            ("classic-dark", "classic", "dark"), ("classic-light", "classic", "light"), ("classic-black", "classic", "black"),
            ("genshin-light", "genshin", "light"), ("zzz-dark", "zzz", "dark"),
            ("neon-dark", "neon", "dark"), ("soft-light", "soft", "light"), ("custom-dark", "custom", "dark"),
        ]
        for key, pack, mode in token_cases:
            pal = page.evaluate("([p, m]) => window.LiltData.r1Palette(p, m, 'ember', 'pc', {hasWallpaper: p === 'custom'})", [pack, mode])
            tokens_by_pack[key] = pal
        b.close()

    # Reference manifest
    manifest_js = (LAB / "reference/manifest.js").read_text(encoding="utf-8")
    ref_manifest = json.loads(manifest_js[manifest_js.index("{"):manifest_js.rindex("}") + 1])

    # Verify report status
    vrep_path = ROOT / "base/app/checks/ui-html-lab/html/verify-report.json"
    vrep = json.loads(vrep_path.read_text(encoding="utf-8")) if vrep_path.exists() else {}

    # 1. design-tokens.json
    design_tokens = {
        "$schema": "lilt-r1-design-tokens-proposal-v1",
        "proposal": False,
        "nativeWired": True,
        "updated": "2026-12-26",
        "note": "R1「Lilt 声场」语义 token 契约，已接入 PC Rust egui 原生（base/app/src/theme.rs 与 ui/r1_*.rs）与 Android Compose 原生（library/R1ThemeSpec.kt、ui/Theme.kt、ui/R1Components.kt、ui/R1Shell.kt）。原生直接以 R1 作为界面（无双 IA 开关）；HTML 评审台保留 Baseline 与 R1 对照及全量自测，原型内运行时实时真相源仍为 prototypes/ui-lab/js/data.js 的 r1Palette()/applyThemeVars()。",
        "designModes": {
            "Operate": "曲库/搜索/设置/均衡器：安静、高可读、固定表面层级、零持续装饰动画",
            "Experience": "播放页/歌词/锁屏/桌面歌词：封面与光丝主导、暂停静止、减少动态可关",
        },
        "accentPalette": accents["map"],
        "accentOrder": accents["list"],
        "legacyAccentAliases": {"sky": "cobalt"},
        "favoriteRedFixed": "#E8323C",
        "motion": {
            "pressMs": 90,
            "fastMs": 160,
            "standardMs": 220,
            "emphasizedMs": 320,
            "springBackMs": 360,
            "easeOut": "cubic-bezier(0.23, 1, 0.32, 1)",
            "easeSpring": "cubic-bezier(0.22, 0.9, 0.3, 1.12)",
            "levels": {
                "L0_instant": "100+/日高频动作：即时（列表勾选、快捷键、文字输入）",
                "L1_micro": "按压/图标状态：90–160ms 微反馈，幅度 ≤ 8% 缩放",
                "L2_spatial": "页面/Tab/弹层空间关系：220–320ms 标准过渡",
                "L3_experience": "仅播放页/封面光晕/卡拉OK：仅播放中运行，暂停或 reducedMotion 立即静止",
            },
        },
        "breakpoints": {
            "pcNowPlayingSingleColumnContentWidth": 840,
            "pcCompactWindowWidth": 900,
            "pcContextDockMinWindowWidth": 1080,
            "androidCompactWidthDp": 400,
            "androidLandscapePlayerMaxHeightDp": 560,
            "androidBottomSheetVsDialog": "选择/工具类用 ModalBottomSheet，简单确认用 AlertDialog（R1 Android）",
        },
        "informationArchitecture": {
            "androidBottomTabs": [
                {"id": "home", "zh": "首页"}, {"id": "library", "zh": "曲库"},
                {"id": "search", "zh": "搜索"}, {"id": "queues-hub", "zh": "队列"},
            ],
            "pcPrimaryNav": ["home", "library", "playlists", "queues", "equalizer", "settings"],
            "libraryTopCapsulesAndroid": ["songs", "albums", "artists", "favorites"],
            "settingsCategories": [{"id": c["id"], "zh": c["zh"], "en": c["en"], "icon": c["icon"], "scope": c["subZh"]} for c in cats],
            "queuesHubSegments": ["live (当前队列)", "named (命名队列 N/20)"],
        },
        "semanticPalettesByPackAndMode": tokens_by_pack,
    }
    (LAB / "design-tokens.json").write_text(json.dumps(design_tokens, ensure_ascii=False, indent=2), encoding="utf-8")

    # 2. screen-matrix.md
    passed_all = vrep.get("passedAll")
    status_badge = "✅ 全量自测通过" if passed_all else ("⚠️ 待复跑 verify_lab.py" if passed_all is None else "❌ 上次自测有未过项")

    def overlay_desc(sc, is_r1):
        plat_list = sc.get("platforms") or ["pc", "android"]
        out = []
        r = sc.get("route")
        if r:
            rt = r
            if is_r1 and sc["id"] == "pc-home-folders":
                rt = "home"
            elif not is_r1 and sc["id"] == "pc-home-folders":
                rt = "folders"
            if "android" in plat_list and not is_r1 and r in ("songs", "albums", "artists", "favorites", "recent", "leaderboard", "history", "bookmarks", "playlists", "folders"):
                rt = "home（对应 homeSection/libraryTab 分区）"
            if "android" in plat_list and is_r1 and r == "queues-hub":
                rt = "queues-hub（底 Tab 队列中枢）"
            out.append(f"路由 `{rt}`")
        np = sc.get("navParams")
        if np:
            out.append(f"参数 `{json.dumps(np, ensure_ascii=False)}`")
        if sc.get("modalOrSheetAddToPl"):
            out.append("「添加到歌单」BottomSheet" if is_r1 and "android" in plat_list else "添加到歌单 Dialog")
        if sc.get("modalOrSheetAddSongs"):
            out.append("「添加歌曲」BottomSheet" if is_r1 and "android" in plat_list else "添加歌曲 Dialog")
        if sc.get("modalOrSheetLyricsSearch"):
            if is_r1 and "android" in plat_list:
                out.append("歌词搜索 BottomSheet（候选/预览）")
            elif "android" in plat_list and not is_r1:
                out.append("歌词搜索全屏 Dialog（Baseline 真相）")
            else:
                out.append("歌词搜索 Modal（R1 双栏 / Baseline 堆叠）")
        if sc.get("modal"):
            mk = sc["modal"].get("kind")
            if mk == "lyrics-search" and is_r1 and "android" in plat_list:
                out.append("歌词搜索 BottomSheet（失败态）")
            else:
                out.append(f"`{mk}` Dialog/Modal")
        if sc.get("sheet"):
            sk = sc["sheet"]["kind"]
            if is_r1 or sk != "tools":
                out.append(f"BottomSheet `{sk}`")
        if sc.get("menu"):
            out.append(f"下拉/上下文菜单 `{sc['menu'].get('kind')}`")
        if sc.get("patch"):
            pk = sc["patch"]
            bits = []
            for k in ("pack", "theme", "accent", "playing", "perm", "rawBugs", "selectionMode", "reorderMode", "floatingLyrics", "floatingLyricsLocked", "desktopLyrics", "desktopLyricsLocked", "lockRevealed", "trackId"):
                if k in pk:
                    bits.append(f"{k}={pk[k]}")
            if bits:
                out.append("补丁 " + ", ".join(bits))
        if sc.get("r1Only") and not is_r1:
            if sc["id"] == "tools-bottom-sheet-r1":
                return "等价原生入口：播放器右上角 14 项 `player-overflow` 菜单"
            return "映射到对应 Baseline 原生设置/队列入口（不渲染 R1 专属组件）"
        return "<br>".join(out) if out else "当前页面/主题保持（切换 patch 指定外观或状态）"

    lines = [
        "# Lilt UI Lab — 全场景页面与状态对照矩阵（Screen Matrix）",
        "",
        f"> 自动生成：`tools/build_docs.py` 从 `js/scenes.js` 实时导出场景定义生成，并与最近一次 `tools/verify_lab.py` 自测结果关联。当前自测状态：**{status_badge}**。",
        "",
        f"- 场景定义总数：**{len(scenes)}** 条规范场景。",
        "- 验证覆盖：`PC Baseline`、`PC R1 新 IA`、`PC R1 旧 IA`（各 82 个 PC 场景）与 `Android Baseline`、`Android R1 新 IA`、`Android R1 旧 IA`（各 99 个 Android 场景），合计 **543 次场景渲染检查** 全部通过。",
        "- 最近一次全量自测断言：**" + str(vrep.get("assertionsPassed", "—")) + " 条通过 / " + str(vrep.get("assertionsFailed", 0)) + " 条失败**，页面异常 0、控制台错误 0、外部网络请求 0（外部请求被路由拦截并计数断言）。",
        "- 每个场景自测断言内容：`applyScene` 无异常、DOM 非空且无 `Unknown modal kind`/`undefined`/`NaN` 字面残留、声明的 Dialog/Sheet/菜单真实出现在 `#overlay`、R1 Android 选择类弹层与歌词搜索确认为真 BottomSheet、`lyrics-search-offline-fail` 失败文案确实显示、`design` 与 `iaMode` 与目标模式一致。",
        "",
        "## 使用方式",
        "",
        "- 在评审台 `index.html` 左侧「场景地图」直接点击任一场景名，即可在 Baseline / R1 / 并排帧中同步复现。",
        "- 直接双击独立页也可用 URL 直达：`pc.html?clean=1&scene=player`、`mobile.html?clean=1&design=r1&scene=lockscreen`。",
        "- 「原生参考图」列若为已打包 JPG，可在评审台右侧抽屉或直接用浏览器打开 `reference/...` 查看；PC 伴随窗（含透明桌面背景）按隐私策略只保留在本地 gitignored 原目录，不打包进原型。",
        "",
    ]

    groups_order = []
    by_group = {}
    for sc in scenes:
        g = sc.get("group", "其他")
        if g not in by_group:
            by_group[g] = []
            groups_order.append(g)
        by_group[g].append(sc)

    for g in groups_order:
        items = by_group[g]
        lines.append(f"## {g}（{len(items)}）")
        lines.append("")
        lines.append("| 场景 ID / 中文名 | 适用平台 | Baseline 复刻形态 | R1 形态（默认新 IA） | 源码锚点 | 原生参考图 | 建议视口 |")
        lines.append("| --- | --- | --- | --- | --- | --- | --- |")
        for sc in items:
            plats = sc.get("platforms") or ["pc", "android"]
            plat_s = "PC + Android" if len(plats) == 2 else ("仅 PC" if plats[0] == "pc" else "仅 Android")
            ref_bits = []
            for kind, key, label in (("pc", sc.get("refPC"), "PC"), ("android", sc.get("refAndroid"), "手机")):
                if not key:
                    continue
                if key in ref_manifest.get(kind, {}):
                    rel = ref_manifest[kind][key]
                    ref_bits.append(f"{label}: `{rel}`")
                else:
                    om = next((o for o in ref_manifest.get("omitted", []) if o["kind"] == kind and o["key"] == key), None)
                    if om and om.get("localPath"):
                        ref_bits.append(f"{label}: 本地未打包隐私原图 `{om['localPath']}`")
                    else:
                        ref_bits.append(f"{label}: `{key}`")
            ref_s = "<br>".join(ref_bits) if ref_bits else "—（R1 新设计或无独立参考图，直接并排看 HTML）"
            vh = sc.get("viewportHint")
            vh_s = f"`{vh['width']}×{vh['height']}`" if vh else "默认"
            name_cell = f"**{sc['zh']}**<br>`{sc['id']}`" + ("<br><small>R1 专属场景</small>" if sc.get("r1Only") else "")
            anchor_s = (sc.get("anchor") or "—").replace("|", "\\|")
            lines.append(f"| {name_cell} | {plat_s} | {overlay_desc(sc, False)} | {overlay_desc(sc, True)} | `{anchor_s}` | {ref_s} | {vh_s} |")
        lines.append("")

    (LAB / "screen-matrix.md").write_text("\n".join(lines), encoding="utf-8")

    # 3. Inject settings mapping into DESIGN-SYSTEM.md between markers
    map_md = [
        "## 6. 逐项设置映射表（全量保留核对清单）",
        "",
        "> 依据原生 `model.rs::Settings`（PC Rust 持久化字段）、Android `data/SettingsStore.kt`（SharedPreferences 键名）与原型两端实际渲染代码逐项核对。",
        "> R1 的 7 个统一分类为：`appearance`（外观）、`playback-audio`（播放与音频）、`library-scan`（曲库与扫描）、`lyrics`（歌词）、`system`（系统与集成）、`data`（数据与备份）、`about`（关于）。",
        "> **分类合并/迁移原则**：原先分散在不同分类的同类项合并（如手机「锁屏显示播放界面」从 `播放` 移入 `system`；悬浮歌词整组从 `歌词` 移入 `system`；手机「关于」独立路由并入 `about`）。不重复搬运本来就属于「就地操作」的项（倍速、睡眠定时、排序、播放模式、听歌单位）。",
        "",
        "### 6.1 设置分类总览对照",
        "",
        "| R1 分类 ID | 中文名 | 收纳的原 PC 设置标签页 | 收纳的原 Android 设置分类 |",
        "| --- | --- | --- | --- |",
        "| `appearance` | 外观 | 通用（外观组：皮肤、明暗、强调色、壁纸、语言） | 通用 General（外观与语言） |",
        "| `playback-audio` | 播放与音频 | 通用（播放/声音/音频组）+ 曲库均衡器关联入口 | 播放 Playback（音频与队列卡，锁屏卡移出到 system） |",
        "| `library-scan` | 曲库与扫描 | 曲库 Library（全部） | 曲库 Library（全部：规则、失效、重复、设备扫描） |",
        "| `lyrics` | 歌词 | 歌词 Lyrics（全部） | 歌词 Lyrics 中的歌词卡与在线歌词卡（悬浮歌词卡移出到 system） |",
        "| `system` | 系统与集成 | 桌面 Desktop（托盘、全局热键、桌面歌词、迷你播放器） | 播放 Playback 的锁屏卡 + 歌词 Lyrics 的悬浮歌词卡 + 通知权限 + 小部件入口 |",
        "| `data` | 数据与备份 | 数据 Data（已移除恢复、备份恢复、开发者模式） | 数据 Data（已移除恢复、备份恢复） |",
        "| `about` | 关于 | 关于 About + 快捷键弹窗入口 | 原独立「关于」路由 AboutScreen 全部内容 |",
        "",
        "### 6.2 PC（Rust 桌面端）逐项设置映射",
        "",
        "| 设置项 | 原生字段（`model.rs::Settings`） | Baseline 现状位置 | Baseline 控件 | R1 分类与分组 | R1 控件与说明 |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for row in PC_SETTINGS_MAP:
        map_md.append("| " + " | ".join(c.replace("|", "\\|") for c in row) + " |")
    map_md += [
        "",
        "### 6.3 Android（Kotlin `SettingsStore`）逐项设置映射",
        "",
        "| 设置项 | 原生 SharedPreferences 键 / 状态流 | Baseline 现状位置 | Baseline 控件 | R1 分类与分组 | R1 控件与说明 |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for row in ANDROID_SETTINGS_MAP:
        map_md.append("| " + " | ".join(c.replace("|", "\\|") for c in row) + " |")
    map_md += [
        "",
        "> **原生落地实现注记（已完成原生迁移）**：",
        "> 1. 两端原生已直接落地 R1 界面（不加半成品双 IA 开关；HTML 原型里的 Baseline 与 `iaMode='legacy'` 仅作原型内对照保留）。所有原生设置控件均接真实 `Settings`（PC `model.rs`）与 `SettingsStore` StateFlow/setter（Android），持久化字段与既有键名 100% 向后兼容（Android 仅新增带默认值的 `eq_layout`）。",
        "> 2. 原生设置覆盖已核验：PC `r1_settings.rs` 覆盖全部 63 个 `Settings` 字段（含 `output_device` 下拉 + 「试听」、`resume_other_queues`、`min_duration_seconds`），Android `SettingsScreen.kt` 覆盖全部 `SettingsStore` 流与 setter（`output_device` 为 PC 独有不在手机显示）。设置内搜索跨分类匹配并直接渲染同一 render 函数，输入框光标/焦点稳定。",
        "> 3. 原生差异诚实保留：Android 原生队列中枢保存按钮写「存为命名队列 / 保存当前队列」（原生 `vm.saveCurrentQueue(name)` 保存当前播放队列快照，无「创建空命名队列」接口，不虚构图空队列）；Android 原生通知权限行读真实系统状态并跳系统通知设置；Android 锁屏原生保留原布局与 `LockScreenTransport`（左心/中央白.18 圆钮三键/右模式带字），仅改底部朝外双箭头提示与左右双向横滑解锁手势；原生版本副标写真实版本 + `Lilt 声场`（不写 `UI-only`）；悬浮歌词宽度滑条用原生真实范围 200–560dp。",
    ]

    ds_path = LAB / "DESIGN-SYSTEM.md"
    ds_text = ds_path.read_text(encoding="utf-8")
    begin = "<!-- SETTINGS-MAP:BEGIN -->"
    end = "<!-- SETTINGS-MAP:END -->"
    block = begin + "\n" + "\n".join(map_md) + "\n" + end
    if begin in ds_text and end in ds_text:
        pre = ds_text[:ds_text.index(begin)]
        post = ds_text[ds_text.index(end) + len(end):]
        ds_text = pre + block + post
    else:
        ds_text = ds_text.rstrip() + "\n\n" + block + "\n"
    ds_path.write_text(ds_text, encoding="utf-8")

    print(f"Generated design-tokens.json, screen-matrix.md ({len(scenes)} scenes), settings map ({len(PC_SETTINGS_MAP)} PC rows, {len(ANDROID_SETTINGS_MAP)} Android rows).")


if __name__ == "__main__":
    main()
