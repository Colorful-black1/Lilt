# 首次启动与空曲库迭代记录

对应建议：`docs/用户体验优化建议.md` 第一阶段 P0「首次启动、扫描与空曲库引导」。

## 本轮交付

- 桌面端新增空曲库引导：添加音乐文件夹、重新扫描、检查扫描规则。
- 桌面端区分扫描中、扫描失败和空结果；失败时保留已有曲库并提供重试。扫描完成后不再保留顶部提示。
- 扫描遇到不可访问的曲库目录时不再回退到示例曲库，也不把失败当成零首歌曲。
- Android 权限页补充拒绝后的恢复说明；首页提供扫描中与扫描失败反馈，扫描结果在设置 → 设备扫描和曲库中查看。
- Android 扫描按批次写入，已发现的歌曲可以在扫描完成前出现；媒体库读取失败不会清理已有歌曲或个人记录。
- Android 与桌面端都不再在页面顶部保留“扫描完成”提示，避免每次启动或进入页面都要手动收起；扫描中的进度和扫描失败的重试保留，曲库数量与来源继续在设置页查看。
- 深色主题下权限页和空状态标题使用明确的主题文字色；桌面按钮补充辅助技术可识别的按钮角色和名称。

## 验收记录

- 桌面端：`cargo test --locked`，114 项通过，5 项联网 smoke test 按原配置跳过；`cargo build --locked` 通过。
- Android：`testDebugUnitTest assembleDebug` 通过；新增的 `LibraryScanTest` 4 项在 `lilt35` 模拟器上通过。
- Android 手动路径：首次启动 → 拒绝音频权限 → 查看恢复说明 → 重试 → 授权 → 扫描完成；空曲库与文件夹规则入口可见。
- 桌面端手动截图：`base/app/checks/ux-first-run/desktop-empty-light.png`、`desktop-failed-dark.png`。
- Android 手动截图：`android-permission-denied.png`、`android-scan-complete.png`、`android-hidden-by-rules.png`。
- 产品调整：已取消独立品牌开屏与启动动画，移除桌面启动包装器及 Android 自定义 SplashScreen、主题与专项计时代码；直接进入主界面或必要引导。此前 `ux-startup` 目录中的截图和测量仅为历史验证产物，不代表当前启动流程。
- 移除后验证：桌面 116 项测试通过、5 项忽略，独立调试程序构建通过并检查主界面截图；Android 102 项单元测试和 `assembleDebug` 通过，API 35 模拟器冷启动成功进入首页。

## 后续顺序

1. 搜索增强已完成，详见 `docs/ux-search-iteration.md`，继续补充真实大曲库与低性能设备验收。
2. 第二阶段：复核两端高频功能矩阵，再设计版本化跨平台本地备份格式。
