# 原生参考图（本轮 release 实抓精选压缩版）

- 来源：本轮从真实 Lilt release 构建（PC）与专用模拟器 `lilt_ui_ref`（Android）实际抓取的原生界面截图。
- 压缩：PC 宽度上限 1100px / JPEG 84，Android 宽度上限 540px / JPEG 82，由 `../tools/prepare_reference_assets.py` 生成。
- 隐私保护：仅收录 PC 主窗口独立抓屏与 Android 模拟器屏幕截图。PC 伴随窗（桌面歌词锁定态为透明穿透窗、迷你播放器桌面抓屏）的区域截图会带有后方桌面或其他应用窗口像素，因此一律不复制进本目录，仅在本地 gitignored 原目录 `base/app/checks/ui-html-lab/reference/pc/` 保留（`manifest.omitted` 记录路径与原因）。
- 曲库差异说明：部分 PC 原生参考图拍摄时使用了本机原有曲库（如 `7 Rings` 等），而 HTML Baseline 与 R1 统一使用 47 首共享夹具（`js/fixture-data.js`），以便新旧 UI 在完全相同的曲目数据下做结构与交互对比。
- 完整未压缩原图位于（gitignored）：`base/app/checks/ui-html-lab/reference/pc/` 与 `base/app/checks/ui-html-lab/reference/android/`。
