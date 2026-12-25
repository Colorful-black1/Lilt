/* R1 PC "Lilt 声场" renderer — new IA (home, library, playlists, queues + context dock +
 * command bar + 82px unified bar + Listening Room) with iaMode='legacy' comparison. */
(function () {
  'use strict';
  const D = window.LiltData, U = window.LiltUI, I = window.LiltIcons, Store = window.LiltStore, R1 = window.LiltR1;
  const { esc, fmtDur, fmtTotal, rgba, mix, clamp } = D;
  const icon = (name, o) => I.icon(name, o);
  function L(s, en, zh) { return s.lang === 'zh' ? zh : en; }

  const LIB_FILTERS = [
    { id: 'songs', zh: '歌曲', en: 'Songs' },
    { id: 'albums', zh: '专辑', en: 'Albums' },
    { id: 'artists', zh: '艺术家', en: 'Artists' },
    { id: 'folders', zh: '文件夹', en: 'Folders' },
    { id: 'favorites', zh: '我喜欢', en: 'Favorites' },
    { id: 'recent', zh: '最近添加', en: 'Recent' },
    { id: 'leaderboard', zh: '排行榜', en: 'Top played' },
    { id: 'history', zh: '播放历史', en: 'History' },
    { id: 'bookmarks', zh: '书签', en: 'Bookmarks' },
  ];

  function iconBtn(o) { return U.iconBtn(o); }
  function btn(label, kind, act, opts = {}) { return U.btn(Object.assign({ label, kind, act }, opts)); }

  function titlebarR1(s) {
    return `<div class="pc-titlebar" style="background:var(--bg)">
      <span class="tb-logo">${icon('musicNote', { px: 12, filled: true })}</span>
      <span class="tb-name">Lilt</span><span class="tb-sub">${esc(L(s, 'SOUNDFIELD', '声场'))}</span>
      <div class="tb-winbtns"><span>—</span><span>□</span><button type="button" class="close" data-act="pc-close-main-to-tray" style="width:44px;background:transparent;border:none;color:inherit">✕</button></div>
    </div>`;
  }

  function sideNavR1(s) {
    const legacy = s.iaMode === 'legacy';
    if (legacy) {
      const items = [
        ['folders', 'folder', '文件夹', 'Folders'], ['playlists', 'list', '歌单', 'Playlists'], ['songs', 'music', '歌曲', 'Songs'],
        ['albums', 'disc', '专辑', 'Albums'], ['artists', 'sparkle', '艺术家', 'Artists'],
      ];
      const items2 = [
        ['favorites', 'heart', '我喜欢', 'Favorites'], ['leaderboard', 'leaderboard', '排行榜', 'Leaderboard'], ['recent', 'clock', '最近添加', 'Recent'],
        ['history', 'history', '播放历史', 'History'], ['bookmarks', 'bookmark', '书签', 'Bookmarks'], ['queues', 'queue', '队列', 'Queues'], ['equalizer', 'sliders', '均衡器', 'Equalizer'],
      ];
      const renderIt = ([id, ico, zh, en]) => `<button type="button" class="r1-nav-btn ${s.route === id ? 'selected' : ''}" data-act="navigate" data-route="${id}" style="height:32px;font-size:12px">${icon(ico, { px: 16 })}<span>${esc(L(s, en, zh))}</span></button>`;
      return `<aside class="r1-side-nav r1-legacy-side">
        <div class="r1-brand"><div class="r1-brand-mark">${icon('musicNote', { filled: true, px: 18 })}</div><div class="r1-brand-txt"><div class="r1-brand-name">Lilt 声场</div><div class="r1-brand-sub">LEGACY IA</div></div></div>
        <div style="flex:1;overflow-y:auto" class="no-scrollbar">
          <div class="r1-nav-sec">${esc(L(s, 'Library', '曲库'))}</div>${items.map(renderIt).join('')}
          <div class="r1-nav-sec" style="margin-top:6px">${esc(L(s, 'Collections', '收藏'))}</div>${items2.map(renderIt).join('')}
        </div>
        <div style="border-top:1px solid var(--border);padding-top:8px">
          ${iconBtn({ icon: 'settings', size: 34, act: 'navigate', data: { route: 'settings' }, title: L(s, 'Settings', '设置') })} <span class="b12 muted" style="margin-left:4px">${esc(L(s, 'Settings', '设置'))}</span>
        </div>
      </aside>`;
    }

    // New IA: 6-item quiet rail, zero duplication with library tabs
    const activeTop = s.route === 'library' || ['songs', 'albums', 'artists', 'folders', 'favorites', 'recent', 'leaderboard', 'history', 'bookmarks', 'album-detail', 'artist-detail'].includes(s.route) ? 'library'
      : s.route === 'playlist-detail' ? 'playlists'
        : s.route === 'queue-detail' ? 'queues' : s.route;

    const navBtn = (id, ico, label, badge, dataExtra) => `<button type="button" class="r1-nav-btn ${activeTop === id ? 'selected' : ''}" data-act="navigate" data-route="${id}" title="${esc(label)}"${U.dataAttrs(dataExtra || {})}>${icon(ico, { px: 18 })}<span>${esc(label)}</span>${badge != null ? `<span class="r1-nb-badge">${esc(badge)}</span>` : ''}</button>`;

    return `<aside class="r1-side-nav">
      <div class="r1-brand">
        <div class="r1-brand-mark">${icon('musicNote', { filled: true, px: 18 })}</div>
        <div class="r1-brand-txt"><div class="r1-brand-name">Lilt 声场</div><div class="r1-brand-sub">SOUNDFIELD</div></div>
      </div>
      <div class="r1-nav-sec">${esc(L(s, 'Music', '音乐'))}</div>
      ${navBtn('home', 'home', L(s, 'Home', '首页'))}
      ${navBtn('library', 'library', L(s, 'Library', '曲库'), null, { libtab: 'songs' })}
      ${navBtn('playlists', 'playlists', L(s, 'Playlists', '歌单'), s.playlists.length)}
      ${navBtn('queues', 'queue', L(s, 'Queues', '队列'), `${s.namedQueues.length}`)}
      <div class="r1-side-spacer"></div>
      <div class="r1-side-queue-card" data-act="open-player" role="button" title="${esc(L(s, 'Open Listening Room', '打开 Listening Room'))}">
        <div class="row-between"><span class="b11 muted">${esc(L(s, 'Now listening', '正在聆听'))}</span><span class="accent b11">↗</span></div>
        <div class="ellip b12" style="font-weight:600;margin-top:4px">${esc(Store.currentTrack() ? Store.currentTrack().title : '—')}</div>
        <div class="row-between" style="margin-top:6px;font-size:10.5px;color:var(--faint)"><span>${s.namedQueues.length}/20 ${esc(L(s, 'named queues', '命名队列'))}</span><span class="mono">FLAC</span></div>
      </div>
      ${navBtn('equalizer', 'equalizer', L(s, 'Equalizer', '均衡器'))}
      ${navBtn('settings', 'settings', L(s, 'Settings', '设置'))}
    </aside>`;
  }

  function topBarR1(s) {
    const activePage = s.route === 'home' ? L(s, 'Home', '首页') : s.route === 'settings' ? L(s, 'Settings', '设置') : L(s, 'Library', '曲库');
    return `<div class="r1-topbar">
      <button type="button" class="icon-btn" data-act="r1-toggle-rail" title="${esc(L(s, 'Toggle rail', '收起 / 展开侧栏'))}" style="width:32px;height:32px">${icon('menu', { px: 18 })}</button>
      <button type="button" class="icon-btn" data-act="back" title="${esc(L(s, 'Back', '返回'))}" style="width:30px;height:30px;opacity:${s.navStack.length ? 1 : .4}" ${s.navStack.length ? '' : 'disabled'}>${icon('chevronLeft', { px: 17 })}</button>
      <div class="r1-cmd-box" role="search">
        ${icon('search', { px: 16 })}
        <input type="text" value="${esc(s.searchQuery || '')}" placeholder="${esc(L(s, 'Search songs, artists, pinyin…', '搜索歌曲、艺术家、拼音…'))}" data-act="search-input" id="r1-pc-cmd-input" aria-label="${esc(L(s, 'Search library', '搜索曲库'))}" autocomplete="off">
        ${s.searchQuery ? `<button type="button" class="icon-btn" style="width:24px;height:24px" data-act="pc-clear-search">${icon('close', { px: 13 })}</button>` : `<span class="r1-cmd-kbd">Ctrl K</span>`}
      </div>
      <div class="r1-top-right">
        <span class="r1-local-pill"><i></i><span>${esc(L(s, 'LOCAL', '本地'))}</span></span>
        <button type="button" class="r1-skin-pill" data-act="open-theme-menu-r1" title="${esc(L(s, 'Theme & skin', '主题与皮肤'))}"><span class="dot"></span><span>${esc(D.packLabel(s.pack, s.lang))}</span>${icon('chevronDown', { px: 12 })}</button>
        <button type="button" class="icon-btn" style="width:32px;height:32px;font-size:11.5px" data-act="set-lang" data-val="${s.lang === 'zh' ? 'en' : 'zh'}" title="Language">${s.lang === 'zh' ? 'EN' : '中'}</button>
        ${iconBtn({ icon: 'desktopLyrics', size: 32, iconSize: 17, color: s.desktopLyrics ? 'var(--accent)' : 'var(--muted)', cls: s.desktopLyrics ? 'active' : '', title: L(s, 'Desktop lyrics (single switch)', '桌面歌词（统一开关）'), act: 'toggle-desktop-lyrics' })}
        ${iconBtn({ icon: 'miniPlayer', size: 32, iconSize: 17, title: L(s, 'Mini player', '迷你播放器'), act: 'open-companion-route', data: { val: 'mini-player' } })}
        ${s.iaMode !== 'legacy' ? iconBtn({ icon: 'rows', size: 32, iconSize: 17, color: s.contextDockOpen ? 'var(--accent)' : 'var(--muted)', cls: s.contextDockOpen ? 'active' : '', title: L(s, 'Context dock', '右侧上下文停靠栏'), act: 'r1-toggle-dock' }) : ''}
      </div>
    </div>`;
  }

  function playerBarR1(s) {
    const tr = Store.currentTrack();
    const dur = tr ? tr.duration : 252;
    const pct = (s.position / (dur || 1)) * 100;
    return `<div class="r1-bottom-bar">
      <div class="r1-pb-progress" data-act="pb-seek-strip" role="slider" aria-label="seek" aria-valuenow="${Math.round(s.position)}" aria-valuemax="${dur}" tabindex="0"><i class="js-progress-fill" style="width:${pct.toFixed(2)}%"></i></div>
      <div class="r1-pb-track" data-act="open-player" title="${esc(L(s, 'Open Listening Room', '打开 Listening Room'))}">
        ${tr ? U.coverHtml(tr, { size: 52, radius: 12, mode: 'pc' }) : `<div class="cover" style="width:52px;height:52px;border-radius:12px;display:flex;align-items:center;justify-content:center">${icon('music', { px: 22 })}</div>`}
        <div style="min-width:0">
          <div class="r1-pb-title">${esc(tr ? tr.title : L(s, 'Nothing playing', '暂无播放'))}</div>
          <div class="r1-pb-sub">${esc(tr ? `${tr.artist} · ${tr.format}` : '')}</div>
        </div>
      </div>
      <div class="r1-pb-center">
        ${R1.activeStatusBadges(s)}
        ${U.transportCentered({ mode: s.mode, lang: s.lang, playing: s.playing, favorite: tr ? tr.favorite : false, playSize: 46, sideSize: 38, iconSize: 23, modeLabel: false })}
      </div>
      <div class="r1-pb-right">
        <div class="row gap4" style="margin-right:4px">${iconBtn({ icon: s.muted ? 'volumeMute' : 'volume', size: 30, iconSize: 17, title: L(s, 'Mute', '静音'), act: 'toggle-mute' })}${window.innerWidth > 960 ? U.rangeHtml({ value: Math.round((s.muted ? 0 : s.volume) * 100), min: 0, max: 100, act: 'volume-change', cls: '', label: 'volume' }).replace('class="lilt-range "', 'style="width:68px" class="lilt-range ') : ''}</div>
        <button type="button" class="btn btn-ghost btn-sm ${s.r1ToolsPop ? 'btn-tonal' : ''}" data-act="toggle-r1-tools-pop" title="${esc(L(s, 'Sound & tools', '音效与工具'))}">${icon('sliders', { px: 15 })}<span>${esc(L(s, 'Sound & tools', '音效与工具'))}</span>${(s.speed !== 1 || s.abA != null || s.sleep.active || s.stopAfter || s.eq.enabled) ? '<span style="width:6px;height:6px;border-radius:50%;background:var(--accent);display:inline-block"></span>' : ''}</button>
        ${iconBtn({ icon: 'chevronUp', size: 34, iconSize: 20, title: L(s, 'Listening Room', '全窗聆听室'), act: 'open-player' })}
      </div>
    </div>`;
  }

  function toolsPopoverR1(s) {
    if (!s.r1ToolsPop) return '';
    const L2 = (en, zh) => L(s, en, zh);
    const abState = s.abA == null ? L2('Off', '关闭') : (s.abB != null ? `${fmtDur(s.abA)}–${fmtDur(s.abB)}` : `A ${fmtDur(s.abA)}`);
    return `<div class="r1-tools-pop" role="dialog" aria-label="${esc(L2('Sound & tools', '音效与工具'))}">
      <div class="row-between" style="padding:13px 16px 11px"><div class="row gap8"><b class="b13">${esc(L2('Sound & tools', '音效与工具'))}</b><span class="muted b11">${esc(L2('All playback tools in one place', '原分散工具集中管理'))}</span></div><button type="button" class="icon-btn" style="width:26px;height:26px" data-act="toggle-r1-tools-pop">${icon('close', { px: 15 })}</button></div>
      <div class="r1-tool-line" style="border-top:1px solid var(--border)">
        <div class="row gap8">${icon('equalizer', { px: 16, color: 'var(--accent)' })}<span>${esc(L2('Equalizer', '均衡器'))}</span></div>
        <div class="row gap8">${U.switchHtml(s.eq.enabled, 'eq-toggle')}<button type="button" class="btn btn-ghost btn-sm" data-act="r1-open-eq-from-pop">${esc(L2('Open', '打开'))}</button></div>
      </div>
      <div style="padding:10px 16px;border-top:1px solid var(--border)">
        <div class="row-between b12"><span>${esc(L2('Speed', '播放速度'))}</span><b class="mono accent js-speed-draft-val">${Number(s.speed).toFixed(2)}×</b></div>
        <div class="row gap6" style="margin-top:4px"><input type="range" class="lilt-range grow" min="0.5" max="3" step="0.01" value="${s.speed}" style="--fill:${((s.speed - 0.5) / 2.5) * 100}%" data-act="r1-tools-speed"><button type="button" class="btn btn-ghost btn-sm" data-act="open-speed-modal" style="height:24px;font-size:10.5px">${esc(L2('Fine', '精细'))}</button></div>
      </div>
      <div class="r1-tool-line">
        <div><div class="b12">${esc(L2('A-B loop', 'A-B 循环'))}</div><div class="muted b11 mono">${esc(abState)}</div></div>
        <div class="row gap6"><button type="button" class="btn btn-tonal btn-sm" data-act="ab-loop-toggle">${esc(s.abA == null ? L2('Set A', '设 A') : s.abB == null ? L2('Set B', '设 B') : L2('Clear', '清除'))}</button></div>
      </div>
      <div class="r1-tool-line">
        <span class="b12">${esc(L2('Stop after this song', '本曲结束后停止'))}</span>
        ${U.switchHtml(s.stopAfter, 'toggle-stop-after')}
      </div>
      <div style="padding:10px 16px;border-top:1px solid var(--border)">
        <div class="row-between b12" style="margin-bottom:8px"><span>${esc(L2('Sleep timer', '睡眠定时'))}</span>${s.sleep.active ? `<button type="button" class="btn btn-ghost btn-sm danger" data-act="sleep-stop-direct">${esc(L2('Stop', '停止'))}</button>` : ''}</div>
        <div class="row gap6 wrap">
          ${[15, 30, 45, 60].map((m) => `<button type="button" class="chip" style="height:26px;font-size:11px;padding:0 9px" data-act="sleep-quick-min" data-min="${m}">${m}m</button>`).join('')}
          <button type="button" class="chip" style="height:26px;font-size:11px;padding:0 9px" data-act="sleep-after-one">${esc(L2('This track', '本曲后'))}</button>
          <button type="button" class="chip" style="height:26px;font-size:11px;padding:0 9px" data-act="open-sleep-modal">${esc(L2('Custom…', '自定义…'))}</button>
        </div>
      </div>
    </div>`;
  }

  function contextDockHtml(s) {
    if (!s.contextDockOpen || s.iaMode === 'legacy') return '';
    const tr = Store.currentTrack();
    const tab = s.contextDockTab || 'now';
    const head = `<div class="r1-dock-head">
      ${U.seg([{ value: 'now', label: L(s, 'Playing', '正在播放') }, { value: 'queue', label: L(s, 'Queue', '队列') }, { value: 'detail', label: L(s, 'Details', '详情') }], tab, 'r1-dock-tab')}
      <button type="button" class="icon-btn" style="width:28px;height:28px" data-act="r1-toggle-dock" title="${esc(L(s, 'Close dock', '收起停靠栏'))}">${icon('close', { px: 15 })}</button>
    </div>`;
    let body = '';
    if (!tr) body = U.emptyState({ title: L(s, 'Nothing playing', '暂无播放') });
    else if (tab === 'now') {
      const doc = Store.currentLyricsDoc();
      const idx = Math.max(0, D.activeLyricIndex(doc, s.position, tr.lyricsOffsetMs || 0));
      const curL = doc.lines[idx] ? D.splitTranslation(doc.lines[idx]).main : '—';
      const nextL = doc.lines[idx + 1] ? D.splitTranslation(doc.lines[idx + 1]).main : '';
      body = `<div class="r1-dock-body" data-scroll-id="dock-now">
        <div class="r1-dock-cover">${U.coverHtml(tr, { size: 240, radius: 18, mode: 'pc', style: 'width:100%;height:100%' })}</div>
        <div class="row-between"><div style="min-width:0"><div class="b13 ellip" style="font-size:15px;font-weight:700">${esc(tr.title)}</div><div class="muted b12 ellip" style="margin-top:3px">${esc(tr.artist)} · ${esc(tr.album)}</div></div>
        <button type="button" class="r1-heart-btn ${tr.favorite ? 'is-fav' : ''}" data-act="toggle-favorite" data-key="${esc(tr.id)}">${U.heartSvg(tr.favorite, 20)}</button></div>
        <div class="row gap6 wrap" style="margin-top:10px"><span class="tag">${esc(tr.format)}</span><span class="tag neutral">${(tr.sampleRate / 1000).toFixed(0)} kHz</span><span class="tag neutral">${tr.bitrate} kb/s</span></div>
        <div class="r1-dock-lyric-prev" data-act="open-player" style="cursor:pointer">
          <div class="ellip" style="color:var(--text);font-weight:600">${esc(curL)}</div>
          <div class="ellip muted b11" style="margin-top:3px">${esc(nextL || L(s, 'Open Listening Room for full lyrics', '点击展开完整歌词'))}</div>
        </div>
        <div class="row gap6 wrap" style="margin-top:12px;justify-content:space-between">
          ${iconBtn({ icon: 'playlistAdd', size: 32, iconSize: 17, title: L(s, 'Add to playlist', '加入歌单'), act: 'open-add-to-playlist', data: { keys: tr.id } })}
          ${iconBtn({ icon: 'bookmark', size: 32, iconSize: 17, title: L(s, 'Add bookmark', '添加书签'), act: 'open-bookmark-modal' })}
          ${iconBtn({ icon: 'equalizer', size: 32, iconSize: 17, color: s.eq.enabled ? 'var(--accent)' : 'var(--muted)', title: L(s, 'Equalizer', '均衡器'), act: 'r1-goto-eq' })}
          ${btn(L(s, 'Listening Room', '全窗播放'), 'tonal', 'open-player', { sm: true })}
        </div>
      </div>`;
    } else if (tab === 'queue') {
      const q = Store.liveQueueIds();
      body = `<div class="r1-dock-body" data-scroll-id="dock-queue" style="padding:10px 10px 14px">
        <div class="row-between" style="padding:0 4px 8px"><span class="b12 muted">${esc(L(s, `${q.length} tracks in queue`, `队列中 ${q.length} 首`))}</span>${btn(L(s, 'Save', '存为队列'), 'text', 'open-save-queue-prompt', { sm: true })}</div>
        ${q.map((id, i) => {
          const t = Store.track(id); if (!t) return '';
          const cur = id === s.currentId;
          return `<div class="row gap8" style="padding:6px 8px;border-radius:10px;background:${cur ? 'var(--accent-soft)' : 'transparent'};cursor:pointer;margin-bottom:2px" data-act="r1-dock-play-idx" data-idx="${i}">
            ${U.coverHtml(t, { size: 36, radius: 8, mode: 'pc' })}
            <div class="grow" style="min-width:0"><div class="ellip b12" style="font-weight:${cur ? 700 : 500};color:${cur ? 'var(--accent)' : 'var(--text)'}">${esc(t.title)}</div><div class="muted ellip" style="font-size:10.5px">${esc(t.artist)}</div></div>
            ${iconBtn({ icon: 'close', size: 26, iconSize: 12, title: '移除', act: 'pc-qd-remove', data: { idx: i } })}
          </div>`;
        }).join('')}
        <div style="padding:8px 4px 0">${btn(L(s, 'All named queues (20 max)', '全部命名队列 (最多 20)'), 'ghost', 'navigate', { sm: true, data: { route: 'queues' } })}</div>
      </div>`;
    } else {
      body = `<div class="r1-dock-body" data-scroll-id="dock-detail">
        <div class="b12" style="font-weight:700;margin-bottom:6px">${esc(L(s, 'File & tags', '文件与标签'))}</div>
        ${tr ? [['Title', '标题', tr.title], ['Artist', '艺术家', tr.artist], ['Album', '专辑', tr.album], ['Format', '格式', `${tr.format} · ${(tr.sampleRate / 1000).toFixed(1)} kHz · ${tr.bitrate} kb/s`], ['Duration', '时长', fmtDur(tr.duration)], ['Lyrics', '歌词来源', tr.lyricsProvider || tr.lyricsSource || 'local']].map(([en, zh, v]) => `<div class="row-between b11" style="padding:7px 0;border-bottom:1px solid var(--border);gap:10px"><span class="muted" style="flex:none">${esc(L(s, en, zh))}</span><span class="ellip" style="text-align:right;max-width:210px">${esc(String(v))}</span></div>`).join('') : ''}
        <div class="mono faint" style="font-size:10px;word-break:break-all;margin-top:10px">${esc(tr ? tr.pcPath : '')}</div>
        <div class="row gap6 wrap" style="margin-top:12px">
          ${btn(L(s, 'Edit tags', '编辑标签'), 'ghost', 'r1-open-tags-current', { sm: true })}
          ${btn(L(s, 'Lyrics search', '歌词搜索'), 'ghost', 'open-lyrics-search', { sm: true, data: { key: tr ? tr.id : '' } })}
        </div>
        <div class="b12" style="font-weight:700;margin:16px 0 6px">${esc(L(s, 'Lyrics offset', '歌词偏移'))}</div>
        <div class="row gap6 wrap">${[-100, -10, 10, 100].map((v) => `<button type="button" class="chip" style="height:25px;font-size:11px;padding:0 8px" data-act="lyrics-offset-step" data-val="${v}" data-key="${esc(tr ? tr.id : '')}">${v > 0 ? '+' : ''}${v}</button>`).join('')}</div>
      </div>`;
    }
    return `<aside class="r1-context-dock">${head}${body}</aside>`;
  }

  // ---- Pages ----
  function pageHeadR1(s, eyebrow, title, sub, actionsHtml) {
    return `<div class="r1-page-head"><div><div class="r1-page-eyebrow">${esc(eyebrow)}</div><div class="r1-page-title">${esc(title)}</div>${sub ? `<div class="r1-page-sub">${esc(sub)}</div>` : ''}</div>${actionsHtml ? `<div class="r1-page-actions">${actionsHtml}</div>` : ''}</div>`;
  }

  function r1PcRows(s, list, opts = {}) {
    const ids = list.map((t) => t.id).join(',');
    const rows = list.map((t, i) => U.r1Row({
      song: t, platform: 'pc', current: t.id === s.currentId, selected: s.selected.includes(t.id),
      selectionMode: s.selectionMode, playing: s.playing, showAlbum: opts.showAlbum !== false,
      index: i, listIds: ids, ctx: opts.ctx || 'library', ctxId: opts.ctxId || '',
      coverSize: 42, subtitle: opts.subtitleFn ? opts.subtitleFn(t) : null,
    })).join('');
    return `<div style="border-radius:14px">${opts.noHeader ? '' : `<div class="r1-list-head"><span class="grow">${esc(L(s, 'Title / Artist', '标题 / 艺术家'))}</span>${opts.showAlbum !== false ? `<span style="width:190px">${esc(L(s, 'Album', '专辑'))}</span>` : ''}<span style="width:118px;text-align:right">${esc(L(s, 'Duration & actions', '时长与操作'))}</span></div>`}${rows}</div>`;
  }

  function r1SelectionFloatingBar(s, containerPid) {
    if (!s.selectionMode && !s.selected.length) return '';
    const n = s.selected.length;
    return `<div class="r1-sel-floating">
      <span class="b12" style="font-weight:700;margin-right:6px">${esc(s.lang === 'zh' ? `已选择 ${n} 首` : `${n} selected`)}</span>
      ${btn(L(s, 'Play', '播放'), 'primary', 'sel-play', { sm: true, icon: 'play', disabled: !n })}
      ${btn(L(s, 'Next up', '下一首播放'), 'ghost', 'sel-play-next', { sm: true, disabled: !n })}
      ${btn(L(s, 'Queue', '入队'), 'ghost', 'sel-add-queue', { sm: true, icon: 'queue', disabled: !n })}
      ${btn(L(s, 'Playlist', '加入歌单'), 'ghost', 'open-add-to-playlist-sel', { sm: true, icon: 'listMusic', disabled: !n })}
      ${btn(L(s, 'Favorite', '收藏'), 'ghost', 'sel-favorite', { sm: true, icon: 'heart', disabled: !n })}
      ${containerPid ? btn(L(s, 'Remove', '移除'), 'danger', 'sel-remove-from-container', { sm: true, data: { pid: containerPid }, disabled: !n }) : ''}
      <span class="spacer"></span>
      ${btn(L(s, 'Select all', '全选'), 'text', 'select-all', { sm: true })}
      ${btn(L(s, 'Cancel', '取消'), 'text', 'cancel-selection', { sm: true })}
    </div>`;
  }

  function sortChipsOrMenuR1(s, favorites = false) {
    const cur = Store.activeSort(favorites);
    return `<button type="button" class="chip" style="background:var(--surface);border:1px solid var(--border)" data-act="pc-open-sort-menu">${icon('sort', { px: 14 })}<span>${esc(D.sortLabel(cur.sort, s.lang, favorites))} ${cur.desc ? '↓' : '↑'}</span></button>`;
  }

  function homePageR1(s) {
    const vis = Store.visibleTracks();
    const st = D.listenStatsForDays(s.listenDays || {});
    const weekSec = st.week, allSec = st.total, todaySec = st.today;
    const hour = 20; // evening greeting deterministic
    const greet = L(s, 'Good evening', '晚上好');

    const recentList = s.historyKeys.map((id) => Store.track(id)).filter(Boolean).slice(0, 8);
    const mostPlayed = vis.slice().sort((a, b) => b.playCount - a.playCount).slice(0, 4);
    const recentAdded = vis.slice().sort((a, b) => b.dateAdded - a.dateAdded).slice(0, 4);

    const musicCard = (t, listIds) => `<div class="r1-music-card" data-act="r1-play-from-card" data-key="${esc(t.id)}" data-list="${listIds}" role="button" tabindex="0">
      ${U.coverHtml(t, { size: 160, radius: 12, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}
      <div class="r1-mc-title">${esc(t.title)}</div><div class="r1-mc-sub">${esc(t.artist)} · ${esc(t.album)}</div>
    </div>`;

    const albumCard = (a) => `<div class="r1-music-card" data-act="r1-open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}" role="button" tabindex="0">
      ${U.coverHtml(a.name, { size: 160, radius: 12, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}
      <div class="r1-mc-title">${esc(a.name)}</div><div class="r1-mc-sub">${esc(a.artist)} · ${esc(D.tracksLabel(a.songs.length, s.lang))}</div>
    </div>`;

    const quicks = [
      ['heart', L(s, 'Favorites', '我喜欢'), L(s, `${s.tracks.filter((t) => t.favorite).length} songs`, `${s.tracks.filter((t) => t.favorite).length} 首收藏`), 'favorites', { libtab: 'favorites' }],
      ['clock', L(s, 'Recently added', '最近添加'), L(s, 'Newest local files', '最新入库文件'), 'library', { libtab: 'recent' }],
      ['leaderboard', L(s, 'Top played', '排行榜'), L(s, 'By play count', '按播放次数'), 'library', { libtab: 'leaderboard' }],
      ['history', L(s, 'History', '播放历史'), L(s, 'Recent sessions', '收听轨迹'), 'library', { libtab: 'history' }],
      ['bookmark', L(s, 'Bookmarks', '书签笔记'), L(s, 'Saved moments', '收藏的时间点'), 'library', { libtab: 'bookmarks' }],
      ['link', L(s, 'Quark links', '夸克链接'), L(s, 'Local decoder', '本地解析链接'), 'quark-modal', {}],
    ];

    const albums = Store.getAlbums().slice(0, 8);
    const pls = s.playlists.slice(0, 4);

    return `<div data-page="r1-home">
      <div class="r1-home-hero">
        <div class="row-between wrap gap16">
          <div>
            <div class="r1-page-eyebrow">LILT SOUNDFIELD · ${esc(L(s, 'Local listening data only', '仅使用本机听歌数据'))}</div>
            <h1>${esc(greet)}，${esc(L(s, 'ready to listen', '继续你的音乐'))}</h1>
            <div class="muted b13" style="margin-top:8px">${esc(L(s, 'No accounts, no cloud recommendations — just your local library and listening history.', '没有账号与云端推荐，只有你的本地曲库与收听记录。'))}</div>
          </div>
          ${btn(L(s, 'Resume listening', '继续聆听'), 'primary', 'r1-resume-current', { icon: 'play', sm: false })}
        </div>
        <div class="r1-stats-grid">
          <div class="r1-stat-box"><div class="k">${esc(L(s, 'Today', '今日听歌'))}</div><div class="v">${esc(fmtTotal(todaySec, s.lang))}</div></div>
          <div class="r1-stat-box"><div class="k">${esc(L(s, 'Last 7 days', '近 7 天'))}</div><div class="v">${esc(fmtTotal(weekSec, s.lang))}</div></div>
          <div class="r1-stat-box"><div class="k">${esc(L(s, 'Total local record', '累计记录'))}</div><div class="v">${esc(fmtTotal(allSec, s.lang))}</div></div>
        </div>
      </div>

      <div class="r1-quick-tiles">
        ${quicks.map(([ico, t1, t2, r, d]) => {
          const act = r === 'quark-modal' ? 'open-quark-modal' : 'r1-quick-nav';
          const attrs = r === 'quark-modal' ? '' : U.dataAttrs({ route: r, ...d });
          return `<div class="r1-quick-tile" data-act="${act}" ${attrs} role="button" tabindex="0">
            <span class="r1-q-ico">${icon(ico, { px: 18 })}</span><div style="min-width:0"><div class="b12" style="font-weight:600">${esc(t1)}</div><div class="muted" style="font-size:10.5px;margin-top:2px">${esc(t2)}</div></div>
          </div>`;
        }).join('')}
      </div>

      ${recentList.length ? `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Recently played', '最近播放'))}</span><button type="button" class="btn btn-text btn-sm" data-act="r1-quick-nav" data-route="library" data-libtab="history">${esc(L(s, 'History', '全部记录'))} →</button></div>
        <div class="r1-card-row">${recentList.map((t) => musicCard(t, recentList.map((x) => x.id).join(','))).join('')}</div>` : ''}

      <div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Your playlists', '你的歌单'))}</span><button type="button" class="btn btn-text btn-sm" data-act="navigate" data-route="playlists">${esc(L(s, 'All playlists', '全部歌单'))} →</button></div>
      <div class="r1-card-row">
        ${pls.map((p) => `<div class="r1-music-card" data-act="open-playlist-detail-pc" data-id="${p.id}" role="button" tabindex="0">
          ${U.coverHtml(p.songs[0] ? Store.track(p.songs[0]) : p.name, { size: 160, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}
          <div class="r1-mc-title ellip">${esc(p.name)}</div><div class="r1-mc-sub">${esc(D.tracksLabel(p.songs.length, s.lang))} · ${esc(L(s, 'Local playlist', '本机歌单'))}</div>
        </div>`).join('')}
      </div>

      <div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Albums to revisit', '专辑回顾'))}</span><button type="button" class="btn btn-text btn-sm" data-act="r1-quick-nav" data-route="library" data-libtab="albums">${esc(L(s, 'All albums', '全部专辑'))} →</button></div>
      <div class="r1-card-row">${albums.slice(0, 6).map(albumCard).join('')}</div>

      ${mostPlayed.length ? `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Most played', '常听歌曲'))}</span></div>` + r1PcRows(s, mostPlayed, { ctx: 'home', showAlbum: false, subtitleFn: (t) => `${t.artist} · ${L(s, `played ${t.playCount} times`, `播放 ${t.playCount} 次`)}` }) : ''}
    </div>`;
  }

  function libraryR1Pc(s, tabId) {
    const vis = Store.visibleTracks();
    const tab = tabId || s.libraryTabR1PC || 'songs';
    const actions = `${btn(L(s, 'Shuffle', '随机'), 'ghost', 'shuffle-context', { icon: 'shuffle', data: { list: vis.map((t) => t.id).join(',') } })}${btn(L(s, 'Play all', '全部播放'), 'primary', 'play-context-all', { icon: 'play', data: { list: vis.map((t) => t.id).join(',') } })}`;

    const caps = `<div class="r1-filter-bar no-scrollbar">${LIB_FILTERS.map((f) => `<button type="button" class="chip ${tab === f.id ? 'selected' : ''}" data-act="r1-lib-filter" data-val="${f.id}">${esc(L(s, f.en, f.zh))}</button>`).join('')}</div>`;

    const subMap = { songs: [L(s, 'All local tracks', '全部本地歌曲'), L(s, `${vis.length} tracks in your library`, `曲库共 ${vis.length} 首歌曲`)], albums: ['Albums', 'Covers generated locally'], artists: ['Artists', 'Grouped by performer'], folders: ['Folders', 'Browse music where it lives'], favorites: ['Favorites', 'Loved tracks'] };

    let content = '';
    if (tab === 'songs') {
      const sorted = Store.sortedTracks(vis, false);
      content = `${r1ListToolbar(s, `${L(s, 'All songs', '所有歌曲')} · ${sorted.length}`, sortChipsOrMenuR1(s))}${r1PcRows(s, sorted, { ctx: 'library' })}`;
    } else if (tab === 'favorites') {
      const favs = Store.sortedTracks(vis.filter((t) => t.favorite), true);
      content = favs.length ? `${r1ListToolbar(s, `${L(s, 'Favorites', '我喜欢')} · ${favs.length}`, sortChipsOrMenuR1(s, true))}${r1PcRows(s, favs, { ctx: 'favorites' })}` : U.emptyState({ icon: 'heart', title: L(s, 'No favorites yet', '还没有喜欢的歌曲'), body: L(s, 'Tap the heart beside a song to save it here.', '点击歌曲旁的心形即可收藏到这里。') });
    } else if (tab === 'recent') {
      const rec = vis.slice().sort((a, b) => b.dateAdded - a.dateAdded);
      content = `${r1ListToolbar(s, `${L(s, 'Recently added', '最近添加')} · ${rec.length}`, '')}${r1PcRows(s, rec, { ctx: 'recent' })}`;
    } else if (tab === 'leaderboard') {
      const most = vis.filter((t) => t.playCount > 0).sort((a, b) => b.playCount - a.playCount);
      content = `${r1ListToolbar(s, `${L(s, 'Top played', '排行榜')} · ${most.length}`, btn(L(s, 'Export CSV', '导出 CSV'), 'ghost', 'export-csv-toast', { sm: true }))}${r1PcRows(s, most, { ctx: 'leaderboard', subtitleFn: (t) => `${t.artist} · ${L(s, `${t.playCount} plays`, `播放 ${t.playCount} 次`)}` })}`;
    } else if (tab === 'history') {
      const hList = s.historyKeys.map((id) => Store.track(id)).filter(Boolean);
      content = `${r1ListToolbar(s, `${L(s, 'History', '播放历史')} · ${hList.length}`, btn(L(s, 'Clear history', '清除历史'), 'ghost', 'clear-history-prompt', { sm: true }))}${hList.length ? r1PcRows(s, hList, { ctx: 'history' }) : U.emptyState({ icon: 'history', title: L(s, 'No playback history', '还没有播放历史') })}`;
    } else if (tab === 'bookmarks') {
      content = renderBookmarksR1Pc(s);
    } else if (tab === 'albums') {
      const albums = Store.getAlbums();
      content = `${r1ListToolbar(s, `${L(s, 'Albums', '专辑')} · ${albums.length}`, '')}<div class="r1-card-row" style="margin-top:6px">${albums.map((a) => `<div class="r1-music-card" data-act="r1-open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}" role="button" tabindex="0">${U.coverHtml(a.name, { size: 170, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}<div class="r1-mc-title">${esc(a.name)}</div><div class="r1-mc-sub">${esc(a.artist)} · ${esc(D.tracksLabel(a.songs.length, s.lang))}</div></div>`).join('')}</div>`;
    } else if (tab === 'artists') {
      const artists = Store.getArtists();
      content = `${r1ListToolbar(s, `${L(s, 'Artists', '艺术家')} · ${artists.length}`, '')}<div class="r1-card-row" style="grid-template-columns:repeat(auto-fill,minmax(210px,1fr));margin-top:6px">${artists.map((a) => `<div class="r1-card r1-music-card" style="display:flex;align-items:center;gap:12px;aspect-ratio:auto;padding:12px" data-act="r1-open-artist" data-name="${esc(a.name)}" role="button" tabindex="0"><div style="width:48px;height:48px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;font-size:18px;font-weight:700;flex:none">${esc(Array.from(a.name)[0])}</div><div style="min-width:0"><div class="ellip b13" style="font-weight:600">${esc(a.name)}</div><div class="muted b11" style="margin-top:2px">${esc(L(s, `${a.albumCount} albums · ${a.songs.length} songs`, `${a.albumCount} 张专辑 · ${a.songs.length} 首`))}</div></div></div>`).join('')}</div>`;
    } else if (tab === 'folders') {
      content = foldersContentR1Pc(s);
    }

    const head = pageHeadR1(s, 'LILT LIBRARY', L(s, 'Library', '曲库'), L(s, `${vis.length} tracks · ${Store.getAlbums().length} albums · all data stays local`, `${vis.length} 首歌曲 · ${Store.getAlbums().length} 张专辑 · 全部数据本地`), actions);

    if (s.iaMode === 'legacy') {
      // Legacy IA dedicated page without library filter chips
      return head + content + r1SelectionFloatingBar(s);
    }
    return `${head}${caps}${content}${r1SelectionFloatingBar(s)}`;
  }

  function r1ListToolbar(s, leftText, rightHtml) {
    return `<div class="r1-lib-toolbar">
      <div class="row gap10"><span class="b12 muted">${esc(leftText)}</span></div>
      <div class="row gap6 wrap">${rightHtml}${iconBtn({ icon: 'checklist', size: 32, iconSize: 17, color: s.selectionMode ? 'var(--accent)' : 'var(--muted)', cls: s.selectionMode ? 'active' : '', title: L(s, 'Multi-select', '多选'), act: 'toggle-selection-mode' })}</div>
    </div>`;
  }

  function foldersContentR1Pc(s) {
    const tree = Store.getFolderTree();
    const fp = s.folderPath || '';
    const node = tree.nodes.get(fp) || tree.root;
    const children = node.children || [];
    const direct = fp ? Store.sortedTracks((node.direct || []).map((id) => Store.track(id)).filter(Boolean)) : [];
    const crumb = `<div class="row gap6 wrap b12" style="margin:4px 0 12px">
      <button type="button" class="chip ${!fp ? 'selected' : ''}" style="height:26px;font-size:11px" data-act="pc-open-folder" data-path="">${esc(L(s, 'All folders', '全部目录'))}</button>
      ${fp ? fp.split('/').map((segName, i) => {
        const path = fp.split('/').slice(0, i + 1).join('/');
        return `<span class="muted">/</span><button type="button" class="chip" style="height:26px;font-size:11px" data-act="pc-open-folder" data-path="${esc(path)}">${esc(segName)}</button>`;
      }).join('') : ''}
    </div>`;
    const cards = children.map((cp) => {
      const n = tree.nodes.get(cp);
      return `<div class="r1-card r1-music-card" style="aspect-ratio:auto;display:flex;align-items:center;gap:12px;padding:14px" data-act="pc-open-folder" data-path="${esc(cp)}" role="button" tabindex="0">
        <div class="r1-q-ico" style="width:42px;height:42px;border-radius:12px">${icon('folder', { px: 21 })}</div>
        <div class="grow" style="min-width:0"><div class="ellip b13" style="font-weight:600">${esc(n.name)}</div><div class="muted b11" style="margin-top:3px">${esc(D.tracksLabel(n.totalCount, s.lang))} · ${esc(fmtDur(n.totalDur))}</div></div>
        ${icon('chevronRight', { px: 15, color: 'var(--faint)' })}
      </div>`;
    }).join('');
    return `${crumb}${children.length ? `<div class="r1-card-row" style="grid-template-columns:repeat(auto-fill,minmax(240px,1fr))">${cards}</div>` : ''}${fp && direct.length ? `<div style="margin-top:16px">${r1ListToolbar(s, `${L(s, 'Files in folder', '目录内文件')} · ${direct.length}`, sortChipsOrMenuR1(s))}${r1PcRows(s, direct, { ctx: 'folder' })}</div>` : ''}${!fp && !children.length ? U.emptyState({ icon: 'folder', title: L(s, 'No folders', '没有文件夹') }) : ''}`;
  }

  function renderBookmarksR1Pc(s) {
    const entries = [];
    s.tracks.forEach((t) => (t.bookmarks || []).forEach((b, bi) => entries.push({ t, b, bi })));
    entries.sort((a, b) => b.b.created - a.b.created);
    if (!entries.length) return U.emptyState({ icon: 'bookmark', title: L(s, 'No bookmarks yet', '还没有书签'), body: L(s, 'Use the ··· menu on a song to leave a note at a moment.', '在歌曲菜单里记录一段笔记。') });
    return `${r1ListToolbar(s, `${L(s, 'Bookmarks & notes', '书签与笔记')} · ${entries.length}`, '')}${entries.map(({ t, b }) => `<div class="r1-row-face" style="min-height:54px" data-act="jump-bookmark" data-pos="${b.position}">
      <span class="r1-q-ico" style="width:38px;height:38px">${icon('bookmark', { px: 18 })}</span>
      <div class="r1-row-text"><div class="r1-row-title">${esc(b.note || L(s, `Bookmark at ${fmtDur(b.position)}`, `书签 ${fmtDur(b.position)}`))}</div><div class="r1-row-sub">${esc(t.title)} · ${esc(t.artist)}</div></div>
      <span class="mono accent b12">${fmtDur(b.position)}</span>
    </div>`).join('')}`;
  }

  function playlistsR1Pc(s) {
    const actions = `${btn(L(s, 'Import M3U', '导入 M3U'), 'ghost', 'import-m3u-demo', { icon: 'upload' })}${btn(L(s, 'New playlist', '新建歌单'), 'primary', 'open-new-playlist', { icon: 'add' })}`;
    return pageHeadR1(s, 'PLAYLISTS', L(s, 'Playlists', '歌单'), L(s, 'Hand-built sets that stay on this device.', '保存在本机的自定义歌单。'), actions) +
      `<div class="r1-card-row" style="grid-template-columns:repeat(auto-fill,minmax(200px,1fr))">${s.playlists.map((p) => {
        const trs = p.songs.slice(0, 4).map((id) => Store.track(id)).filter(Boolean);
        const cov = p.songs[0] ? Store.track(p.songs[0]) : null;
        return `<div class="r1-music-card" data-act="open-playlist-detail-pc" data-id="${p.id}" role="button" tabindex="0">
          ${cov ? U.coverHtml(cov, { size: 180, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' }) : `<div class="cover" style="width:100%;aspect-ratio:1/1;display:flex;align-items:center;justify-content:center;background:var(--accent-soft);color:var(--accent)">${icon('playlists', { px: 44 })}</div>`}
          <div class="r1-mc-title ellip" style="font-size:13.5px">${esc(p.name)}</div>
          <div class="r1-mc-sub row-between"><span>${esc(D.tracksLabel(p.songs.length, s.lang))}</span>${iconBtn({ icon: 'more', size: 22, iconSize: 13, title: L(s, 'More', '更多'), act: 'pc-pl-more-r1', data: { id: p.id } })}</div>
        </div>`;
      }).join('')}</div>`;
  }

  function queuesR1Pc(s) {
    const tr = Store.currentTrack();
    const activeQ = Store.findQueue(s.activeQueueId) || s.namedQueues[0];
    const liveBanner = `<div class="r1-card r1-card-skin" style="padding:16px 18px;margin-bottom:20px;display:flex;align-items:center;gap:16px;flex-wrap:wrap">
      <div class="r1-q-ico" style="width:46px;height:46px">${icon('queue', { px: 22 })}</div>
      <div class="grow" style="min-width:200px">
        <div class="row gap8"><b class="b13">${esc(L(s, 'Current playback queue', '当前播放队列'))}</b><span class="tag">${s.queueIds.length} ${esc(L(s, 'tracks', '首'))}</span></div>
        <div class="muted b12" style="margin-top:3px">${esc(tr ? `${L(s, 'Playing', '正在播放')} · ${tr.title}` : L(s, 'Idle', '空闲'))}</div>
      </div>
      <div class="row gap6 wrap">
        ${btn(L(s, 'Open queue tab', '在播放页查看'), 'ghost', 'r1-open-player-queue-tab', { sm: true })}
        ${btn(L(s, 'Save as named queue', '存为命名队列'), 'tonal', 'open-save-queue-prompt', { sm: true })}
      </div>
    </div>`;

    const namedCards = s.namedQueues.map((q) => {
      const isActive = String(q.id) === String(s.activeQueueId);
      const first = q.songs[0] ? Store.track(q.songs[0]) : null;
      return `<div class="r1-card r1-card-skin" style="padding:16px;cursor:pointer;${isActive ? 'border-color:var(--accent)' : ''}" data-act="open-queue-detail-pc" data-id="${q.id}" role="button" tabindex="0">
        <div class="row-between"><span class="tag ${isActive ? '' : 'neutral'}">${isActive ? L(s, 'Active', '当前使用') : L(s, 'Saved', '已保存')}</span>${iconBtn({ icon: 'more', size: 28, title: L(s, 'More', '更多'), act: 'pc-queue-more', data: { id: q.id } })}</div>
        <div class="b13 ellip" style="font-weight:700;margin-top:10px">${esc(q.name)}</div>
        <div class="muted b11" style="margin-top:5px">${esc(D.tracksLabel(q.songs.length, s.lang))} · ${s.rememberQueuePositions ? `${L(s, 'resume', '续播')} ${fmtDur(q.positionSec || 0)}` : ''}</div>
        <div class="row gap6" style="margin-top:12px">
          <button type="button" class="btn btn-primary btn-sm" data-act="play-named-queue" data-qid="${q.id}">${icon('play', { px: 12, filled: true })}<span>${esc(L(s, 'Play / Resume', '播放 / 续播'))}</span></button>
          <button type="button" class="btn btn-ghost btn-sm" data-act="load-playlist-into-queue-prompt" data-qid="${q.id}">${esc(L(s, 'Load M3U/list', '装载歌单'))}</button>
        </div>
      </div>`;
    }).join('');

    return pageHeadR1(s, 'NAMED QUEUES', L(s, 'Queues', '队列'), L(s, `Up to 20 named queues side by side. Current rule on name conflict: ${s.queueConflict === 'merge' ? 'merge' : 'replace'}.`, `最多同时保存 20 个命名队列；同名策略：${s.queueConflict === 'merge' ? '合并' : '替换'}。`), btn(L(s, 'New queue', '新建队列'), 'primary', 'open-new-queue', { icon: 'add' })) +
      liveBanner + `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, `Named queues (${s.namedQueues.length}/20)`, `命名队列 (${s.namedQueues.length}/20)`))}</span></div>` +
      `<div class="r1-card-row" style="grid-template-columns:repeat(auto-fill,minmax(250px,1fr))">${namedCards}</div>`;
  }

  function detailR1Pc(s) {
    const route = s.route;
    let title = '', sub = '', kindLabel = '', heroCover = '', songs = [], extraActions = '', bodyHtml = '', pid = '';

    if (route === 'album-detail') {
      const name = s.navParams.albumName || s.navParams.detailId || '夜航西飞';
      songs = s.tracks.filter((t) => t.album === name);
      title = name; kindLabel = L(s, 'ALBUM', '专辑');
      const first = songs[0];
      sub = `${first ? first.artist : ''} · ${D.tracksLabel(songs.length, s.lang)} · ${fmtDur(songs.reduce((a, t) => a + t.duration, 0))}`;
      heroCover = first ? U.coverHtml(first, { size: 136, radius: 16, mode: 'pc' }) : '';
    } else if (route === 'artist-detail') {
      const name = s.navParams.artistName || s.navParams.detailId || '林岚';
      songs = s.tracks.filter((t) => t.artist === name);
      const albs = Store.getAlbums(songs);
      title = name; kindLabel = L(s, 'ARTIST', '艺术家');
      sub = `${L(s, `${albs.length} albums`, `${albs.length} 张专辑`)} · ${D.tracksLabel(songs.length, s.lang)}`;
      heroCover = `<div style="width:124px;height:124px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;font-size:44px;font-weight:700;flex:none">${esc(Array.from(name)[0] || '♪')}</div>`;
      bodyHtml = albs.length ? `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Albums', '专辑'))}</span></div><div class="r1-card-row" style="margin-bottom:20px">${albs.map((a) => `<div class="r1-music-card" data-act="r1-open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">${U.coverHtml(a.name, { size: 150, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}<div class="r1-mc-title">${esc(a.name)}</div><div class="r1-mc-sub">${esc(D.tracksLabel(a.songs.length, s.lang))}</div></div>`).join('')}</div>` : '';
    } else if (route === 'playlist-detail') {
      const p = Store.findPlaylist(s.navParams.detailId || 101) || s.playlists[0];
      songs = p ? p.songs.map((id) => Store.track(id)).filter(Boolean) : [];
      title = p ? p.name : ''; kindLabel = L(s, 'PLAYLIST', '歌单');
      pid = p ? p.id : '';
      sub = `${D.tracksLabel(songs.length, s.lang)} · ${fmtDur(songs.reduce((a, t) => a + t.duration, 0))}${p && p.missing.length ? ` · ${p.missing.length} ${L(s, 'missing', '首失效')}` : ''}`;
      heroCover = songs[0] ? U.coverHtml(songs[0], { size: 136, radius: 16, mode: 'pc' }) : '';
      extraActions = `${btn(L(s, 'Add songs', '添加歌曲'), 'tonal', 'open-add-songs', { icon: 'add', data: { pid } })}${btn(L(s, 'Export M3U', '导出 M3U'), 'ghost', 'export-m3u-toast')}${p && p.missing.length ? btn(L(s, 'Relink missing', '定位失效'), 'ghost', 'open-missing') : ''}${iconBtn({ icon: 'edit', size: 34, title: L(s, 'Rename', '重命名'), act: 'open-rename-playlist', data: { id: pid } })}${iconBtn({ icon: 'trash', size: 34, color: 'var(--danger)', title: L(s, 'Delete', '删除'), act: 'delete-playlist-confirm', data: { id: pid } })}`;
    } else {
      const q = Store.findQueue(s.navParams.detailId || s.activeQueueId) || s.namedQueues[0];
      songs = q ? q.songs.map((id) => Store.track(id)).filter(Boolean) : [];
      title = q ? q.name : ''; kindLabel = L(s, 'QUEUE', '队列');
      pid = q ? q.id : '';
      sub = `${D.tracksLabel(songs.length, s.lang)} · ${String(q && q.id) === String(s.activeQueueId) ? L(s, 'Active queue', '当前队列') : L(s, 'Saved queue', '已保存队列')}`;
      heroCover = songs[0] ? U.coverHtml(songs[0], { size: 136, radius: 16, mode: 'pc' }) : '';
      extraActions = `${btn(L(s, 'Rename', '重命名'), 'ghost', 'open-rename-queue', { data: { id: pid, qid: pid } })}${btn(L(s, 'Load playlist', '装载歌单'), 'ghost', 'load-playlist-into-queue-prompt', { data: { qid: pid } })}${btn(L(s, 'Export M3U', '导出 M3U'), 'ghost', 'export-m3u-toast')}`;
    }

    const ids = songs.map((t) => t.id).join(',');
    const sorted = (route === 'queue-detail' || (route === 'playlist-detail' && s.reorderMode)) ? songs : Store.sortedTracks(songs);
    const heroStyle = R1.heroGradientStyle(s, songs[0], title);
    const hero = `<div class="r1-hero" style="${heroStyle}">
      <div class="r1-hero-inner">
        <div style="position:relative;flex:none">${heroCover}</div>
        <div class="grow" style="min-width:240px;color:#F8F3EE;--text:#F8F3EE;--muted:rgba(248,243,238,.76)">
          <div class="row gap8" style="margin-bottom:8px">
            <button type="button" class="btn btn-sm" data-act="back" style="background:rgba(0,0,0,.25);color:#F8F3EE;border-radius:999px;height:28px">${icon('back', { px: 14 })}<span>${esc(L(s, 'Back', '返回'))}</span></button>
            <span style="font-size:11px;font-weight:700;letter-spacing:.1em;color:#F7C9A1">${esc(kindLabel)}</span>
          </div>
          <div class="r1-hero-title" style="color:#F8F3EE">${esc(title)}</div>
          <div class="r1-hero-meta">${esc(sub)}</div>
          <div class="r1-page-actions" style="margin-top:16px">
            <button type="button" class="btn btn-primary" data-act="play-context-all" data-list="${ids}" ${songs.length ? '' : 'disabled'}>${icon('play', { px: 15, filled: true })}<span>${esc(L(s, 'Play', '播放'))}</span></button>
            <button type="button" class="btn btn-tonal" data-act="shuffle-context" data-list="${ids}" ${songs.length ? '' : 'disabled'}>${icon('shuffle', { px: 15 })}<span>${esc(L(s, 'Shuffle', '随机'))}</span></button>
            ${extraActions}
          </div>
        </div>
      </div>
    </div>`;

    const toolbar = r1ListToolbar(s, `${songs.length} ${L(s, 'tracks', '首歌曲')}`, (route !== 'queue-detail' ? sortChipsOrMenuR1(s) : btn(s.reorderMode ? L(s, 'Done', '完成') : L(s, 'Reorder', '调整顺序'), 'ghost', 'toggle-reorder', { sm: true })));
    const rows = songs.length ? (s.reorderMode ? r1ReorderRowsPc(s, songs, route, pid) : r1PcRows(s, sorted, { ctx: route.replace('-detail', ''), ctxId: String(pid), showAlbum: route !== 'album-detail' })) : U.emptyState({ title: L(s, 'Nothing here yet', '这里还没有歌曲') });

    return hero + bodyHtml + toolbar + rows + r1SelectionFloatingBar(s, route === 'playlist-detail' ? pid : '');
  }

  function r1ReorderRowsPc(s, songs, route, pid) {
    const ids = songs.map((t) => t.id).join(',');
    return songs.map((t, i) => {
      let r = U.r1Row({ song: t, platform: 'pc', current: t.id === s.currentId, index: i, listIds: ids, reorder: true, reorderKind: route === 'queue-detail' ? 'queue-detail' : 'playlist', totalCount: songs.length });
      return r.replace(/data-act="move-item-(up|down)"/g, (m) => `${m} data-pid="${pid}" data-qid="${pid}"`);
    }).join('');
  }

  function searchR1Pc(s, q) {
    const query = String(q || '').trim();
    const r = D.searchLibrary(s.tracks, s.playlists, query);
    const group = s.searchGroup || 'all';
    const head = pageHeadR1(s, 'SEARCH', `“${query}”`, r ? L(s, `${r.songs.length} songs · ${r.albums.length} albums · local library`, `${r.songs.length} 首歌曲 · ${r.albums.length} 张专辑 · 本地曲库`) : '');
    if (!r || r.isEmpty) {
      return `<div class="js-search-results-slot">${head}${U.emptyState({ icon: 'search', title: L(s, 'No matches', '没有匹配项'), body: L(s, 'Try another keyword, artist or pinyin.', '换个关键词、歌手或拼音试试。'), action: btn(L(s, 'Clear search', '清空搜索'), 'tonal', 'pc-clear-search') })}</div>`;
    }
    const chips = `<div class="r1-filter-bar">${[['all', L(s, 'All', '全部'), r.total], ['songs', L(s, 'Songs', '歌曲'), r.songs.length], ['albums', L(s, 'Albums', '专辑'), r.albums.length], ['artists', L(s, 'Artists', '艺术家'), r.artists.length], ['folders', L(s, 'Folders', '文件夹'), r.folders.length], ['playlists', L(s, 'Playlists', '歌单'), r.playlists.length]].map(([id, label, n]) => `<button type="button" class="chip ${group === id ? 'selected' : ''}" data-act="pc-search-group-r1" data-val="${id}">${esc(label)} (${n})</button>`).join('')}</div>`;
    const show = (k) => group === 'all' || group === k;
    let html = chips;
    if (show('songs') && r.songs.length) {
      const list = group === 'all' ? r.songs.slice(0, 10) : r.songs;
      html += `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Songs', '歌曲'))}</span></div>` + r1PcRows(s, list, { ctx: 'search', subtitleFn: (t) => `${t.artist} · ${t.album}` });
    }
    if (show('albums') && r.albums.length) {
      html += `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Albums', '专辑'))}</span></div><div class="r1-card-row">${r.albums.slice(0, group === 'all' ? 6 : 50).map((a) => `<div class="r1-music-card" data-act="r1-open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">${U.coverHtml(a.name, { size: 150, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}<div class="r1-mc-title">${esc(a.name)}</div><div class="r1-mc-sub">${esc(a.artist)}</div></div>`).join('')}</div>`;
    }
    if (show('artists') && r.artists.length) {
      html += `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Artists', '艺术家'))}</span></div>` + r.artists.slice(0, 8).map((a) => `<div class="r1-row-face" data-act="r1-open-artist" data-name="${esc(a.name)}"><div style="width:40px;height:40px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;font-weight:700">${esc(Array.from(a.name)[0])}</div><div class="r1-row-text"><div class="r1-row-title">${U.highlightText(a.name, query)}</div><div class="r1-row-sub">${a.songs.length} 首</div></div></div>`).join('');
    }
    if (show('playlists') && r.playlists.length) {
      html += `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Playlists', '歌单'))}</span></div>` + r.playlists.slice(0, 8).map((p) => `<div class="r1-row-face" data-act="open-playlist-detail-pc" data-id="${p.id}">${icon('playlists', { px: 24, color: 'var(--accent)' })}<div class="r1-row-text"><div class="r1-row-title">${U.highlightText(p.name, query)}</div><div class="r1-row-sub">${esc(D.tracksLabel(p.songs.length, s.lang))}</div></div></div>`).join('');
    }
    if (show('folders') && r.folders.length) {
      html += `<div class="r1-shelf-head"><span class="r1-shelf-title">${esc(L(s, 'Folders', '文件夹'))}</span></div>` + r.folders.slice(0, 8).map((f) => `<div class="r1-row-face" data-act="r1-folder-search-open" data-path="${esc(f.path)}">${icon('folder', { px: 22, color: 'var(--accent)' })}<div class="r1-row-text"><div class="r1-row-title">${U.highlightText(f.name, query)}</div><div class="r1-row-sub">${esc(f.path)}</div></div></div>`).join('');
    }
    return `<div class="js-search-results-slot">${head}${html}</div>`;
  }

  Store.searchRenderers['pc:r1'] = function (s, q) {
    const html = searchR1Pc(s, q);
    const open = html.indexOf('>');
    const close = html.lastIndexOf('</div>');
    return html.slice(open + 1, close);
  };

  function settingsR1Pc(s) {
    const isAboutRoute = s.route === 'about';
    if (isAboutRoute && s.settingsCatR1 !== 'about' && !s.navParams._catOverridden) s.settingsCatR1 = 'about';
    return `<div data-page="r1-settings">${pageHeadR1(s, 'SETTINGS', L(s, 'Settings', '设置'), L(s, '7 unified categories · every existing setting preserved · searchable', '7 个统一分类 · 完整保留全部原设置项 · 支持全文搜索'), '')}${R1.renderSettingsBodyR1(s, 'pc')}</div>`;
  }

  function renderPageR1(s) {
    if (s.route === 'search' || (s.searchQuery || '').trim()) return searchR1Pc(s, s.searchQuery || s.navParams.query || '');
    if (s.route === 'settings' || s.route === 'about') return settingsR1Pc(s);

    const libRoutes = LIB_FILTERS.map((x) => x.id);
    if (s.route === 'library') return libraryR1Pc(s, s.libraryTabR1PC || s.navParams.libTab || s.libraryTabR1PC || 'songs');
    if (libRoutes.includes(s.route)) {
      if (s.iaMode === 'legacy' && ['favorites', 'recent', 'leaderboard', 'history', 'bookmarks'].includes(s.route)) {
        return libraryR1Pc(s, s.route).replace(/<div class="r1-filter-bar[\s\S]*?<\/div><div class="r1-lib-toolbar">/, '<div class="r1-lib-toolbar">');
      }
      return libraryR1Pc(s, s.route);
    }
    switch (s.route) {
      case 'home': return s.iaMode === 'legacy' ? foldersContentR1Pc(s) : homePageR1(s);
      case 'playlists': return playlistsR1Pc(s);
      case 'queues': return queuesR1Pc(s);
      case 'equalizer': return `<div data-page="r1-eq">${pageHeadR1(s, 'AUDIO ENGINEERING', L(s, 'Equalizer', '均衡器'), L(s, '10 bands (31.5 Hz – 16 kHz), ±15 dB, per output device.', '10 段均衡（31.5 Hz – 16 kHz），±15 dB，按输出设备保存。'), '')}<div class="r1-card" style="padding:18px">${U.eqPanel({ lang: s.lang, eq: s.eq, r1: true, android: false, rawAccent: getComputedStyle(document.documentElement).getPropertyValue('--accent').trim() || '#EAA574' })}</div></div>`;
      case 'album-detail': case 'artist-detail': case 'playlist-detail': case 'queue-detail': return detailR1Pc(s);
      default: return homePageR1(s);
    }
  }

  // ---- Listening Room (full-window Experience) ----
  function listeningRoomR1(s) {
    const tr = Store.currentTrack();
    const cp = tr && tr.cover ? tr.cover : D.coverPalette(tr ? tr.album : 'Lilt');
    const ptc = D.playerThemeColors('r1', D.r1Palette(s.pack, s.theme, s.accent, 'pc'), cp, s.pack);
    const W = window.innerWidth, H = window.innerHeight - 34;
    const cw = Math.min(W - 48, 1480);
    const compact = cw < 840 || H < 560;
    const ink = ptc.dark ? '#F7F4EE' : '#3A352E';

    const bg = `background: radial-gradient(ellipse at 16% 26%, ${rgba(cp.tint, ptc.dark ? .26 : .3)}, transparent 55%), radial-gradient(ellipse at 88% 80%, ${rgba(cp.glow, .18)}, transparent 55%), linear-gradient(160deg, ${ptc.bgTop}, ${ptc.bgBottom});`;

    const tab = s.playerTabPC || 'lyrics';
    const isRoomSubOpen = tab === 'queue' || tab === 'details';
    // Top-right only keeps Queue & Details (no Lyrics tab). Lyrics is default-open content.
    const tabsSeg = `<div class="r1-room-view-switch row gap6" style="align-items:center">
      <div class="seg" style="background:rgba(255,255,255,.06);border-color:rgba(255,255,255,.08);border-radius:999px;padding:3px">
        ${[['queue', L(s, 'Queue', '队列')], ['details', L(s, 'Details', '详情')]].map(([v, l]) => `<button type="button" class="${tab === v ? 'selected' : ''}" data-act="r1-room-tab" data-val="${v}" style="border-radius:999px;height:28px;padding:0 16px;font-size:12px;${tab === v ? 'background:var(--accent);color:var(--on-accent)' : 'color:inherit'}">${esc(l)}</button>`).join('')}
      </div>
      ${isRoomSubOpen ? iconBtn({ icon: 'close', size: 32, iconSize: 16, cls: 'r1-room-panel-close', color: ink, title: L(s, 'Close panel, back to lyrics', '关闭，返回歌词'), act: 'r1-room-panel-close' }) : ''}
    </div>`;

    const doc = Store.currentLyricsDoc();
    const off = tr ? (tr.lyricsOffsetMs || 0) : 0;

    let sheetBody = '';
    if (tab === 'lyrics') {
      const lines = `<div class="r1-room-lyrics-scroll lyrics-scroll-pane" data-scroll-id="r1-room-lyrics">${U.lyricsLinesHtml(doc, s.position, off, {
        lang: s.lang, fontSize: Math.round(s.lyricsFontSize + (compact ? 4 : 6)), opacity: s.lyricsOpacity / 100, showTranslation: s.lyricsTranslation,
        leftAlign: false, emptyTitle: tr && tr.fetchStatus === 'not_found' ? L(s, 'No verified lyrics match was found.', '没有找到可靠的歌词匹配。') : L(s, 'No lyrics for this track yet', '这首歌还没有歌词'),
        actions: `<div class="row gap8" style="justify-content:center;margin-top:14px">${btn(L(s, 'Search lyrics', '搜索歌词'), 'primary', 'open-lyrics-search', { sm: true, data: { key: tr ? tr.id : '' } })}${btn(L(s, 'Write or import', '编辑或导入'), 'ghost', 'open-lyrics-edit', { sm: true, data: { key: tr ? tr.id : '' } })}</div>`,
      })}</div>`;
      sheetBody = lines;
    } else if (tab === 'queue') {
      const q = Store.liveQueueIds();
      const rows = q.map((id, i) => {
        const t = Store.track(id); if (!t) return '';
        const cur = id === s.currentId;
        return `<div class="row gap12" style="padding:8px 14px;border-radius:12px;background:${cur ? 'var(--accent-soft)' : 'transparent'};cursor:pointer" data-act="r1-room-queue-play" data-idx="${i}">
          ${U.coverHtml(t, { size: 40, radius: 10, mode: 'pc' })}
          <div class="grow" style="min-width:0"><div class="ellip b13" style="color:${cur ? 'var(--accent)' : ink};font-weight:${cur ? 700 : 500}">${esc(t.title)}</div><div class="ellip b11" style="opacity:.6;margin-top:2px">${esc(t.artist)} · ${esc(t.album)}</div></div>
          <span class="mono b11" style="opacity:.6">${fmtDur(t.duration)}</span>
          ${iconBtn({ icon: 'close', size: 28, iconSize: 14, title: '移除', act: 'pc-qd-remove', data: { idx: i } })}
        </div>`;
      }).join('');
      sheetBody = `<div class="row-between" style="padding:2px 6px 10px;flex:none"><span class="b12" style="font-weight:600">${esc(L(s, `Queue · ${q.length} tracks`, `当前队列 · ${q.length} 首`))}</span><div class="row gap6">${btn(L(s, 'Locate current', '定位当前'), 'ghost', 'r1-room-locate-cur', { sm: true })}${btn(L(s, 'Save queue', '存为队列'), 'tonal', 'open-save-queue-prompt', { sm: true })}</div></div>
        <div style="flex:1;overflow-y:auto;padding:4px">${rows || U.emptyState({ title: L(s, 'Queue is empty', '队列是空的') })}</div>`;
    } else {
      const kv = (k, v) => `<div class="row-between" style="padding:8px 0;gap:16px;font-size:12.5px"><span style="opacity:.62">${esc(k)}</span><span style="text-align:right;max-width:68%">${esc(v)}</span></div>`;
      sheetBody = `<div style="flex:1;overflow-y:auto;padding:6px 6px 16px">
        <div class="row gap8 wrap" style="margin-bottom:12px">${btn(L(s, 'Edit tags', '编辑标签'), 'tonal', 'r1-open-tags-current', { sm: true })}${btn(L(s, 'Add bookmark', '添加书签'), 'ghost', 'open-bookmark-modal', { sm: true })}${btn(L(s, 'Open containing folder', '打开所在目录'), 'ghost', 'locate-file-demo', { sm: true })}</div>
        ${tr ? kv(L(s, 'Title', '标题'), tr.title) + kv(L(s, 'Artist', '艺术家'), tr.artist) + kv(L(s, 'Album', '专辑'), tr.album) + kv(L(s, 'Genre', '流派'), tr.genre || '—') + kv(L(s, 'Year / Track', '年份 / 音轨号'), `${tr.year || '—'} / ${tr.track || '—'}`) + kv(L(s, 'Format', '音频格式'), `${tr.format} · ${tr.sampleRate} Hz · ${tr.channels} ch · ${tr.bitrate} kb/s`) + kv(L(s, 'Duration', '时长'), fmtDur(tr.duration)) + kv(L(s, 'Size', '文件大小'), `${(tr.size / 1048576).toFixed(2)} MB`) : ''}
        <div class="mono" style="font-size:10.5px;opacity:.65;margin-top:12px;word-break:break-all">${esc(tr ? tr.pcPath : '')}</div>
        ${tr && (tr.bookmarks || []).length ? `<div class="b12" style="font-weight:700;margin:16px 0 6px">${esc(L(s, 'Bookmarks', '书签'))}</div>${tr.bookmarks.map((b) => `<div class="row-between" style="padding:6px 0;font-size:12px"><span>${esc(b.note || L(s, 'Bookmark', '书签'))}</span><button type="button" class="btn btn-ghost btn-sm mono" data-act="jump-bookmark" data-pos="${b.position}">${fmtDur(b.position)}</button></div>`).join('')}` : ''}
      </div>`;
    }

    const leftCol = compact ? '' : `<div class="r1-room-left">
      <div class="r1-room-cover-wrap">
        <div class="r1-room-halo" style="--room-halo:${rgba(cp.tint, .55)}"></div>
        <div class="r1-room-cover">${tr ? U.coverHtml(tr, { size: 280, radius: 18, mode: 'pc', style: 'width:100%;height:100%' }) : ''}</div>
      </div>
      <div class="r1-room-title ellip" title="${esc(tr ? tr.title : '')}">${esc(tr ? tr.title : L(s, 'Nothing playing', '暂无播放'))}</div>
      <div class="r1-room-artist ellip" style="opacity:.78">${esc(tr ? `${tr.artist} · ${tr.album}` : '')}</div>
      ${tr ? `<div class="r1-room-tags"><span class="r1-room-tag">${esc(tr.format)}</span><span class="r1-room-tag">${(tr.sampleRate / 1000).toFixed(1)} kHz</span><span class="r1-room-tag">${tr.bitrate} kb/s</span><span class="r1-room-tag">${esc(L(s, 'LOCAL', '本地'))}</span></div>` : ''}
      ${s.visualizer ? `<div class="spectrum-box" style="height:34px;margin-top:12px;opacity:.92"><canvas class="js-spectrum-canvas"></canvas></div><div class="row-between b11" style="opacity:.6;margin-top:2px"><span>${esc(L(s, 'SOUND LINES', '光丝频谱'))}</span><span class="js-visual-badge accent">${s.playing ? L(s, 'LIVE', '实时') : 'PAUSED'}</span></div>` : ''}
      ${R1.activeStatusBadges(s)}
    </div>`;

    const compactHeader = compact ? `<div class="r1-room-compact-header row gap14" style="flex:none;padding:4px 4px 8px">
      ${tr ? U.coverHtml(tr, { size: 72, radius: 14, mode: 'pc' }) : ''}
      <div class="grow" style="min-width:0"><div class="ellip" style="font-size:18px;font-weight:700">${esc(tr ? tr.title : '')}</div><div class="b12 ellip" style="opacity:.75;margin-top:2px">${esc(tr ? `${tr.artist} · ${tr.album} · ${tr.format}` : '')}</div></div>
      ${iconBtn({ icon: 'bookmark', size: 32, iconSize: 17, title: L(s, 'Bookmark', '书签'), act: 'open-bookmark-modal' })}
    </div>` : '';

    const seekRow = `<div class="pc-np-seek-row" style="color:${ink};opacity:.8"><span class="mono js-pos-text" style="width:40px">${fmtDur(s.position)}</span>${U.rangeHtml({ value: Math.round(s.position * 10), min: 0, max: Math.round((tr ? tr.duration : 1) * 10), step: 1, act: 'np-seek-range', cls: 'js-seek-range grow', color: 'var(--accent)' })}<span class="mono js-dur-text" style="width:40px;text-align:right">${fmtDur(tr ? tr.duration : 0)}</span></div>`;

    const bottom = `<div class="r1-room-bottom" style="color:${ink}">
      ${seekRow}
      <div class="r1-room-transport-row">
        <div class="r1-room-util-side">
          <button type="button" class="r1-room-tool-btn" style="${compact ? 'padding:0 10px' : ''}" data-act="toggle-lyrics-offset-popover" title="${esc(L(s, 'Lyrics offset calibration', '歌词偏移校准'))}">${icon('sliders', { px: 15 })}<span>${esc(L(s, 'Offset', '偏移'))}</span></button>
          ${tab === 'lyrics' ? iconBtn({ icon: 'list', size: 32, iconSize: 15, color: ink, title: L(s, 'Lyrics search', '歌词搜索'), act: 'open-lyrics-search', data: { key: tr ? tr.id : '' } }) + iconBtn({ icon: 'edit', size: 32, iconSize: 15, color: ink, title: L(s, 'Edit lyrics', '编辑歌词'), act: 'open-lyrics-edit', data: { key: tr ? tr.id : '' } }) : ''}
          ${compact ? `<button type="button" class="r1-room-tool-btn ${s.eq.enabled ? 'on' : ''}" style="width:36px;padding:0;justify-content:center" data-act="r1-open-eq-from-pop" title="${esc(L(s, 'Equalizer', '均衡器'))}" aria-label="EQ">${icon('equalizer', { px: 15 })}</button>` : ''}
        </div>
        <div style="width:${compact ? '248px' : '320px'};max-width:42vw;flex:none">${U.transportCentered({ mode: s.mode, lang: s.lang, playing: s.playing, favorite: tr ? tr.favorite : false, playSize: compact ? 50 : 56, sideSize: compact ? 38 : 44, iconSize: compact ? 24 : 28 })}</div>
        <div class="r1-room-util-side right" style="${compact ? 'gap:6px' : ''}">
          <button type="button" class="r1-room-tool-btn" style="${compact ? 'padding:0 10px' : ''}" data-act="toggle-r1-tools-pop" title="${esc(L(s, 'Sound & tools', '音效与工具'))}">${icon('sliders', { px: 15 })}<span>${esc(compact ? L(s, 'Tools', '音效') : L(s, 'Sound & tools', '音效与工具'))}</span></button>
          ${compact
            ? iconBtn({ icon: s.muted || s.volume === 0 ? 'volumeMute' : 'volume', size: 34, iconSize: 16, color: ink, title: L(s, 'Volume', '音量'), act: 'toggle-volume-popup' })
            : `<div class="row gap4" style="background:rgba(255,255,255,.06);border-radius:10px;padding:0 8px;flex:none">${icon('volume', { px: 15 })}${U.rangeHtml({ value: Math.round(s.volume * 100), min: 0, max: 100, act: 'volume-change', label: 'volume' }).replace('class="lilt-range "', 'style="width:64px" class="lilt-range ')}</div>`}
          ${iconBtn({ icon: 'desktopLyrics', size: 36, iconSize: 17, color: s.desktopLyrics ? 'var(--accent)' : ink, title: L(s, 'Desktop lyrics switch', '桌面歌词开关'), act: 'toggle-desktop-lyrics' })}
        </div>
      </div>
    </div>`;

    return `<div class="r1-room ${compact ? 'r1-room-compact' : ''}" style="${bg}color:${ink};--room-ink:${ink};--room-pill-bg:${ptc.dark ? 'rgba(255,255,255,.09)' : 'rgba(0,0,0,.06)'};--room-active-ink:${ptc.dark ? '#FFFDF9' : (ptc.ink || '#2E2A26')}">
      <div class="r1-room-bg"></div>
      <div class="r1-room-frame">
        <div class="r1-room-top" style="color:${ink}">
          <div class="row gap8">
            <button type="button" class="icon-btn" style="color:${ink}" data-act="r1-room-close" title="${esc(L(s, 'Collapse', '收起播放页'))}">${icon('chevronDown', { px: 20 })}</button>
            <div><div class="b12" style="font-weight:700;letter-spacing:.04em">${esc(L(s, 'Listening Room', '聆听室 · 正在播放'))}</div><div class="b11" style="opacity:.6;font-size:10px">Lilt Soundfield · ${esc(tr ? tr.format : 'LOCAL')}</div></div>
          </div>
          ${tabsSeg}
        </div>
        ${compactHeader}
        <div class="r1-room-body" style="color:${ink};padding-left:${compact ? 20 : 24}px;padding-right:${compact ? 20 : 24}px">
          ${leftCol}
          <div class="r1-room-right"><div class="r1-room-sheet" style="color:${ink}">${sheetBody}</div></div>
        </div>
        ${bottom}
      </div>
    </div>`;
  }

  function renderPcR1(s) {
    // Companion stages (reuse clean companion windows on abstract desktop stage with R1 polish)
    if (s.route === 'mini-player' || s.route === 'desktop-lyrics' || s.route === 'tray' || s.route === 'smtc') {
      // Reuse Baseline companion stage layout via its registered renderer by temporarily switching design flag read.
      // Instead build directly using helper window builders from Store.pcBaselineHelpers.
      return r1CompanionStage(s);
    }
    if (s.route === 'player') return `<div style="position:relative;width:100%;height:100%;overflow:hidden">${titlebarR1(s).replace('pc-titlebar', 'pc-titlebar')} ${listeningRoomR1(s)} ${toolsPopoverR1(s)}</div>`;

    const hasWall = s.pack === 'custom' && !!s.customWallpaper;
    const wallHtml = hasWall ? `<div class="r1-custom-bg" style="background-image:url('${esc(s.customWallpaper)}')"></div>` : '';
    return `<div class="r1-p ${s.railCompact ? 'rail-compact' : ''}" data-route="${esc(s.route)}" data-ia="${esc(s.iaMode)}" data-pack="${esc(s.pack)}">
      ${wallHtml}
      ${titlebarR1(s)}
      <div style="flex:1;min-height:0;display:flex;flex-direction:column;position:relative;z-index:2">
        ${topBarR1(s)}
        <div class="r1-shell-body">
          ${sideNavR1(s)}
          <div class="r1-center-col">
            <div class="r1-page-scroll" data-scroll-id="r1-pc-scroll"><div class="r1-page-inner">${renderPageR1(s)}</div></div>
          </div>
          ${(!['settings', 'equalizer'].includes(s.route) || s.contextDockForceOpen) ? contextDockHtml(s) : ''}
        </div>
      </div>
      ${playerBarR1(s)}
      ${toolsPopoverR1(s)}
    </div>`;
  }

  function r1CompanionStage(s) {
    // R1 companions: clean borderless mini (native caption off by default in R1 unless toggled) & refined desktop lyrics (single line hierarchy + clear toolbar).
    const tr = Store.currentTrack();
    const showMini = s.route === 'mini-player' || s.miniPlayerSetting || s.route === 'tray' || s.route === 'smtc';
    const showDl = s.route === 'desktop-lyrics' || s.desktopLyrics || s.route === 'tray';

    let miniHtml = '';
    if (showMini) {
      // Use native borderless inner card directly (R1 does not inject Win11 white titlebar).
      const html = Store.pcBaselineHelpers ? Store.pcBaselineHelpers.miniPlayerWindowHtml(Object.assign({}, s, { design: 'baseline', miniNativeCaption: s.r1MiniNativeCaption })) : '';
      miniHtml = `<div class="pc-mini-win-wrap">${html}</div>`;
    }

    let dlHtml = '';
    if (showDl) {
      dlHtml = renderR1DesktopLyrics(s, tr);
    }

    return `<div class="pc-desktop-stage">
      <div class="pc-stage-hint row gap10" style="pointer-events:auto">
        <b>Lilt 声场 · ${s.route === 'mini-player' ? '无边框迷你播放器' : s.route === 'desktop-lyrics' ? '桌面歌词（单行主词 + 次级行）' : '系统集成示意'}</b>
        ${s.route === 'mini-player' ? `<label class="row gap4 b11"><input type="checkbox" ${s.r1MiniNativeCaption ? 'checked' : ''} data-act="r1-mini-caption-check">对比显示 Win11 标题条</label>` : ''}
        <button type="button" class="btn btn-tonal btn-sm" data-act="pc-stage-back-main">返回主窗口</button>
      </div>
      ${dlHtml}${miniHtml}
      <div class="pc-taskbar"><div class="tb-task-ico">⊞</div><div class="tb-task-ico lilt">${icon('musicNote', { px: 18 })}</div></div>
      ${s.trayOpen || s.route === 'tray' ? `<div class="pc-tray-pop"><div class="pc-tray-item" data-act="pc-stage-back-main">${icon('music', { px: 15 })}<span>显示主窗口</span></div><div class="pc-tray-item" data-act="toggle-play">${icon(s.playing ? 'pause' : 'play', { px: 15 })}<span>${s.playing ? '暂停' : '播放'}</span></div><div class="pc-tray-item" data-act="next-track">${icon('next', { px: 15 })}<span>下一首</span></div></div>` : ''}
      ${s.smtcOpen || s.route === 'smtc' ? `<div class="pc-smtc-pop"><div class="row-between b11 muted" style="margin-bottom:10px"><span>系统媒体控制 SMTC（模拟）</span><span class="tag">示意</span></div><div class="row gap10">${tr ? U.coverHtml(tr, { size: 52, mode: 'pc' }) : ''}<div><b class="b13">${esc(tr ? tr.title : '')}</b><div class="muted b11">${esc(tr ? tr.artist : '')}</div></div></div><div class="row" style="justify-content:center;gap:16px;margin-top:12px">${iconBtn({ icon: 'prev', act: 'prev-track', color: '#fff' })}${iconBtn({ icon: s.playing ? 'pause' : 'play', act: 'toggle-play', color: 'var(--accent)' })}${iconBtn({ icon: 'next', act: 'next-track', color: '#fff' })}</div></div>` : ''}
    </div>`;
  }

  function renderR1DesktopLyrics(s, tr) {
    const doc = Store.currentLyricsDoc();
    const locked = s.desktopLyricsLocked;
    const off = tr ? (tr.lyricsOffsetMs || 0) : 0;
    const idx = doc.empty ? -1 : Math.max(0, D.activeLyricIndex(doc, s.position, off));
    const line = doc.lines[idx >= 0 ? idx : 0];
    const nxt = doc.lines[idx + 1];
    const mainTxt = line ? D.splitTranslation(line).main : (tr ? tr.title : '');
    const trTxt = line && s.lyricsTranslation ? D.splitTranslation(line).sub : '';
    const nextTxt = nxt ? D.splitTranslation(nxt).main : '';
    const played = s.desktopLyricPlayedColor, unplayed = s.desktopLyricUnplayedColor;
    const prog = doc.empty || idx < 0 ? 1 : D.lyricProgress(doc, idx, s.position, off);
    const fs = clamp(Math.round(s.desktopLyricSize * 0.76), 16, 34);
    return `<div class="pc-dl-wrap" style="width:min(960px,94%)">
      ${locked ? `<button type="button" class="pc-dl-puck" data-act="unlock-desktop-lyrics">${icon('unlock', { px: 14 })}<span>${esc(L(s, 'Unlock', '解锁'))}</span></button>` : ''}
      <div class="pc-dl-card ${locked ? 'locked' : 'unlocked'}" style="height:auto;min-height:150px;padding:${locked ? '18px 26px' : '10px 20px 16px'}">
        ${!locked ? `<div class="pc-dl-header" style="margin-bottom:10px"><span class="muted b11">Lilt 桌面歌词 · R1</span><div class="pc-dl-toolbar-pill">
          <button type="button" class="icon-btn" style="width:24px;height:24px;color:${tr && tr.favorite ? D.FAV_RED : '#fff'}" data-act="toggle-favorite-current">${icon('heart', { px: 14, filled: !!(tr && tr.favorite) })}</button>
          ${U.iconBtn({ icon: 'prev', size: 24, iconSize: 13, title: '上一首', act: 'prev-track' }).replace('color:var(--muted)', 'color:#fff')}
          ${U.iconBtn({ icon: s.playing ? 'pause' : 'play', size: 24, iconSize: 13, title: '播放/暂停', act: 'toggle-play' }).replace('class="icon-btn', 'style="color:#fff" class="icon-btn')}
          ${U.iconBtn({ icon: 'next', size: 24, iconSize: 13, title: '下一首', act: 'next-track' }).replace('class="icon-btn', 'style="color:#fff" class="icon-btn')}
          ${U.iconBtn({ icon: 'expand', size: 24, iconSize: 13, title: '打开聆听室', act: 'close-companion-to-player' }).replace('class="icon-btn', 'style="color:#fff" class="icon-btn')}
          ${U.iconBtn({ icon: 'lock', size: 24, iconSize: 13, title: '锁定', act: 'lock-desktop-lyrics-on' }).replace('class="icon-btn', 'style="color:#fff" class="icon-btn')}
          ${U.iconBtn({ icon: 'close', size: 24, iconSize: 13, title: '关闭桌面歌词', act: 'dl-win-close' }).replace('class="icon-btn', 'style="color:#fff" class="icon-btn')}
        </div></div>` : ''}
        <div style="line-height:1.28;font-weight:800;font-size:${fs}px;color:${mainColorFallback(unplayed)};background:linear-gradient(90deg, ${played} ${(prog * 100).toFixed(1)}%, ${unplayed} ${(prog * 100).toFixed(1)}%);-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent">${esc(mainTxt)}</div>
        ${trTxt ? `<div style="font-size:${Math.round(fs * 0.62)}px;opacity:.82;margin-top:4px;color:${locked ? unplayed : '#E8E2D8'};font-weight:600">${esc(trTxt)}</div>` : ''}
        ${nextTxt ? `<div style="font-size:${Math.round(fs * 0.54)}px;color:${locked ? rgba(unplayed, .72) : 'rgba(232,226,216,.55)'};margin-top:10px;font-weight:600">${esc(nextTxt)}</div>` : ''}
      </div>
    </div>`;
  }
  function mainColorFallback(c) { return c; }

  Store.registerRenderer('r1', 'pc', renderPcR1);

  // ---- PC R1 Actions ----
  const acts = {
    'r1-toggle-rail': (el, ev, s) => { s.railCompact = !s.railCompact; Store.render({ full: true }); },
    'r1-toggle-dock': (el, ev, s) => {
      if (['settings', 'equalizer'].includes(s.route)) s.contextDockForceOpen = !s.contextDockForceOpen;
      else s.contextDockOpen = !s.contextDockOpen;
      Store.render({ full: true });
    },
    'r1-dock-tab': (el, ev, s) => { s.contextDockTab = el.dataset.val || 'now'; Store.render({ full: true }); },
    'r1-toggle-tools-pop': (el, ev, s) => { s.r1ToolsPop = !s.r1ToolsPop; Store.render({ full: true }); },
    'toggle-r1-tools-pop': (el, ev, s) => { s.r1ToolsPop = !s.r1ToolsPop; Store.render({ full: true }); },
    'r1-open-eq-from-pop': (el, ev, s) => { s.r1ToolsPop = false; Store.navigate('equalizer'); },
    'r1-tools-speed': (el, ev, s) => {
      const v = Number(el.value);
      s.speed = Math.round(v * 100) / 100;
      el.style.setProperty('--fill', `${((s.speed - 0.5) / 2.5) * 100}%`);
      document.querySelectorAll('.js-speed-draft-val').forEach((n) => n.textContent = `${s.speed.toFixed(2)}×`);
    },
    'sleep-quick-min': (el, ev, s) => {
      const m = Number(el.dataset.min || 30);
      s.sleep.active = true; s.sleep.mode = 'time'; s.sleep.remainingSec = m * 60; s.sleep.waitEnd = false;
      s.r1ToolsPop = false;
      Store.toast(L(s, `Sleep timer: ${m} min`, `定时 ${m} 分钟后停止`));
      Store.render({ full: true });
    },
    'sleep-after-one': (el, ev, s) => {
      s.sleep.active = true; s.sleep.mode = 'tracks'; s.sleep.tracksLeft = 1; s.stopAfter = false; s.r1ToolsPop = false;
      Store.toast(L(s, 'Will stop after this song', '本曲结束后停止'));
      Store.render({ full: true });
    },
    'sleep-stop-direct': (el, ev, s) => { s.sleep.active = false; s.r1ToolsPop = false; Store.toast(L(s, 'Sleep timer stopped', '定时已停止')); Store.render({ full: true }); },
    'r1-lib-filter': (el, ev, s) => {
      const v = el.dataset.val || 'songs';
      if (s.route !== 'library') { s.route = 'library'; }
      s.libraryTabR1PC = v;
      s.navParams.libTab = v;
      s.selected = []; s.selectionMode = false;
      Store.render({ full: true });
    },
    'r1-quick-nav': (el, ev, s) => {
      const r = el.dataset.route || 'library';
      if (r === 'library') { s.libraryTabR1PC = el.dataset.libtab || 'songs'; Store.navigate('library', { libTab: s.libraryTabR1PC }); s.libraryTabR1PC = el.dataset.libtab || 'songs'; }
      else Store.navigate(r, { libTab: el.dataset.libtab });
    },
    'r1-resume-current': (el, ev, s) => { if (s.currentId) { s.playing = true; Store.render({ full: true }); } else { const first = Store.visibleTracks()[0]; if (first) Store.playTrack(first.id, Store.visibleTracks().map((t) => t.id)); } },
    'r1-play-from-card': (el, ev, s) => {
      const ids = (el.dataset.list || '').split(',').filter(Boolean);
      const pos = Math.max(0, ids.indexOf(el.dataset.key));
      Store.playContext(ids, pos, false);
    },
    'r1-open-album': (el, ev, s) => Store.navigate('album-detail', { albumName: el.dataset.name, artist: el.dataset.artist || '', detailId: el.dataset.name }),
    'r1-open-artist': (el, ev, s) => Store.navigate('artist-detail', { artistName: el.dataset.name, detailId: el.dataset.name }),
    'open-playlist-detail-pc': (el, ev, s) => Store.navigate('playlist-detail', { detailId: Number(el.dataset.id) }),
    'open-queue-detail-pc': (el, ev, s) => Store.navigate('queue-detail', { detailId: Number(el.dataset.id) }),
    'pc-pl-more-r1': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect();
      Store.openMenu('playlist-overflow', r, { id: Number(el.dataset.id), align: 'right' });
    },
    'r1-open-player-queue-tab': (el, ev, s) => { s.lastNonPlayerRoute = s.route; Store.navigate('player', {}, { recordHistory: false }); s.playerTabPC = 'queue'; Store.render({ full: true }); },
    'r1-room-tab': (el, ev, s) => {
      const v = el.dataset.val || 'queue';
      s.playerTabPC = (v !== 'lyrics' && s.playerTabPC === v) ? 'lyrics' : v;
      Store.render({ full: true });
    },
    'r1-room-panel-close': (el, ev, s) => { s.playerTabPC = 'lyrics'; s.r1ToolsPop = false; s.lyricsOffsetPopover = false; Store.render({ full: true }); },
    'r1-room-close': (el, ev, s) => { s.route = s.lastNonPlayerRoute && s.lastNonPlayerRoute !== 'player' ? s.lastNonPlayerRoute : 'home'; s.playerTabPC = 'lyrics'; s.r1ToolsPop = false; Store.render({ full: true }); },
    'open-player': (el, ev, s) => {
      if (el.closest('.r1-pb-track')) { if (s.route !== 'player') { s.lastNonPlayerRoute = s.route; } }
      if (s.route !== 'player') { s.lastNonPlayerRoute = s.route === 'player' ? s.lastNonPlayerRoute : s.route; s.playerTabPC = 'lyrics'; }
      s.route = 'player'; s.r1ToolsPop = false; Store.render({ full: true });
    },
    'r1-room-queue-play': (el, ev, s) => {
      if (ev.target.closest('button')) return;
      const idx = Number(el.dataset.idx || 0), q = Store.liveQueueIds();
      if (idx >= 0 && idx < q.length) Store.playTrack(q[idx], q, { autoPlay: true });
    },
    'r1-dock-play-idx': (el, ev, s) => {
      if (ev.target.closest('button')) return;
      const idx = Number(el.dataset.idx || 0), q = Store.liveQueueIds();
      if (idx >= 0 && idx < q.length) Store.playTrack(q[idx], q, { autoPlay: true });
    },
    'r1-room-locate-cur': (el) => {
      requestAnimationFrame(() => { const cur = document.querySelector('.r1-room-sheet .row[style*="accent-soft"]'); if (cur) cur.scrollIntoView({ block: 'center' }); });
    },
    'r1-open-tags-current': (el, ev, s) => Store.openModal('tag-editor', { keys: [s.currentId] }),
    'row-click-m3': (el, ev, s) => {
      if (ev.target.closest('button')) return;
      const key = el.dataset.key;
      if (s.selectionMode) {
        if (s.selected.includes(key)) s.selected = s.selected.filter((x) => x !== key); else s.selected.push(key);
        Store.render({ full: true }); return;
      }
      const list = el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : [key];
      Store.playContext(list, Number(el.dataset.pos || 0), false);
    },
    'row-menu': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect();
      Store.openMenu('song-row', r, { key: el.dataset.key, ctx: el.dataset.ctx || 'library', ctxId: el.dataset.ctxId || '' });
    },
    'pc-search-group-r1': (el, ev, s) => {
      s.searchGroup = el.dataset.val || 'all';
      Store.render({ full: true });
      const inp = document.getElementById('r1-pc-cmd-input');
      if (inp) { inp.focus(); try { inp.setSelectionRange(inp.value.length, inp.value.length); } catch (e) {} }
    },
    'r1-folder-search-open': (el, ev, s) => { s.searchQuery = ''; s.folderPath = el.dataset.path || ''; s.libraryTabR1PC = 'folders'; Store.navigate('library', { libTab: 'folders' }); s.folderPath = el.dataset.path || ''; Store.render({ full: true }); },
    'r1-mini-caption-check': (el, ev, s) => { s.r1MiniNativeCaption = !!el.checked; Store.render({ full: true }); },
    'navigate': (el, ev, s) => {
      const r = el.dataset.route || el.dataset.val;
      // R1 PC: sidebar/library canonical routes shouldn't hit Android branch; call navigate after temporarily platform guard? Navigate already handles PC.
      Store.navigate(r, { libTab: el.dataset.libtab }, { recordHistory: el.dataset.recordhistory !== '0' });
      if (r === 'library') {
        s.libraryTabR1PC = el.dataset.libtab || s.libraryTabR1PC || 'songs';
        Store.render({ full: true });
      }
    },
  };

  // Override navigate ONLY for pc:r1 so Android-specific remapping in Store.navigate doesn't interfere with PC canonical routes.
  acts['navigate'] = (el, ev, s) => {
    const r = el.dataset.route || el.dataset.val || 'home';
    const libtab = el.dataset.libtab;
    s.libraryTabR1PC = r === 'library' ? (libtab || s.libraryTabR1PC || 'songs') : s.libraryTabR1PC;
    // Use store navigate but on PC (s.platform==='pc') store doesn't run Android remapping anyway.
    Store.navigate(r, { libTab: libtab || s.libraryTabR1PC }, { recordHistory: true });
  };

  Store.registerActions(acts, 'pc:r1');
  // Ensure shared pc fallback for row-menu if pc:r1 doesn't have it (already here).
})();
