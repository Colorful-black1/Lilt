/* R1 shared model & components — 7 unified settings categories covering EVERY existing
 * setting item on PC and Android, settings search, 6 accents, 6 theme preview cards, status badges. */
(function () {
  'use strict';
  const D = window.LiltData, U = window.LiltUI, I = window.LiltIcons, Store = window.LiltStore;
  const { esc, fmtDur } = D;
  const icon = (name, o) => I.icon(name, o);

  const CATS = [
    { id: 'appearance', icon: 'palette', zh: '外观', en: 'Appearance', subZh: '主题、6 强调色、明暗与语言', subEn: 'Themes, accents, mode & language' },
    { id: 'playback-audio', icon: 'equalizer', zh: '播放与音频', en: 'Playback & audio', subZh: '均衡器、淡入淡出、队列行为', subEn: 'EQ, fades, queue behaviour' },
    { id: 'library-scan', icon: 'folder', zh: '曲库与扫描', en: 'Library & scan', subZh: '目录规则、重扫与重复/失效', subEn: 'Folders, scan & cleanup' },
    { id: 'lyrics', icon: 'lyrics', zh: '歌词', en: 'Lyrics', subZh: '显示、翻译与在线来源', subEn: 'Display, translation & sources' },
    { id: 'system', icon: 'desktopLyrics', zh: '系统与集成', en: 'System & integration', subZh: '桌面/锁屏/悬浮窗与热键', subEn: 'Desktop, lock screen & overlays' },
    { id: 'data', icon: 'backup', zh: '数据与备份', en: 'Data & backup', subZh: '备份恢复、已移除与开发者', subEn: 'Backup, removed & developer' },
    { id: 'about', icon: 'info', zh: '关于', en: 'About', subZh: '版本、更新与隐私说明', subEn: 'Version, updates & privacy' },
  ];
  function catMeta(id) { return CATS.find((c) => c.id === id) || CATS[0]; }
  function catLabel(id, lang) { const c = catMeta(id); return lang === 'zh' ? c.zh : c.en; }

  function r1Switch(label, sub, flag, s, valOverride) {
    const on = valOverride != null ? !!valOverride : !!s[flag];
    return { text: `${label} ${sub || ''}`, html: `<div class="r1-set-row${s.platform === 'android' ? ' first-no' : ''}">
      <div class="grow" style="min-width:0"><div class="rl">${esc(label)}</div>${sub ? `<div class="rs">${esc(sub)}</div>` : ''}</div>
      ${U.switchHtml(on, 'set-setting-flag', { flag }, label)}
    </div>` };
  }
  function r1Link(label, sub, act, data = {}, s, rightText = '') {
    const android = s.platform === 'android';
    return { text: `${label} ${sub || ''}`, html: `<div class="r1-set-row clickable" data-act="${act}"${U.dataAttrs(data)} style="cursor:pointer">
      <div class="grow" style="min-width:0"><div class="rl">${esc(label)}</div>${sub ? `<div class="rs">${esc(sub)}</div>` : ''}</div>
      <div class="row gap6" style="color:var(--muted)">${rightText ? `<span style="font-size:12px;color:var(--muted)">${esc(rightText)}</span>` : ''}${icon('chevronRight', { px: 18, color: 'var(--muted)' })}</div>
    </div>` };
  }
  function r1CustomRow(label, sub, ctrlHtml, textLabel, opts = {}) {
    return { text: `${label} ${sub || ''} ${textLabel || ''}`, html: `<div class="r1-set-row${opts.stack ? ' r1-stack-m' : ''}">
      <div class="grow" style="min-width:0"><div class="rl">${esc(label)}</div>${sub ? `<div class="rs">${esc(sub)}</div>` : ''}</div>
      <div class="row gap6 wrap r1-custom-ctrl" style="justify-content:flex-end">${ctrlHtml}</div>
    </div>` };
  }

  function sliderLine(label, sub, key, min, max, step, val, format, unitText) {
    const v = format ? format(val) : String(val);
    return `<div style="padding:10px 16px;border-top:1px solid var(--border)">
      <div class="row-between" style="margin-bottom:2px"><div><span class="rl" style="font-size:13px">${esc(label)}</span>${sub ? `<span class="muted" style="font-size:11px;margin-left:6px">${esc(sub)}</span>` : ''}</div><b class="mono accent js-setting-val-${key}" style="font-size:12px">${esc(v)}</b></div>
      ${U.rangeHtml({ value: val, min, max, step, act: 'lyrics-setting-slider', data: { key }, label })}` +
      (unitText === '__skip' ? '' : '') + `</div>`;
  }

  function buildSettingsGroupsForCat(s, catId) {
    const android = s.platform === 'android';
    const L2 = (en, zh) => (s.lang === 'zh' ? zh : en);
    const groups = [];
    const G = (title, items) => groups.push({ title, items });

    if (catId === 'appearance') {
      const packCards = D.THEME_PACKS.map((p) => {
        const pal = s.platform === 'android' ? D.r1Palette(p.id, p.fixed === false ? 'light' : 'dark', s.accent, 'android') : D.pcPalette(p.id, p.fixed === false ? 'light' : 'dark', s.accent);
        const selected = s.pack === p.id;
        return `<button type="button" class="r1-theme-prev-card ${selected ? 'selected' : ''}" data-act="set-pack" data-val="${p.id}">
          <div class="r1-theme-prev-top" style="background:${pal.bg}">
            <div style="height:9px;width:56%;border-radius:4px;background:${pal.surfaceHi};margin-bottom:5px"></div>
            <div style="height:6px;width:38%;border-radius:4px;background:${pal.accent};opacity:.85"></div>
            <div class="r1-theme-prev-bar" style="background:${pal.accent};width:28px;right:auto;left:10px;height:6px;border-radius:4px"></div>
          </div>
          <div style="padding:9px 11px 8px"><div class="row-between"><span class="b12" style="font-weight:600">${esc(D.packLabel(p.id, s.lang))}</span>${selected ? icon('check', { px: 14, color: 'var(--accent)' }) : ''}</div></div>
        </button>`;
      }).join('');
      const items = [
        { text: '主题皮肤 Theme pack ' + D.THEME_PACKS.map((p) => D.packLabel(p.id, s.lang)).join(' '), html: `<div style="padding:12px 16px 14px"><div class="row-between" style="margin-bottom:4px"><div class="rl" style="font-size:13px;font-weight:600">${esc(L2('Theme pack', '主题皮肤'))}</div><span class="muted b11">${esc(L2('All 6 skins preserved', '6 套皮肤全部保留'))}</span></div><div class="r1-theme-preview-grid">${packCards}</div></div>` },
      ];
      if (s.pack === 'classic') {
        items.push(r1CustomRow(L2('Theme', '主题模式'), L2('Classic supports all 5 light/dark modes', 'Classic 支持浅色/深色/纯黑/昼夜/跟随系统'),
          U.seg([['light', L2('Light', '浅色')], ['dark', L2('Dark', '深色')], ['black', L2('Black', '纯黑')], ['day_night', L2('Day/Night', '昼夜')], ['system', L2('System', '跟随系统')]].map(([value, label]) => ({ value, label })), s.theme, 'set-theme-mode'), '', { stack: true }));
        items.push({ text: '强调色 Accent ' + D.R1_ACC_LIST.map((k) => D.R1_ACCENTS[k].label).join(' '), html: `<div class="r1-set-row r1-accent-row"><div class="grow"><div class="rl">${esc(L2('Accent', '强调色'))}</div><div class="rs">${esc(L2('6 unified accents on both ends (Gold + Violet)', '两端统一 6 色（保留 PC 琥珀金与 Android 暮紫）'))}</div></div><div class="row gap6 wrap r1-accent-dots" style="max-width:230px;justify-content:flex-end">${D.R1_ACC_LIST.map((k) => { const a = D.R1_ACCENTS[k]; const col = s.theme === 'light' || s.theme === 'day_night' ? a.light : a.dark; const on = s.accent === k; return `<button type="button" data-act="set-accent" data-val="${k}" title="${esc(a.label)}" aria-label="${esc(a.label)}" style="width:30px;height:30px;border-radius:50%;background:${col};display:flex;align-items:center;justify-content:center;color:${D.onAccent(col)};border:2px solid ${on ? 'var(--text)' : 'transparent'};box-shadow:${on ? '0 0 0 2px var(--surface)' : 'none'}">${on ? icon('check', { px: 15 }) : ''}</button>`; }).join('')}</div></div>` });
      } else if (s.pack === 'custom') {
        items.push({ text: L2('Wallpaper', '壁纸'), html: `<div class="r1-set-row"><div class="grow"><div class="rl">${esc(L2('Wallpaper', '自定义壁纸'))}</div><div class="rs ellip">${esc(s.customWallpaperName || 'wallpaper.png')}</div></div><div class="row gap6"><label class="btn btn-ghost btn-sm" style="cursor:pointer">${esc(L2('Choose wallpaper', '选择壁纸'))}<input type="file" accept="image/*" class="sr-only" data-act="file-wallpaper"></label>${btnSm(L2('Clear', '清除'), 'clear-wallpaper')}</div></div>` });
      }
      items.push(r1CustomRow(L2('Language', '语言'), '', U.seg([{ value: 'en', label: 'English' }, { value: 'zh', label: '中文' }], s.lang, 'set-lang')));
      G(L2('Appearance', '外观'), items);
    }

    if (catId === 'playback-audio') {
      const pbItems = [
        r1Link(L2('Equalizer', '均衡器'), s.eq.enabled ? L2('On · ' + s.eq.preset, `已开启 · ${s.eq.preset}`) : L2('Off · 10 bands, 22 presets', '已关闭 · 10 段均衡、22 种预设'), 'r1-goto-eq', {}, s, s.eq.enabled ? L2('On', '开') : L2('Off', '关')),
      ];
      if (!android) {
        const devOpts = [['', L2('System default (Speakers)', '系统默认 (扬声器)')], ['EDIFIER Halo Soundbar', 'EDIFIER Halo Soundbar'], ['USB DAC', 'USB DAC']];
        pbItems.push({ text: L2('Sound output Device output', '声音输出 输出设备'), html: `<div class="r1-set-row"><div class="grow"><div class="rl">${esc(L2('Sound output device', '声音输出'))}</div><div class="rs">${esc(L2('Select audio output device', '选择音频输出设备'))}</div></div><div class="row gap6"><select class="pc-field-input" style="height:30px;font-size:11.5px;width:190px" data-act="select-change" data-target="output-device">${devOpts.map(([v, l]) => `<option value="${esc(v)}" ${String(s.outputDevice || '') === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select>${btnSm(L2('Test', '试听'), 'test-output-demo', { icon: 'volume' })}</div></div>` });
      }
      if (!android) pbItems.push(r1Switch(L2('Gapless playback', '无缝播放'), L2('Play consecutive tracks without gaps', '连续播放曲目时无间隙'), 'gapless', s));
      pbItems.push(r1CustomRow(L2('Previous button', '上一首按钮'), '', U.seg([{ value: '0', label: L2('Restart after 10s', '10 秒后重播') }, { value: '1', label: L2('Always previous', '总是上一首') }], s.previousAlways ? '1' : '0', 'r1-prev-btn')));
      pbItems.push(r1CustomRow(L2('Play counts after', '计入播放的阈值'), L2('Fraction of track needed to count a play', '播放达到该比例后计入一次播放'), [10, 30, 50, 90].map((v) => `<button type="button" class="chip ${s.minPlayPercent === v ? 'selected' : ''}" style="height:28px;padding:0 10px;font-size:11.5px" data-act="set-min-play-pct" data-val="${v}">${v}%</button>`).join('')));

      const fadeRow = (label, key, val) => ({
        text: `${label} 淡入 淡出 fade`,
        html: `<div style="padding:10px 16px;border-top:1px solid var(--border)"><div class="row-between"><span class="rl" style="font-size:13px">${esc(label)}</span><b class="mono accent js-setting-val-${key}" style="font-size:12px">${val <= 0 ? L2('Off', '关闭') : (android ? (val / 1000).toFixed(1) + ' s' : val + ' ms')}</b></div>${U.rangeHtml({ value: val, min: 0, max: 4000, step: 250, act: 'r1-fade-slider', data: { key }, label })}</div>`,
      });
      pbItems.push(fadeRow(L2('Fade in on play', android ? '播放淡入' : '播放时淡入'), 'fadeInMs', s.fadeInMs || 0));
      pbItems.push(fadeRow(L2('Fade out on pause', android ? '暂停淡出' : '暂停时淡出'), 'fadeOutMs', s.fadeOutMs || 0));
      pbItems.push(r1Switch(L2('Audio visualizer', '音频可视化'), L2('Light-strand spectrum pauses when music pauses', '光丝频谱在暂停时静止'), 'visualizer', s));
      if (!android) {
        pbItems.push(r1Switch(L2('ReplayGain volume', 'ReplayGain 音量'), L2('Normalize track loudness', '平衡不同曲目的响度'), 'normalize', s));
        pbItems.push(r1Switch(L2('Equalizer per device', '按设备保存均衡器'), '', 'eqPerDevice', s));
      }
      G(L2('Audio & playback', '播放与音频'), pbItems);

      const qItems = [
        r1Switch(L2('Remember queue positions', '记住队列位置'), '', 'rememberQueuePositions', s),
        r1CustomRow(L2(android ? 'Same-name queue' : 'Queue name conflict', android ? '同名队列' : '队列同名时'), L2('Merge keeps existing items', '合并保留已有曲目'), U.seg([{ value: 'replace', label: L2('Replace', '替换') }, { value: 'merge', label: L2('Merge', '合并') }], s.queueConflict, 'set-queue-conflict')),
      ];
      if (!android) qItems.push(r1Switch(L2('Jump to the next queue', '跳转到下一个队列'), '', 'jumpQueues', s));
      G(L2('Queues', '队列'), qItems);
    }

    if (catId === 'library-scan') {
      const onlyFlag = android ? 'includeOnly' : 'onlyScanChosen';
      const items = [
        r1Switch(L2(android ? 'Include-only folders' : 'Scan only chosen folders', android ? '仅包含指定文件夹' : '仅扫描指定文件夹'), L2('Only scan/play folders marked as included', '仅处理包含规则中的文件夹'), onlyFlag, s),
      ];
      if (!android) {
        items.push(r1CustomRow(L2('Folder structure', '文件夹结构'), '', U.seg([{ value: 'lin', label: L2('Linear', '平铺') }, { value: 'hier', label: L2('Hierarchical', '层级') }], s.folderHierarchical ? 'hier' : 'lin', 'r1-folder-struct')));
        items.push(r1Switch(L2('Scan hidden folders', '扫描隐藏文件夹'), '', 'scanHidden', s));
        items.push(r1Switch(L2('Scan on start', '启动时扫描'), '', 'scanOnStart', s));
      }
      const scanStatus = L2(`${s.tracks.length} tracks in library · ${Store.visibleTracks().length} visible`, `曲库共 ${s.tracks.length} 首 · 当前可见 ${Store.visibleTracks().length} 首`);
      items.push({ text: `${L2('Device scan Rescan library', android ? '设备扫描 重新扫描' : '立即重扫')}`, html: `<div class="r1-set-row"><div class="grow"><div class="rl">${esc(L2('Device scan', '设备扫描'))}</div><div class="rs">${esc(s.scanState === 'scanning' ? L2('Scanning…', '正在扫描…') : scanStatus)}</div></div><div class="row gap6">${!android ? btnSm(L2('Add folder', '添加文件夹'), 'pc-add-folder-demo', { icon: 'add' }) : ''}${btnSm(L2('Rescan', '重新扫描'), 'rescan-r1', { icon: 'refresh' })}</div></div>` });

      if (!android) {
        const rootHtml = s.libraryRoots.map((r) => `<div class="row-between" style="padding:6px 0;font-size:12px"><div class="grow" style="min-width:0"><div class="ellip">${esc(r.name)}</div><div class="mono muted ellip" style="font-size:10.5px">${esc(r.path)}</div></div>${icon('chevronRight', { px: 14, color: 'var(--faint)' })}</div>`).join('');
        items.push({ text: L2('Library folders roots', '曲库文件夹根目录'), html: `<div style="padding:8px 16px;border-top:1px solid var(--border)">${rootHtml}</div>` });
        const rulesHtml = `<div style="padding:10px 16px;border-top:1px solid var(--border)">
          <div class="row-between wrap gap6"><span class="b12 muted">${esc(L2('Excluded', '排除'))} (${s.excluded.length})</span>${btnSm(L2('Exclude a folder', '排除文件夹'), 'pc-add-exclude-demo')}</div>
          ${s.excluded.map((p) => `<div class="row-between b11 mono muted" style="margin-top:4px"><span class="ellip">${esc(p)}</span><button type="button" class="btn btn-text btn-sm" data-act="pc-remove-rule" data-path="${esc(p)}" data-kind="exclude" style="padding:0 4px">${esc(L2('Remove', '移除'))}</button></div>`).join('')}
          <div class="row-between wrap gap6" style="margin-top:10px"><span class="b12 muted">${esc(L2('Included', '包含'))} (${s.included.length})</span>${btnSm(L2('Include a folder', '包含文件夹'), 'pc-add-include-demo')}</div>
          ${s.included.map((p) => `<div class="row-between b11 mono muted" style="margin-top:4px"><span class="ellip">${esc(p)}</span><button type="button" class="btn btn-text btn-sm" data-act="pc-remove-rule" data-path="${esc(p)}" data-kind="include" style="padding:0 4px">${esc(L2('Remove', '移除'))}</button></div>`).join('')}
        </div>`;
        items.push({ text: L2('Excluded included folders rules 排除 包含', '排除文件夹 包含文件夹'), html: rulesHtml });
        items.push(r1CustomRow(L2('Skip files shorter than', '忽略短于'), L2('Minimum duration filter (seconds)', '短于此时长的文件不入库'), `<input type="number" min="0" max="120" value="${s.minDurationSec}" class="pc-field-input mono" style="width:64px;height:30px;text-align:center" data-act="pc-min-dur-change"><span class="muted b11">s</span>`));
      } else {
        items.push(r1Link(L2('Folder rules', '文件夹规则'), L2(`${s.excluded.length} excluded · ${s.included.length} included`, `${s.excluded.length} 条排除 · ${s.included.length} 条包含`), 'navigate', { route: 'rules' }, s));
      }
      G(L2('Scan & folders', '扫描与文件夹'), items);

      G(L2('Library maintenance', '曲库维护'), [
        r1Link(L2('Missing files', '失效文件'), L2('Reconnect moved tracks without losing data', '重新关联移动过的文件，保留歌单与统计'), 'open-missing', {}, s, `${s.missingEntries.length}`),
        r1Link(L2('Duplicate songs', '重复歌曲'), L2('Report only — never deletes audio files', '仅报告重复，绝不删除音频文件'), 'open-duplicates', {}, s),
      ]);
    }

    if (catId === 'lyrics') {
      const fsUnit = android ? 'sp' : 'px';
      const fsMin = android ? 12 : 10, fsMax = 24;
      G(L2('Lyrics appearance', '歌词显示'), [
        { text: L2('Font size', '字号'), html: `<div style="padding:10px 16px"><div class="row-between"><span class="rl" style="font-size:13px">${esc(L2('Font size', '字号'))}</span><b class="mono accent js-setting-val-lyricsFontSize" style="font-size:12px">${Number(s.lyricsFontSize).toFixed(1)} ${fsUnit}</b></div>${U.rangeHtml({ value: s.lyricsFontSize, min: fsMin, max: fsMax, step: 0.5, act: 'lyrics-setting-slider', data: { key: 'lyricsFontSize' }, label: 'font size' })}</div>` },
        { text: L2('Opacity', '透明度'), html: `<div style="padding:10px 16px;border-top:1px solid var(--border)"><div class="row-between"><span class="rl" style="font-size:13px">${esc(L2('Opacity', '透明度'))}</span><b class="mono accent js-setting-val-lyricsOpacity" style="font-size:12px">${Math.round(s.lyricsOpacity)} %</b></div>${U.rangeHtml({ value: s.lyricsOpacity, min: android ? 35 : 30, max: 100, step: android ? 5 : 1, act: 'lyrics-setting-slider', data: { key: 'lyricsOpacity' }, label: 'opacity' })}</div>` },
        { text: L2('Preview restore defaults', '预览 恢复默认'), html: `<div style="padding:10px 16px 14px;border-top:1px solid var(--border)"><div class="js-lyrics-setting-preview-main" style="font-size:${s.lyricsFontSize + 2}px;font-weight:600;color:var(--accent);opacity:${s.lyricsOpacity / 100};line-height:1.45">${esc(L2('Glass horizon, open wide', '玻璃地平线，向远处展开'))}</div><div class="js-lyrics-setting-preview-sub" style="font-size:${s.lyricsFontSize}px;color:var(--text);opacity:${s.lyricsOpacity / 100};line-height:1.45">${esc(L2('A steady pulse beneath the floor', '地板下稳定的脉搏'))}</div><div style="text-align:right;margin-top:8px">${btnSm(L2('Restore defaults', '恢复默认'), 'lyrics-setting-reset', { icon: 'refresh' })}</div></div>` },
      ]);
      const provChips = [['auto', L2('Automatic', '自动')], ['netease', L2('NetEase', '网易云')], ['qq', L2('QQ Music', 'QQ音乐')], ['lrclib', 'LRCLIB']].map(([v, l]) => `<button type="button" class="chip ${s.lyricsProvider === v ? 'selected' : ''}" style="height:30px;font-size:12px;padding:0 11px" data-act="set-lyrics-provider" data-val="${v}">${esc(l)}</button>`).join('');
      G(L2('Online lyrics', '在线歌词'), [
        r1Switch(L2('Fetch lyrics while playing', '播放时获取歌词'), L2('Sends title, artist, album and duration only', '仅发送歌名、艺术家、专辑与时长'), 'onlineLyrics', s),
        { text: L2('Preferred source NetEase QQ LRCLIB', '首选歌词源 网易云 QQ LRCLIB'), html: `<div style="padding:10px 16px;border-top:1px solid var(--border)"><div class="rl" style="font-size:13px;margin-bottom:8px">${esc(L2('Preferred source', '首选歌词源'))}</div><div class="row gap6 wrap">${provChips}</div></div>` },
        r1Switch(L2('Convert to Simplified Chinese', '转换为简体中文'), '', 'lyricsSimplified', s),
        r1Switch(L2('Show translation', '显示翻译'), L2('Shows // translation lines under original text', '在原歌词下方显示 // 译文行'), 'lyricsTranslation', s),
        { text: L2('Clear cache', '清理缓存'), html: `<div class="r1-set-row"><div class="grow"><div class="rl">${esc(L2('Lyrics cache', '歌词缓存'))}</div><div class="rs">${s.lyricsCacheCount} ${esc(L2('cached lookup(s)', '条缓存查询'))}</div></div>${btnSm(L2('Clear cache', '清理缓存'), 'clear-lyrics-cache', { icon: 'trash' })}</div>` },
      ]);
    }

    if (catId === 'system') {
      if (!android) {
        G(L2('Desktop integration', '桌面集成'), [
          r1Switch(L2('Close to tray', '关闭到托盘'), '', 'closeToTray', s),
          r1Switch(L2('Minimize to tray', '最小化到托盘'), '', 'minimizeToTray', s),
          r1Switch(L2('Global hotkeys', '全局热键'), '', 'globalHotkeys', s),
          { text: L2('Keyboard shortcuts global hotkeys', '全局快捷键 热键'), html: `<div style="padding:10px 16px;border-top:1px solid var(--border)">${[['Ctrl + Alt + Space', L2('Play / pause', '播放 / 暂停')], ['Ctrl + Alt + ←', L2('Previous track', '上一首')], ['Ctrl + Alt + →', L2('Next track', '下一首')], ['Ctrl + Alt + ↑ / ↓', L2('Volume ±5%', '音量 ±5%')], ['Ctrl + Alt + L', L2('Desktop lyrics', '桌面歌词')]].map(([k, l]) => `<div class="row-between" style="padding:4px 0;font-size:11.5px"><span class="mono accent">${esc(k)}</span><span>${esc(l)}</span></div>`).join('')}<div style="margin-top:8px">${btnSm(L2('Keyboard shortcuts', '键盘快捷键'), 'open-shortcuts-modal', { icon: 'gauge' })}</div></div>` },
        ]);
        const colorCtrl = (key, col, customFlag) => `<label class="row gap6" style="cursor:pointer"><span style="width:26px;height:26px;border-radius:8px;background:${col};display:inline-block;border:1px solid var(--border-strong)"></span><input type="color" value="${col}" data-act="r1-dl-color" data-key="${key}" style="width:0;height:0;opacity:0;position:absolute"></label>${customFlag ? `<button type="button" class="btn btn-ghost btn-sm" data-act="r1-dl-color-reset" data-key="${key}">↺</button>` : ''}`;
        G(L2('Desktop lyrics & mini player', '桌面歌词与迷你播放器'), [
          r1Switch(L2('Desktop lyrics', '桌面歌词'), '', 'desktopLyrics', s),
          r1Switch(L2('Lock desktop lyrics', '锁定桌面歌词'), '', 'desktopLyricsLocked', s),
          { text: L2('Desktop lyric size A-', '桌面歌词字号'), html: `<div class="r1-set-row"><div class="grow"><div class="rl">${esc(L2('Desktop lyric size', '桌面歌词字号'))}</div><div class="rs mono js-setting-val-desktopLyricSize">${Number(s.desktopLyricSize).toFixed(1)} px</div></div><div class="row gap6">${btnSm('A−', 'r1-dl-size-step', { attrs: ' data-delta="-2"' })}${U.rangeHtml({ value: s.desktopLyricSize, min: 18, max: 56, step: 1, act: 'r1-dl-size-slider', label: 'desktop size' })}${btnSm('A+', 'r1-dl-size-step', { attrs: ' data-delta="2"' })}</div></div>` },
          { text: L2('Played lyric color', '已播放歌词颜色'), html: `<div class="r1-set-row"><div class="grow rl">${esc(L2('Played lyric color', '已播放歌词颜色'))}</div>${colorCtrl('desktopLyricPlayedColor', s.desktopLyricPlayedColor, s.desktopLyricCustomPlayed)}</div>` },
          { text: L2('Remaining lyric color', '未播放歌词颜色'), html: `<div class="r1-set-row"><div class="grow rl">${esc(L2('Remaining lyric color', '未播放歌词颜色'))}</div>${colorCtrl('desktopLyricUnplayedColor', s.desktopLyricUnplayedColor, s.desktopLyricCustomUnplayed)}</div>` },
          { text: L2('Lyric color preview', '颜色预览'), html: `<div style="padding:10px 16px;border-top:1px solid var(--border);font-size:16px;background:var(--bg)"><span style="color:${s.desktopLyricPlayedColor}">${esc(L2('Played part', '已播放部分'))}</span><span class="muted"> / </span><span style="color:${s.desktopLyricUnplayedColor}">${esc(L2('remaining part', '未播放部分'))}</span></div>` },
          r1Switch(L2('Mini player', '迷你播放器'), L2('Floating compact player window', '悬浮迷你播放窗口'), 'miniPlayerSetting', s),
          { text: L2('Preview windows mini desktop', '预览伴随窗口'), html: `<div class="r1-set-row"><div class="grow rl">${esc(L2('Companion windows preview', '伴随窗口预览'))}</div><div class="row gap6">${btnSm(L2('Desktop lyrics', '桌面歌词'), 'r1-preview-companion', { attrs: ' data-target="desktop-lyrics"' })}${btnSm(L2('Mini player', '迷你播放器'), 'r1-preview-companion', { attrs: ' data-target="mini-player"' })}</div></div>` },
          r1Link(L2('Tray & SMTC scene', '系统托盘与媒体控制示意'), L2('Inspect tray menu and Windows media overlay', '查看托盘菜单与系统媒体控制卡片'), 'r1-goto-tray-scene', {}, s),
        ]);
      } else {
        G(L2('Floating lyrics', '悬浮歌词'), [
          r1Switch(L2('Show over other apps', '在其他应用上层显示'), '', 'floatingLyrics', s),
          ...(!s.overlayPerm ? [{ text: L2('Overlay permission grant', '悬浮窗权限 去授权'), html: `<div class="r1-set-row"><div class="grow"><div class="rs accent">${esc(L2('Overlay permission is not granted yet.', '尚未授予悬浮窗权限。'))}</div></div>${btnSm(L2('Grant', '去授权'), 'grant-overlay-permission')}</div>` }] : []),
          r1Switch(L2('Lock position and controls', '锁定位置与控件'), '', 'floatingLyricsLocked', s),
          { text: L2('Floating size', '悬浮歌词字号'), html: `<div style="padding:10px 16px;border-top:1px solid var(--border)"><div class="row-between"><span class="rl" style="font-size:13px">${esc(L2('Floating size', '悬浮歌词字号'))}</span><b class="mono accent js-setting-val-floatingFontSize" style="font-size:12px">${Number(s.floatingFontSize).toFixed(1)} sp</b></div>${U.rangeHtml({ value: s.floatingFontSize, min: 18, max: 44, step: 0.5, act: 'lyrics-setting-slider', data: { key: 'floatingFontSize' } })}</div>` },
          { text: L2('Floating width', '悬浮歌词宽度'), html: `<div style="padding:10px 16px;border-top:1px solid var(--border)"><div class="row-between"><span class="rl" style="font-size:13px">${esc(L2('Floating width', '悬浮歌词宽度'))}</span><b class="mono accent js-setting-val-floatingWidthDp" style="font-size:12px">${Math.round(s.floatingWidthDp)} dp</b></div>${U.rangeHtml({ value: s.floatingWidthDp, min: 200, max: 360, step: 10, act: 'lyrics-setting-slider', data: { key: 'floatingWidthDp' } })}</div>` },
          ...[
            ['played', L2('Played color', '已播放颜色'), s.floatingPlayedColor, s.floatingPlayedCustom],
            ['unplayed', L2('Unplayed color', '未播放颜色'), s.floatingUnplayedColor, s.floatingUnplayedCustom],
          ].map(([k, l, col, cust]) => ({ text: `${l} ${k === 'played' ? '已播放颜色' : '未播放颜色'}`, html: `<div class="r1-set-row"><div class="grow rl" style="font-size:13px">${esc(l)}</div><div class="row gap6">${cust ? btnSm(L2('Default', '默认'), 'reset-float-color', { attrs: ` data-which="${k}"` }) : ''}<button type="button" data-act="open-color-picker" data-target="${k}" style="width:28px;height:28px;border-radius:50%;background:${col};border:2px solid rgba(255,255,255,.3)" aria-label="${esc(l)}"></button></div></div>` })),
          { text: L2('Floating preview', '悬浮歌词预览'), html: `<div style="padding:10px 16px 12px;border-top:1px solid var(--border);background:#16120F"><div style="color:${s.floatingPlayedColor};font-weight:700;font-size:15px">晚风穿过空荡的站台</div><div style="color:${s.floatingUnplayedColor};font-size:14px;margin-top:3px">我把旧车票折成一只小船</div></div>` },
          r1Link(L2('Add home screen widget', '添加主屏小部件'), L2('Pin Lilt 4×2 playback widget to home screen', '将 Lilt 播放小部件固定到桌面'), 'open-widget-scene', {}, s),
        ]);
        G(L2('Lock screen & notification', '锁屏与通知'), [
          r1Switch(L2('Show the player on the lock screen', '锁屏显示播放界面'), '', 'lockScreenPlayer', s),
          ...(!s.overlayPerm ? [{ text: L2('Overlay permission lock screen', '悬浮窗权限'), html: `<div class="r1-set-row"><div class="grow"><div class="rs">${esc(L2('Overlay permission is not granted yet, so automatic display may be blocked.', '尚未授予悬浮窗权限，自动弹出可能被系统拦截。'))}</div></div>${btnSm(L2('Grant', '去授权'), 'grant-overlay-permission')}</div>` }] : []),
          r1Link(L2('Preview lock screen', '预览锁屏界面'), L2('Swipe left/right shows system keyguard, never bypasses it', '左右滑均可露出系统锁屏，不会绕过系统锁屏'), 'toggle-lockscreen-preview-perm', {}, s),
          r1Link(L2('Media notification & shade', '媒体通知与通知栏'), L2('Inspect MediaStyle notification card', '查看系统媒体样式通知卡片'), 'navigate', { route: 'notification' }, s),
          r1Switch(L2('Notifications permission', '通知权限'), L2('Allows media playback notification', '用于显示媒体播放通知'), 'notificationPerm', s),
        ]);
      }
    }

    if (catId === 'data') {
      if (s.removedSongs.length) {
        G(L2('Removed songs', '已移除的歌曲'), [
          { text: L2('Removed songs restore', '已移除的歌曲 恢复'), html: `<div class="r1-set-row"><div class="grow"><div class="rl">${s.removedSongs.length} ${esc(L2('removed', '首已移除'))}</div><div class="rs">${esc(L2('Files stayed on disk', '本地文件未被删除'))}</div></div>${btnSm(L2('Restore', '恢复'), 'restore-removed-songs', { icon: 'refresh' })}</div>` },
        ]);
      }
      G(L2('Backup & restore', '备份与恢复'), [
        r1Link(L2('Export backup', '导出备份'), L2('JSON backup of playlists, queues, tags & settings', '导出歌单、队列、标签与设置 JSON'), 'export-backup-toast', {}, s),
        r1Link(L2('Restore backup', '恢复备份'), L2('Previews contents before replacing local data', '恢复前预览备份内容，确认后再替换'), 'restore-backup-prompt', {}, s),
      ]);
      if (!android) {
        G(L2('Developer', '开发者'), [r1Switch(L2('Developer mode', '开发者模式'), L2('Enables local diagnostics console (UI state)', '开启本地诊断（仅本地状态）'), 'developerMode', s)]);
      }
    }

    if (catId === 'about') {
      G(L2('About Lilt', '关于'), [
        { text: L2('About version Lilt 0.2.6', '关于 版本'), html: `<div style="padding:14px 16px"><div class="row-between"><div><div style="font-size:22px;font-weight:700;color:var(--accent);letter-spacing:-.02em">Lilt</div><div class="muted b12">${esc(L2('0.2.6 · 声场 (R1 Design Preview)', '0.2.6 · 声场 R1 设计预览（UI-only）'))}</div></div>${icon('musicNote', { style: 'm3', px: 30, color: 'var(--accent)' })}</div>` + updateInlineHtml(s) + `</div>` },
        r1Link(L2('Keyboard shortcuts', '键盘快捷键'), '', 'open-shortcuts-modal', {}, s),
      ]);
      G(L2('Privacy & network truth', '隐私与联网说明'), [
        { text: L2('Privacy network online lyrics Quark updates', '隐私 联网 夸克 歌曲宝 更新'), html: `<div style="padding:12px 16px;font-size:12.5px;line-height:1.7;color:var(--muted)">
          <div><b style="color:var(--text)">${esc(L2('Local by default:', '默认本地：'))}</b>${esc(L2(' Playlists, queues, favourites, listening history and lyrics stay on this device.', '歌单、队列、收藏、听歌记录与歌词只保存在本机。'))}</div>
          <div style="margin-top:4px"><b style="color:var(--text)">${esc(L2('When network is used:', '会联网的三个明确入口：'))}</b></div>
          <div>1. ${esc(L2('Online lyrics (when enabled): sends title/artist/album/duration to lyric providers.', '在线歌词（开启时）：向歌词源发送歌名/歌手/专辑/时长。'))}</div>
          <div>2. ${esc(L2('Quark finder / online search: entering the Android Quark page loads third-party gequbao WebView; paste-link decoding is always local and offline.', '夸克在线找歌：进入「在线找歌」页会加载第三方歌曲宝 WebView；粘贴链接解码始终纯本地。'))}</div>
          <div>3. ${esc(L2('Update check: only when you tap "Check for updates".', '检查更新：仅在手动点击「检查更新」时。'))}</div>
        </div>` },
      ]);
    }

    return groups;
  }

  function btnSm(label, act, opts = {}) {
    const iconHtml = opts.icon ? icon(opts.icon, { px: 14 }) : '';
    return `<button type="button" class="btn btn-ghost btn-sm" data-act="${esc(act)}"${opts.attrs || ''} style="height:28px;padding:0 10px;font-size:11.5px">${iconHtml}<span>${esc(label)}</span></button>`;
  }

  function updateInlineHtml(s) {
    const st = s.updateState || 'idle';
    const L2 = (en, zh) => (s.lang === 'zh' ? zh : en);
    let stHtml = `<span class="muted">${esc(L2('Current version', '当前版本'))}: 0.2.6</span>`;
    if (st === 'checking') stHtml = `<span class="accent">${esc(L2('Checking GitHub Releases… (simulated offline)', '正在检查 GitHub Releases…（本地模拟）'))}</span>`;
    else if (st === 'latest') stHtml = `<span class="accent">${esc(L2('You are up to date (latest v0.2.6).', '已是最新版本（最新 v0.2.6）。'))}</span>`;
    else if (st === 'error') stHtml = `<span class="danger">${esc(L2('Update check failed (offline prototype)', '检查更新失败（离线原型未联网）'))}</span>`;
    return `<div class="row-between wrap gap8" style="margin-top:14px"><div style="font-size:12px">${stHtml}</div><div class="row gap6">${btnSm(L2('Check for updates', '检查更新'), 'check-updates-inline')}</div></div>`;
  }

  // Filter groups by query (case-insensitive over Chinese & English search text)
  function renderSettingsBodyR1(s, platform) {
    const L2 = (en, zh) => (s.lang === 'zh' ? zh : en);
    const q = (s.settingsSearch || '').trim().toLowerCase();
    const allCats = CATS.map((c) => ({ cat: c, groups: buildSettingsGroupsForCat(s, c.id) }));

    let groupsToRender = [];
    if (q) {
      for (const { cat, groups } of allCats) {
        const matchedItems = [];
        for (const g of groups) {
          for (const it of g.items) {
            if ((it.text || '').toLowerCase().includes(q)) {
              matchedItems.push(it);
            }
          }
        }
        if (matchedItems.length) {
          groupsToRender.push({ catId: cat.id, title: catLabel(cat.id, s.lang) + ' · ' + L2('matches', '匹配项'), items: matchedItems });
        }
      }
    } else {
      const cur = allCats.find((x) => x.cat.id === s.settingsCatR1) || allCats[0];
      groupsToRender = cur.groups.map((g) => ({ catId: cur.cat.id, title: g.title, items: g.items }));
    }

    const groupsHtml = groupsToRender.length
      ? groupsToRender.map((g) => `<div class="r1-set-group ${platform === 'android' ? 'r1-m-set-group' : ''}" ${platform === 'android' ? 'style="margin:0 16px 12px"' : ''}>
          <div class="${platform === 'android' ? 'r1-m-set-group-title' : 'r1-set-group-head'}">${esc(g.title)}</div>
          ${g.items.map((it) => it.html).join('')}
        </div>`).join('')
      : `<div class="card" style="margin:0 16px;text-align:center;padding:30px 16px"><div class="b13" style="font-weight:600">${esc(L2('No settings match', '没有匹配的设置项'))}</div><div class="muted b12" style="margin-top:6px">${esc(s.settingsSearch)}</div></div>`;

    if (platform === 'android') {
      return `<div class="r1-m-set-search">${icon('search', { px: 17, color: 'var(--muted)' })}<input type="text" value="${esc(s.settingsSearch || '')}" placeholder="${esc(L2('Search all settings…', '搜索全部设置项…'))}" data-act="settings-search-input" id="r1-settings-search-input" autocomplete="off">${s.settingsSearch ? `<button type="button" class="m3-icon-btn" style="width:28px;height:28px" data-act="r1-clear-settings-search">${icon('close', { px: 15 })}</button>` : ''}</div>
        <div class="r1-m-cat-chip-row">${CATS.map((c) => `<button type="button" class="r1-m-cap ${s.settingsCatR1 === c.id && !q ? 'selected' : ''}" data-act="r1-settings-cat" data-val="${c.id}">${esc(catLabel(c.id, s.lang))}</button>`).join('')}</div>
        <div id="settings-search-results">${groupsHtml}</div>`;
    }

    // PC: top category tabs + search input above, full-width settings groups below (no left category rail).
    return `<div class="r1-set-topbar">
      <div class="r1-set-top-tabs" role="tablist">${CATS.map((c) => `<button type="button" role="tab" aria-selected="${s.settingsCatR1 === c.id && !q}" class="r1-set-top-tab ${s.settingsCatR1 === c.id && !q ? 'selected' : ''}" data-act="r1-settings-cat" data-val="${c.id}">${icon(c.icon, { px: 15 })}<span>${esc(catLabel(c.id, s.lang))}</span></button>`).join('')}</div>
      <div class="r1-set-top-search"><div class="r1-m-set-search" style="margin:0;background:var(--surface)">${icon('search', { px: 16, color: 'var(--muted)' })}<input type="text" value="${esc(s.settingsSearch || '')}" placeholder="${esc(L2('Search settings', '搜索设置'))}" data-act="settings-search-input" id="r1-settings-search-input" autocomplete="off"></div></div>
    </div>
    <div id="settings-search-results">${groupsToRender.length ? groupsHtml : ''}${q && !groupsToRender.length ? `<div class="r1-card" style="padding:28px;text-align:center"><b>${esc(L2('No settings match', '没有匹配的设置项'))}</b><div class="muted b12" style="margin-top:6px">“${esc(s.settingsSearch)}”</div></div>` : ''}</div>`;
  }

  // Update live search results container only (preserves caret/focus on search input)
  function updateSettingsSearchDom(s, platform) {
    const target = document.getElementById('settings-search-results');
    if (!target) return;
    const full = renderSettingsBodyR1(s, platform);
    const tmp = document.createElement('div');
    tmp.innerHTML = full;
    const src = tmp.querySelector('#settings-search-results');
    target.innerHTML = src ? src.innerHTML : '';
    // Also update category chip selected state without rebuilding input
    document.querySelectorAll('[data-act="r1-settings-cat"]').forEach((el) => {
      const on = el.dataset.val === s.settingsCatR1 && !(s.settingsSearch || '').trim();
      el.classList.toggle('selected', on);
      el.setAttribute('aria-selected', on ? 'true' : 'false');
    });
  }

  // Non-default status badges summary line (used in player pages / bars — ONLY appears when non-default!)
  function activeStatusBadges(s, opts = {}) {
    const L2 = (en, zh) => (s.lang === 'zh' ? zh : en);
    const badges = [];
    if (s.speed !== 1) badges.push({ label: `${Number(s.speed).toFixed(2)}×`, act: 'open-speed-modal' });
    if (s.abA != null) badges.push({ label: s.abB != null ? `A-B ${fmtDur(s.abA)}–${fmtDur(s.abB)}` : `A ${fmtDur(s.abA)}`, act: opts.android ? 'r1-tools-sheet' : 'toggle-r1-tools-pop' });
    if (s.stopAfter) badges.push({ label: L2('Stop after track', '单曲停'), act: 'toggle-stop-after' });
    if (s.sleep.active) badges.push({ label: s.sleep.mode === 'tracks' ? `${s.sleep.tracksLeft}${L2(' left', ' 首')}` : `⏱ ${fmtDur(Math.max(0, s.sleep.remainingSec))}`, act: 'open-sleep-modal' });
    if (s.eq.enabled) badges.push({ label: 'EQ', act: 'r1-goto-eq' });
    if (opts.android && s.floatingLyrics) badges.push({ label: L2('Overlay', '悬浮词'), act: 'toggle-floating-lyrics' });
    if (!badges.length) return '';
    return `<div class="${opts.android ? 'r1-m-status-line' : 'r1-pb-badges'}">${badges.map((b) => `<button type="button" class="${opts.android ? 'r1-m-status-pill' : 'r1-badge-chip'}" data-act="${b.act}">${esc(b.label)}</button>`).join('')}</div>`;
  }

  function heroGradientStyle(s, song, seedText) {
    let c1 = '#3A2C33', c2 = '#191D26', accent = s.accent;
    if (s.platform === 'pc') {
      const cp = song && song.cover ? song.cover : D.coverPalette(seedText || 'Lilt');
      c1 = cp.base; c2 = cp.deep;
      accent = cp.tint;
    } else {
      const pair = U.androidArtColors(song ? (song.androidAlbumId || song.id) : (D.javaHash(seedText || 'Lilt')));
      c1 = D.mix(pair[0], '#000000', 0.25); c2 = D.mix(pair[1], '#000000', 0.55);
      accent = pair[1];
    }
    return `background: radial-gradient(ellipse at 20% 0%, ${D.rgba(accent, 0.34)}, transparent 65%), linear-gradient(135deg, ${D.mix(c1, '#101318', 0.25)}, ${c2} 95%);`;
  }

  // Shared R1 actions
  Store.registerActions({
    'r1-settings-cat': (el, ev, s) => {
      s.settingsCatR1 = el.dataset.val || 'appearance';
      if (s.route === 'about') s.route = 'settings';
      if (!(s.settingsSearch || '').trim()) {
        // Full render keeps category layout consistent
        Store.render({ full: true });
      } else {
        s.settingsSearch = ''; const inp = document.getElementById('r1-settings-search-input'); if (inp) inp.value = '';
        Store.render({ full: true });
      }
    },
    'r1-clear-settings-search': (el, ev, s) => {
      s.settingsSearch = '';
      const inp = document.getElementById('r1-settings-search-input');
      if (inp) { inp.value = ''; inp.focus(); }
      updateSettingsSearchDom(s, s.platform);
    },
    'r1-goto-eq': (el, ev, s) => { s.modal = null; s.sheet = null; Store.navigate('equalizer'); },
    'r1-prev-btn': (el, ev, s) => { s.previousAlways = el.dataset.val === '1'; Store.render({ full: true }); },
    'r1-folder-struct': (el, ev, s) => { s.folderHierarchical = el.dataset.val === 'hier'; Store.render({ full: true }); },
    'r1-fade-slider': (el, ev, s) => {
      const key = el.dataset.key, val = Number(el.value);
      s[key] = val;
      el.style.setProperty('--fill', `${(val / Number(el.max || 4000)) * 100}%`);
      document.querySelectorAll(`.js-setting-val-${key}`).forEach((n) => { n.textContent = val <= 0 ? (s.lang === 'zh' ? '关闭' : 'Off') : (s.platform === 'android' ? (val / 1000).toFixed(1) + ' s' : val + ' ms'); });
    },
    'r1-dl-color': (el, ev, s) => { const k = el.dataset.key; s[k] = el.value; if (k === 'desktopLyricPlayedColor') s.desktopLyricCustomPlayed = true; else s.desktopLyricCustomUnplayed = true; Store.render({ full: true }); },
    'r1-dl-color-reset': (el, ev, s) => { if (el.dataset.key === 'desktopLyricPlayedColor') { s.desktopLyricPlayedColor = '#7CFC00'; s.desktopLyricCustomPlayed = false; } else { s.desktopLyricUnplayedColor = '#87CEEB'; s.desktopLyricCustomUnplayed = false; } Store.render({ full: true }); },
    'r1-dl-size-step': (el, ev, s) => { s.desktopLyricSize = Math.max(18, Math.min(56, s.desktopLyricSize + Number(el.dataset.delta || 0))); Store.render({ full: true }); },
    'r1-dl-size-slider': (el, ev, s) => { s.desktopLyricSize = Number(el.value); el.style.setProperty('--fill', `${((s.desktopLyricSize - 18) / 38) * 100}%`); document.querySelectorAll('.js-setting-val-desktopLyricSize').forEach((n) => n.textContent = `${s.desktopLyricSize.toFixed(1)} px`); },
    'r1-preview-companion': (el, ev, s) => {
      const t = el.dataset.target || 'mini-player';
      if (t === 'desktop-lyrics') { s.desktopLyrics = true; s.route = 'desktop-lyrics'; Store.render({ full: true }); }
      else { s.miniPlayerSetting = true; Store.navigate('mini-player'); }
    },
    'r1-goto-tray-scene': (el, ev, s) => { Store.navigate('tray'); },
    'check-updates-inline': (el, ev, s) => {
      s.updateState = 'checking'; Store.render({ full: true });
      setTimeout(() => { if (!Store.S) return; Store.S.updateState = 'latest'; Store.render({ full: true }); }, 1000);
    },
    'rescan-r1': (el, ev, s) => {
      s.scanState = 'scanning'; Store.render({ full: true });
      setTimeout(() => { if (!Store.S) return; Store.S.scanState = 'done'; Store.render({ full: true }); Store.toast(s.lang === 'zh' ? '重新扫描完成（本地状态）' : 'Rescan complete'); }, 850);
    },
    'clear-wallpaper-r1': (el, ev, s) => { s.customWallpaper = ''; s.pack = 'classic'; Store.render({ full: true }); },
  }, 'core');

  window.LiltR1 = {
    CATS, catMeta, catLabel, renderSettingsBodyR1, updateSettingsSearchDom, activeStatusBadges, heroGradientStyle,
  };
})();
