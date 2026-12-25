/* PC Baseline renderer — faithful to shell.rs, common.rs, pages.rs, now_playing.rs, companion.rs.
 * UI-only, offline. Supports rawBugs toggle (literal ???? strings + 5-slot narrow header overlap),
 * miniNativeCaption toggle (Win11 white caption on mini window), Classic 5 modes, 6 skins. */
(function () {
  'use strict';
  const D = window.LiltData, U = window.LiltUI, I = window.LiltIcons, Store = window.LiltStore;
  const { esc, fmtDur, fmtTotal, tracksLabel, songsLabel, albumsLabel, rgba, mix, clamp } = D;
  const icon = (name, o) => I.icon(name, o);

  function L(s, en, zh) { return s.lang === 'zh' ? zh : en; }

  function listenStatsPC() {
    const r = D.listenStatsForDays(Store.S.listenDays || {});
    return { all: r.total, week: r.week, today: r.today };
  }
  function fmtStatPC(sec, unit, lang) {
    if (unit === 'minutes') { const m = Math.floor(Math.max(0, sec) / 60); return lang === 'zh' ? `${m} 分钟` : `${m} min`; }
    return D.fmtTotal(sec, lang);
  }

  function iconBtn(o) { return U.iconBtn(o); }
  function btn(label, kind, act, opts = {}) {
    return U.btn(Object.assign({ label, kind, act }, opts));
  }

  function themeModeLabel(mode, lang) {
    const m = { light: ['Light', '浅色'], dark: ['Dark', '深色'], black: ['Black', '纯黑'], day_night: ['Day/Night', '昼夜'], system: ['System', '跟随系统'] }[mode] || ['Dark', '深色'];
    return L({ lang }, m[0], m[1]);
  }

  function sidebarHtml(s) {
    const compact = window.innerWidth < 900;
    const pageMapDetail = { 'album-detail': 'albums', 'artist-detail': 'artists', 'playlist-detail': 'playlists', 'queue-detail': 'queues' };
    const curPage = pageMapDetail[s.route] || (s.route === 'search' ? 'folders' : s.route);

    const item = (id, ico, zh, en) => {
      const on = curPage === id;
      return `<button type="button" class="pc-nav-item ${on ? 'selected' : ''}" data-act="pc-nav" data-route="${id}" title="${esc(L(s, en, zh))}" aria-current="${on ? 'page' : 'false'}">${icon(ico)}<span>${esc(L(s, en, zh))}</span></button>`;
    };
    const group1 = item('folders', 'folder', '文件夹', 'Folders') + item('playlists', 'list', '歌单', 'Playlists') + item('songs', 'music', '歌曲', 'Songs') + item('albums', 'disc', '专辑', 'Albums') + item('artists', 'sparkle', '艺术家', 'Artists');
    const group2 = item('favorites', 'heart', '我喜欢', 'Favorites') + item('leaderboard', 'leaderboard', '排行榜', 'Leaderboard') + item('recent', 'clock', '最近添加', 'Recently added') + item('history', 'history', '播放历史', 'History') + item('bookmarks', 'bookmark', '书签', 'Bookmarks') + item('queues', 'queue', '队列', 'Queues') + item('equalizer', 'sliders', '均衡器', 'Equalizer');

    const totalSec = s.tracks.reduce((a, t) => a + t.duration, 0);
    const albumCount = Store.getAlbums().length;
    const libMain = s.lang === 'zh' ? `${s.tracks.length} 首 · ${albumCount} 张专辑` : `${s.tracks.length} tracks · ${albumCount} albums`;

    return `<aside class="pc-sidebar" aria-label="${esc(L(s, 'Library', '曲库'))}">
      <div class="pc-side-scroll no-scrollbar" data-scroll-id="pc-sidebar">
        <div class="pc-nav-label">${esc(L(s, 'LIBRARY', '曲库'))}</div>
        ${group1}
        <div class="pc-nav-sep"></div>
        <div class="pc-nav-label">${esc(L(s, 'COLLECTIONS', '收藏'))}</div>
        ${group2}
      </div>
      <div class="pc-lib-card">
        <div class="lc-top"><span>${esc(L(s, 'LIBRARY', '曲库'))}</span><span>↻</span></div>
        <div class="lc-main">${esc(libMain)}</div>
        <div class="lc-sub">${esc(fmtTotal(totalSec, s.lang))} · ${esc(D.whenLabel(s.lastScanTs || Math.floor(Date.now() / 1000), s.lang))}</div>
        ${s.scanState === 'scanning' ? `<div class="accent" style="font-size:9.5px;margin-top:3px">${esc(L(s, 'Scanning', '正在扫描'))} ${s.scanSeen || 0}</div>` : ''}
      </div>
    </aside>`;
  }

  function topBarHtml(s) {
    const compact = window.innerWidth < 900;
    const packLabel = D.packLabel(s.pack, s.lang);
    const themeLabel = s.pack === 'classic' && !compact ? `${packLabel}  ·  ${themeModeLabel(s.theme, s.lang)}` : packLabel;
    return `<div class="pc-topbar">
      <div class="pc-search-box" role="search">
        ${icon('search')}
        <input type="text" value="${esc(s.searchQuery || '')}" placeholder="${esc(L(s, 'Search your library', '搜索曲库'))}" data-act="search-input" id="pc-top-search-input" aria-label="${esc(L(s, 'Search your library', '搜索曲库'))}" autocomplete="off">
        ${s.searchQuery ? `<button type="button" class="pc-search-clear" data-act="pc-clear-search" aria-label="${esc(L(s, 'Clear search', '清空搜索'))}">${icon('close', { px: 13 })}</button>` : ''}
      </div>
      <button type="button" class="pc-quark-top-btn" data-act="open-quark-modal" title="${esc(L(s, 'Get Quark netdisk link', '获取夸克网盘链接'))}" aria-label="${esc(L(s, 'Get Quark netdisk link', '获取夸克网盘链接'))}">${icon('link', { px: 16 })}</button>
      <div class="pc-top-right">
        <span class="pc-local-badge"><i></i><span>${esc(L(s, 'LOCAL', '本地'))}</span></span>
        <button type="button" class="pc-lang-btn" data-act="set-lang" data-val="${s.lang === 'zh' ? 'en' : 'zh'}">${s.lang === 'zh' ? 'EN' : '中文'}</button>
        <button type="button" class="pc-theme-combo" data-act="open-theme-menu" title="${esc(themeLabel)}"><span>${esc(themeLabel)}</span>${icon('chevronDown', { px: 12 })}</button>
        <button type="button" class="icon-btn" style="width:30px;height:30px" data-act="navigate" data-route="settings" title="${esc(L(s, 'Settings', '设置'))}" aria-label="${esc(L(s, 'Settings', '设置'))}">${icon('settings', { px: 16 })}</button>
      </div>
    </div>`;
  }

  function playerBarHtml(s) {
    const tr = Store.currentTrack();
    const wideVol = window.innerWidth > 980;
    const dur = tr ? tr.duration : 252;
    const pct = (s.position / (dur || 1)) * 100;
    const cov = tr ? U.coverHtml(tr, { size: 40, radius: 6, mode: 'pc', accent: s.accent }) : `<div class="cover" style="width:40px;height:40px;border-radius:6px;display:flex;align-items:center;justify-content:center">${icon('music', { px: 20 })}</div>`;
    return `<div class="pc-playerbar">
      <div class="pc-pb-seek" data-act="pb-seek-strip" role="slider" aria-valuemin="0" aria-valuemax="${dur}" aria-valuenow="${Math.round(s.position)}" tabindex="0" aria-label="${esc(L(s, 'Playback position', '播放进度'))}"><div class="pc-pb-seek-fill js-progress-fill" style="width:${pct.toFixed(2)}%"></div></div>
      <div class="pc-pb-left" data-act="open-player" role="button" title="${esc(L(s, 'Open player', '打开播放页'))}">
        ${cov}
        <div class="grow" style="min-width:0">
          <div class="pc-pb-title" style="max-width:${window.innerWidth < 900 ? '130px' : '240px'}">${esc(tr ? tr.title : L(s, 'Choose a song', '选择一首歌'))}</div>
          <div class="pc-pb-artist" style="max-width:${window.innerWidth < 900 ? '130px' : '240px'}">${esc(tr ? tr.artist : L(s, 'Your local library', '你的本地曲库'))}</div>
        </div>
      </div>
      <div class="pc-pb-center">${U.transportPC({ playing: s.playing, mode: s.mode, favorite: tr ? tr.favorite : false, lang: s.lang, playSize: 44 })}</div>
      <div class="pc-pb-right">
        ${wideVol
          ? `<div class="pc-vol-wrap">${iconBtn({ icon: s.muted || s.volume === 0 ? 'volumeMute' : 'volume', size: 26, iconSize: 15, title: L(s, 'Mute', '静音'), act: 'toggle-mute' })}${U.rangeHtml({ value: Math.round((s.muted ? 0 : s.volume) * 100), min: 0, max: 100, step: 1, act: 'volume-change', label: L(s, 'Volume', '音量') })}</div>`
          : iconBtn({ icon: s.muted ? 'volumeMute' : 'volume', size: 28, iconSize: 16, title: L(s, 'Volume', '音量'), act: 'toggle-volume-popup' })}
        ${iconBtn({ icon: 'timer', size: 28, iconSize: 16, color: s.sleep.active ? 'var(--accent)' : 'var(--muted)', title: L(s, 'Sleep timer', '睡眠定时'), act: 'open-sleep-modal' })}
        ${iconBtn({ icon: 'miniPlayer', size: 28, iconSize: 16, color: s.miniPlayerSetting ? 'var(--accent)' : 'var(--muted)', title: L(s, 'Mini player', '迷你播放器'), act: 'open-companion-route', data: { val: 'mini-player' } })}
        ${iconBtn({ icon: 'desktopLyrics', size: 28, iconSize: 16, color: s.desktopLyrics ? 'var(--accent)' : 'var(--muted)', title: L(s, 'Desktop lyrics', '桌面歌词'), act: 'toggle-desktop-lyrics' })}
        <div class="pc-queue-badge-wrap">
          ${iconBtn({ icon: 'queue', size: 28, iconSize: 16, color: s.queueDrawer ? 'var(--accent)' : 'var(--muted)', title: L(s, 'Queue', '队列'), act: 'toggle-queue-drawer' })}
          ${s.queueIds.length ? `<span class="pc-badge-dot">${s.queueIds.length}</span>` : ''}
        </div>
      </div>
    </div>`;
  }

  function pageHeader(s, title, sub, actionsHtml) {
    return `<div class="pc-page-head">
      <div style="min-width:0"><div class="pc-page-title">${esc(title)}</div>${sub ? `<div class="pc-page-sub">${esc(sub)}</div>` : ''}</div>
      ${actionsHtml ? `<div class="pc-page-actions">${actionsHtml}</div>` : ''}
    </div>`;
  }

  function sortButtonHtml(s, favorites = false) {
    const { sort, desc } = Store.activeSort(favorites);
    const label = D.sortLabel(sort, s.lang, favorites);
    return `<button type="button" class="pc-sort-btn" data-act="pc-open-sort-menu" aria-label="${esc(L(s, 'Sort', '排序'))}"><span>${esc(label)} ${desc ? '↓' : '↑'}</span>${icon('chevronDown', { px: 13, color: 'var(--muted)' })}</button>`;
  }

  function azRailHtml(s, list, sort) {
    if (!D.sortHasIndex(sort)) return '';
    const letters = [...new Set(list.map((t) => D.indexChar(t, sort)).filter(Boolean))];
    if (letters.length < 3) return '';
    return `<div class="pc-az-rail">${letters.map((l) => `<button type="button" class="${s.azActive === l ? 'active' : ''}" data-act="az-jump" data-val="${esc(l)}">${esc(l)}</button>`).join('')}</div>`;
  }

  function songTableBlock(s, list, opts = {}) {
    const sort = opts.sortOverride || Store.activeSort(!!opts.favorites).sort;
    const showAlbum = opts.showAlbum !== false;
    const showPlays = !!opts.showPlays;
    const listIds = list.map((t) => t.id).join(',');
    const showAlbCss = showAlbum && window.innerWidth > 780;

    const head = `<div class="pc-table-head" role="row">
      <span class="pc-th-check"></span><span class="pc-th-cover"></span><span class="pc-th-fav"></span>
      <div class="pc-srow-text">${esc(L(s, 'TITLE', '标题'))}</div>
      ${showAlbCss ? `<div class="pc-srow-album">${esc(L(s, 'ALBUM', '专辑'))}</div>` : ''}
      ${showPlays ? `<div class="pc-srow-plays">${esc(L(s, 'PLAYS', '播放'))}</div>` : ''}
      <div class="pc-srow-dur">${esc(L(s, 'TIME', '时长'))}</div>
      <div class="pc-srow-tail"></div>
    </div>`;

    const rows = list.map((t, i) => {
      let r = U.songRowPC({
        song: t, current: t.id === s.currentId, selected: s.selected.includes(t.id),
        selectionMode: s.selectionMode, showAlbum: showAlbCss, showPlays, lang: s.lang,
        index: i, listIds, ctx: opts.ctx || 'library', ctxId: opts.ctxId || '',
        inQueue: !!opts.inQueue, queueId: opts.queueId || '', reorder: !!opts.reorder, reorderKind: opts.reorderKind,
        totalCount: list.length, accent: s.accent,
      });
      if (opts.reorder && opts.containerId != null) {
        r = r.replace(/data-act="move-item-up"/g, `data-act="move-item-up" data-pid="${opts.containerId}" data-qid="${opts.containerId}"`);
        r = r.replace(/data-act="move-item-down"/g, `data-act="move-item-down" data-pid="${opts.containerId}" data-qid="${opts.containerId}"`);
      }
      const ini = D.indexChar(t, sort);
      if (ini) r = r.replace('<div class="pc-srow-text">', `<div class="pc-srow-text" data-initial="${esc(ini)}">`);
      return r;
    }).join('');

    return `<div class="pc-table-wrap">
      ${azRailHtml(s, list, sort)}
      ${head}
      <div class="pc-rows-host" data-scroll-id="${esc(opts.scrollId || 'pc-rows')}">${rows || U.emptyState({ icon: 'music', title: L(s, 'Nothing here yet', '这里还没有歌曲'), body: L(s, 'Add a music folder in Settings, then rescan.', '在设置中添加音乐文件夹，然后重新扫描。') })}</div>
    </div>`;
  }

  function songListPageHtml(s, opts) {
    const sortInfo = Store.activeSort(!!opts.favorites);
    const list = opts.preSorted || Store.sortedTracks(opts.tracks, !!opts.favorites);
    const totalSec = list.reduce((a, t) => a + t.duration, 0);
    const listIds = list.map((t) => t.id).join(',');
    const actions = `${sortButtonHtml(s, !!opts.favorites)}${btn(L(s, 'Shuffle', '随机'), 'ghost', 'shuffle-context', { icon: 'shuffle', data: { list: listIds }, disabled: !list.length })}${btn(L(s, 'Play all', '全部播放'), 'primary', 'play-context-all', { icon: 'play', filled: true, data: { list: listIds }, disabled: !list.length })}`;
    const sub = opts.sub != null ? opts.sub : `${s.lang === 'zh' ? `${list.length} 首` : (list.length === 1 ? '1 track' : `${list.length} tracks`)}  ·  ${fmtTotal(totalSec, s.lang)}`;

    const below = `<div class="row-between" style="padding:2px 2px 8px;font-size:11.5px">
      <button type="button" class="btn btn-text btn-sm" style="color:var(--muted);padding-left:2px" data-act="pc-select-all-visible" data-list="${listIds}">${esc(L(s, 'Select all', '全选'))}</button>
      <button type="button" class="btn btn-text btn-sm ${s.selectionMode ? 'accent' : ''}" style="color:${s.selectionMode ? 'var(--accent)' : 'var(--muted)'}" data-act="toggle-selection-mode">${esc(s.selectionMode ? L(s, 'Done', '完成') : L(s, 'Selection mode', '多选'))}</button>
    </div>`;

    const body = !list.length
      ? U.emptyState({ icon: opts.emptyIcon || 'heart', title: opts.emptyTitle || L(s, 'Nothing here yet', '这里还没有歌曲'), body: opts.emptyBody || L(s, 'Add a music folder in Settings, then rescan.', '在设置中添加音乐文件夹，然后重新扫描。') })
      : below + songTableBlock(s, list, { favorites: opts.favorites, showPlays: opts.showPlays, showAlbum: opts.showAlbum, ctx: opts.ctx || 'library', scrollId: opts.scrollId || 'songs-table' });

    return pageHeader(s, opts.title, sub, actions) + body;
  }

  function homeChipsHtml(s, active) {
    return `<div class="pc-home-chips">
      <button type="button" class="chip ${active === 'folders' ? 'selected' : ''}" data-act="pc-nav" data-route="folders">${esc(L(s, 'Folders', '文件夹'))}</button>
      <button type="button" class="chip ${active === 'playlists' ? 'selected' : ''}" data-act="pc-nav" data-route="playlists">${esc(L(s, 'Playlists', '歌单'))}</button>
    </div>`;
  }

  function foldersPageHtml(s) {
    const sub = L(s, 'Music, exactly where you put it.', '按文件夹浏览，音乐在哪里，这里就在哪里。');
    const fp = s.folderPath || '';
    const folderTracks = fp ? Store.tracksInFolder(fp) : Store.visibleTracks();
    const listIds = folderTracks.map((t) => t.id).join(',');
    const actions = `${btn(L(s, 'Add folder', '添加文件夹'), 'ghost', 'pc-add-folder-demo', { icon: 'add' })}${btn(L(s, 'Shuffle', '随机'), 'ghost', 'shuffle-context', { icon: 'shuffle', data: { list: listIds } })}${btn(L(s, 'Play all', '全部播放'), 'primary', 'play-context-all', { icon: 'play', data: { list: listIds }, filled: true })}`;

    const tree = Store.getFolderTree();
    const node = tree.nodes.get(fp) || tree.root;
    const childPaths = fp ? node.children : tree.root.children;
    const folderCards = childPaths.map((cp) => {
      const n = tree.nodes.get(cp);
      const songs = Store.tracksInFolder(cp);
      const first = songs[0];
      const cov = first ? U.coverHtml(first, { size: 44, radius: 7, mode: 'pc' }) : icon('folder', { px: 24 });
      return `<button type="button" class="pc-folder-card" data-act="pc-open-folder" data-path="${esc(cp)}">
        <div style="position:relative;flex:none">${cov}</div>
        <div class="grow" style="min-width:0"><div class="pc-folder-name">${esc(n.name)}</div><div class="pc-folder-sub">${esc(D.tracksLabel(n.totalCount, s.lang))} · ${esc(fmtTotal(n.totalDur, s.lang))}</div></div>
        ${icon('chevronRight', { px: 14, color: 'var(--faint)' })}
      </button>`;
    }).join('');

    const crumbParts = fp ? fp.split('/') : [];
    const crumb = `<div class="pc-breadcrumb">${icon('home', { px: 13 })}<button type="button" data-act="pc-open-folder" data-path="">${esc(L(s, 'Library', '曲库'))}</button><span class="faint">/</span><button type="button" class="${!fp ? 'cur' : ''}" data-act="pc-open-folder" data-path="">${esc(fp ? fp.split('/')[0] : 'music')}</button>${crumbParts.slice(1).map((part, i) => { const p = crumbParts.slice(0, i + 2).join('/'); return `<span class="faint">/</span><button type="button" class="${i === crumbParts.length - 2 ? 'cur' : ''}" data-act="pc-open-folder" data-path="${esc(p)}">${esc(part)}</button>`; }).join('')}</div>`;

    const inner = fp ? folderTracks.filter((t) => t.folder.replace(/\\/g, '/') === fp) : folderTracks;
    const subList = inner.length ? inner : folderTracks;
    const sort = Store.activeSort(false).sort;
    const sorted = Store.sortedTracks(subList, false);

    const folderSec = `<div class="pc-section-head"><span>${esc(L(s, 'Folders', '文件夹'))}</span></div>` +
      (childPaths.length ? `<div class="pc-folder-grid">${folderCards}</div>` : `<div class="muted b12" style="padding:8px 0 12px">${esc(L(s, 'No subfolders here', '此目录下没有子文件夹'))}</div>`);

    const tracksSec = `<div class="pc-section-head"><span>${esc(fp ? L(s, 'Tracks in this folder', '此文件夹中的歌曲') : L(s, 'All tracks here', '此文件夹中的全部歌曲'))}</span><span>${sortButtonHtml(s)}</span></div>` +
      (sorted.length ? songTableBlock(s, sorted, { ctx: 'folder', scrollId: 'folder-tracks' }) : U.emptyState({ icon: 'folder', title: L(s, 'No audio files here', '这里没有音频文件'), body: L(s, 'Try another folder or rescan.', '试试其他文件夹或重新扫描。') }));

    return pageHeader(s, L(s, 'Folders', '文件夹'), sub, actions) + homeChipsHtml(s, 'folders') + crumb + folderSec + tracksSec;
  }

  function playlistsPageHtml(s) {
    const sub = L(s, 'Hand-built sets that stay on this device.', '保存在本机的自定义歌单。');
    const actions = `${btn(L(s, 'Import M3U', '导入 M3U'), 'ghost', 'import-m3u-demo', { icon: 'upload' })}${btn(L(s, 'New playlist', '新建歌单'), 'primary', 'open-new-playlist', { icon: 'add' })}`;
    const cards = s.playlists.map((p) => {
      const trs = p.songs.slice(0, 4).map((id) => Store.track(id)).filter(Boolean);
      let mosaic = '';
      if (trs.length) {
        mosaic = `<div class="pc-mosaic">${[0, 1, 2, 3].map((i) => {
          const t = trs[i % trs.length] || trs[0];
          const pair = [t.cover?.tint || '#7a6', t.cover?.base || '#234'];
          return `<div class="mcell" style="background:linear-gradient(135deg, ${pair[0]}, ${pair[1]})"></div>`;
        }).join('')}</div>`;
      } else mosaic = `<div class="pc-mosaic" style="display:flex;align-items:center;justify-content:center;color:var(--accent)">${icon('playlists', { px: 24 })}</div>`;
      return `<button type="button" class="pc-pl-card" data-act="open-playlist-detail-pc" data-id="${p.id}">${mosaic}<div class="grow" style="min-width:0;text-align:left"><div class="ellip" style="font-size:13.5px;font-weight:600">${esc(p.name)}</div><div class="muted" style="font-size:11.5px;margin-top:4px">${esc(D.tracksLabel(p.songs.length, s.lang))}</div></div></button>`;
    }).join('');
    return pageHeader(s, L(s, 'Playlists', '歌单'), sub, actions) + homeChipsHtml(s, 'playlists') +
      (!s.playlists.length ? U.emptyState({ icon: 'playlists', title: L(s, 'No playlists yet', '还没有歌单'), body: L(s, 'Make one for a mood, a trip, or a favourite set.', '按心情或场景创建一个歌单。'), action: btn(L(s, 'New playlist', '新建歌单'), 'primary', 'open-new-playlist') })
        : `<div class="pc-playlist-grid">${cards}</div>`);
  }

  function albumsPageHtml(s) {
    const albums = Store.getAlbums();
    const sub = `${albums.length}  ·  ${L(s, 'Covers are drawn locally', '封面由本机生成')}`;
    const grid = albums.map((a) => `<div class="pc-album-card" data-act="open-album-pc" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}" role="button" tabindex="0">
      ${U.coverHtml(a.name, { size: 180, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}
      <div class="pc-album-name">${esc(a.name)}</div>
      <div class="pc-album-sub">${esc(a.artist)} · ${esc(D.tracksLabel(a.songs.length, s.lang))}</div>
    </div>`).join('');
    return pageHeader(s, L(s, 'Albums', '专辑'), sub, btn(L(s, 'Shuffle', '随机'), 'ghost', 'shuffle-context', { icon: 'shuffle', data: { list: Store.visibleTracks().map((t) => t.id).join(',') } })) +
      (!albums.length ? U.emptyState({ icon: 'disc', title: L(s, 'No albums yet', '还没有专辑'), body: L(s, 'Scan a folder with tagged music.', '扫描带标签的音乐文件夹。') }) : `<div class="pc-album-grid">${grid}</div>`);
  }

  function artistsPageHtml(s) {
    const artists = Store.getArtists();
    const sub = `${artists.length}  ·  ${L(s, 'Everything grouped by performer', '按表演者归类')}`;
    const rows = artists.map((a) => `<div class="pc-artist-row" data-act="open-artist-pc" data-name="${esc(a.name)}" role="button" tabindex="0">
      <div class="pc-artist-avatar" style="background:${mix('var(--accent)' === '#000' ? '#333' : '#7A5C48', '#1B1816', 0.4)};color:var(--accent)">${esc(Array.from(a.name)[0] || 'A')}</div>
      <div class="grow" style="min-width:0"><div style="font-size:13px;font-weight:500">${esc(a.name)}</div><div class="muted" style="font-size:11px;margin-top:2px">${esc(L(s, `${a.albumCount} album${a.albumCount === 1 ? '' : 's'} · ${a.songs.length} tracks`, `${a.albumCount} 张专辑 · ${a.songs.length} 首`))}</div></div>
      ${icon('chevronRight', { px: 15, color: 'var(--faint)' })}
    </div>`).join('');
    return pageHeader(s, L(s, 'Artists', '艺术家'), sub, '') + (!artists.length ? U.emptyState({ icon: 'music', title: L(s, 'No artists yet', '还没有艺术家'), body: L(s, 'Your artists appear after a scan.', '扫描后会显示艺术家。') }) : `<div>${rows}</div>`);
  }

  function queuesPageHtml(s) {
    const rows = s.namedQueues.map((q, idx) => {
      const isCur = String(q.id) === String(s.activeQueueId);
      const first = q.songs[0] ? Store.track(q.songs[0]) : null;
      return `<div class="pc-qrow" data-act="open-queue-detail-pc" data-id="${q.id}">
        ${first ? U.coverHtml(first, { size: 46, radius: 8, mode: 'pc' }) : `<div class="cover" style="width:46px;height:46px;border-radius:8px;display:flex;align-items:center;justify-content:center">${icon('queue', { px: 22 })}</div>`}
        <div class="grow" style="min-width:0">
          <div class="ellip" style="font-size:13.5px;font-weight:600">${esc(q.name)}</div>
          <div class="muted" style="font-size:11px;margin-top:3px">${esc(D.tracksLabel(q.songs.length, s.lang))} · ${esc(s.rememberQueuePositions ? (L(s, 'resume', '续播') + ' ' + fmtDur(q.positionSec || 0)) : (first ? first.artist : ''))}</div>
        </div>
        <span class="muted" style="font-size:11px">${esc(isCur ? L(s, 'Active', '当前') : L(s, 'Saved', '已保存'))}</span>
        ${btn(L(s, 'Resume', '继续'), 'tonal', 'play-named-queue', { sm: true, data: { qid: q.id } })}
        ${iconBtn({ icon: 'more', size: 28, title: L(s, 'More', '更多'), act: 'pc-queue-more', data: { id: q.id } })}
      </div>`;
    }).join('');
    const sub = `${s.namedQueues.length} / 20  ·  ${L(s, 'Each queue remembers its own place', '每个队列记住自己的播放位置')}`;
    return pageHeader(s, L(s, 'Queues', '队列'), sub, btn(L(s, 'New queue', '新建队列'), 'primary', 'open-new-queue', { icon: 'add' })) +
      (!s.namedQueues.length ? U.emptyState({ icon: 'queue', title: L(s, 'No queues yet', '还没有队列'), body: L(s, 'Play an album, folder or playlist to start one.', '播放专辑、文件夹或歌单即可创建。') }) : `<div class="pc-list-card">${rows}</div>`);
  }

  function leaderboardPageHtml(s) {
    const vis = Store.visibleTracks().filter((t) => t.playCount > 0).sort((a, b) => b.playCount - a.playCount);
    const st = listenStatsPC();
    const unit = s.statsUnit || 'auto';
    const mode = s.statsRangeTab || 'all';
    const bigSec = mode === 'today' ? st.today : mode === 'week' ? st.week : st.all;
    const unitChip = (u, l) => `<button type="button" class="chip ${unit === u ? 'selected' : ''}" style="height:24px;padding:0 9px;font-size:10.5px" data-act="set-stats-unit-val" data-val="${u}">${esc(l)}</button>`;
    const rangeTab = (id, l) => `<button type="button" class="chip ${mode === id ? 'selected' : ''}" style="height:24px;padding:0 10px;font-size:11px" data-act="set-stats-range" data-val="${id}">${esc(l)}</button>`;

    const card = `<div class="pc-stats-card">
      <div class="row-between wrap" style="margin-bottom:8px">
        <div class="row gap6">${rangeTab('all', L(s, 'All time', '累计'))}${rangeTab('today', L(s, 'Today', '今日'))}${rangeTab('week', L(s, 'This week', '本周'))}</div>
        <div class="row gap4">${unitChip('auto', L(s, 'Auto', '自动'))}${unitChip('minutes', L(s, 'Minutes', '分钟'))}${unitChip('hours', L(s, 'Hours', '小时'))}</div>
      </div>
      <div class="pc-stats-eyebrow">${esc(L(s, 'LISTENING TIME', '听歌时长'))}</div>
      <div class="row wrap gap24" style="align-items:flex-end;gap:36px">
        <div><div class="muted b11" style="margin-bottom:2px">${esc(mode === 'today' ? L(s, 'Today', '今日') : mode === 'week' ? L(s, 'This week', '本周') : L(s, 'All time', '累计'))}</div><div class="pc-stats-big">${esc(fmtStatPC(bigSec, unit, s.lang))}</div></div>
        <div><div class="muted b11" style="margin-bottom:2px">${esc(L(s, 'Today', '今日'))}</div><div class="pc-stats-sub">${esc(fmtStatPC(st.today, unit, s.lang))}</div></div>
        <div><div class="muted b11" style="margin-bottom:2px">${esc(L(s, 'This week', '本周'))}</div><div class="pc-stats-sub">${esc(fmtStatPC(st.week, unit, s.lang))}</div></div>
      </div>
    </div>`;
    return pageHeader(s, L(s, 'Leaderboard', '排行榜'), `${vis.length} 首 · ${L(s, 'Ranked by how many times you played each song.', '按歌曲播放次数排名。')}`, btn(L(s, 'Export CSV', '导出 CSV'), 'ghost', 'export-csv-toast', { icon: 'download' })) +
      card + songTableBlock(s, Store.sortedTracks(vis, false, { sort: 'plays', desc: true }), { showPlays: true, sortOverride: 'plays', ctx: 'leaderboard', scrollId: 'lb-table' });
  }

  function historyPageHtml(s) {
    const list = s.historyKeys.map((id) => Store.track(id)).filter(Boolean);
    const sub = `${s.lang === 'zh' ? `${list.length} 首` : `${list.length} tracks`}  ·  ${L(s, 'A local record of what you played.', '仅保存在本机的播放记录。')}`;
    return pageHeader(s, L(s, 'History', '播放历史'), sub, btn(L(s, 'Clear history', '清除历史'), 'ghost', 'clear-history-prompt', { icon: 'trash', disabled: !list.length })) +
      (list.length ? songTableBlock(s, list, { ctx: 'history', scrollId: 'hist-table' }) : U.emptyState({ icon: 'history', title: L(s, 'Not enough listening yet', '还没有足够的播放记录'), body: L(s, 'Play a few songs and come back.', '播放几首歌后再来看看。') }));
  }

  function bookmarksPageHtml(s) {
    const entries = [];
    s.tracks.forEach((t) => (t.bookmarks || []).forEach((b) => entries.push({ t, b })));
    entries.sort((a, b) => b.b.created - a.b.created);
    const rows = entries.map(({ t, b }) => `<div class="pc-qrow" data-act="jump-bookmark" data-pos="${b.position}" style="min-height:56px">
      <div style="width:32px;height:32px;border-radius:7px;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;flex:none">${icon('bookmark', { px: 16 })}</div>
      <div class="grow" style="min-width:0"><div class="ellip" style="font-size:12.5px;font-weight:600">${esc(t.title)} <span class="muted" style="font-weight:400">— ${esc(t.artist)}</span></div><div class="muted" style="font-size:11px;margin-top:3px">${fmtDur(b.position)}  ·  ${esc(b.note || L(s, 'No note', '无笔记'))}</div></div>
      <span class="muted" style="font-size:11px">${esc(D.whenLabel(b.created, s.lang))}</span>
      ${iconBtn({ icon: 'play', size: 28, iconSize: 14, title: L(s, 'Play', '播放'), act: 'jump-bookmark', data: { pos: b.position, key: t.id } })}
    </div>`).join('');
    return pageHeader(s, L(s, 'Bookmarks & notes', '书签与笔记'), s.lang === 'zh' ? `${entries.length} 个书签` : `${entries.length} saved moments`, '') +
      (entries.length ? `<div class="pc-list-card">${rows}</div>` : U.emptyState({ icon: 'bookmark', title: L(s, 'No bookmarks yet', '还没有书签'), body: L(s, 'Use the ··· menu on a song to leave a note at a moment.', '在歌曲的 ··· 菜单里记录一段笔记。') }));
  }

  function equalizerPageHtml(s) {
    return pageHeader(s, L(s, 'Equalizer', '均衡器'), '', '') +
      `<div class="pc-eq-card">${U.eqPanel({ lang: s.lang, eq: s.eq, android: false, r1: false, rawAccent: getComputedStyle(document.documentElement).getPropertyValue('--accent').trim() || '#EAA574' })}</div>`;
  }

  // ---- Details ----
  function detailCrumb(s, label, backRoute) {
    return `<div class="pc-detail-crumb">${iconBtn({ icon: 'chevronLeft', size: 28, iconSize: 15, title: L(s, 'Back', '返回'), act: 'back' })}<span>${esc(label)}</span></div>`;
  }

  function albumDetailHtml(s) {
    const name = s.navParams.albumName || s.navParams.detailName || '夜航西飞';
    const songs = s.tracks.filter((t) => t.album === name);
    if (!songs.length) return detailCrumb(s, L(s, 'Album', '专辑')) + U.emptyState({ icon: 'disc', title: L(s, 'Album not found', '找不到专辑'), body: L(s, 'The library changed.', '曲库已变化。') });
    const ids = songs.map((t) => t.id).join(',');
    const dur = songs.reduce((a, t) => a + t.duration, 0);
    const hero = `<div class="pc-detail-hero">
      ${U.coverHtml(songs[0], { size: 180, radius: 14, mode: 'pc' })}
      <div style="min-width:0">
        <div class="pc-detail-hero-meta">${esc(L(s, 'ALBUM', '专辑'))}</div>
        <div class="pc-detail-hero-title">${esc(name)}</div>
        <div class="pc-detail-hero-sub">${esc(songs[0].artist)}  ·  ${esc(D.tracksLabel(songs.length, s.lang))}  ·  ${esc(fmtDur(dur))}</div>
        <div class="row gap8 wrap">
          ${btn(L(s, 'Play album', '播放专辑'), 'primary', 'play-context-all', { icon: 'play', data: { list: ids } })}
          ${btn(L(s, 'Shuffle', '随机'), 'ghost', 'shuffle-context', { icon: 'shuffle', data: { list: ids } })}
          ${btn(L(s, 'Queue', '队列'), 'ghost', 'sel-add-queue', { icon: 'queue', data: {} }).replace('data-act="sel-add-queue"', `data-act="pc-add-ids-queue" data-keys="${ids}"`)}
        </div>
      </div>
    </div>`;
    return detailCrumb(s, L(s, 'Album', '专辑')) + hero + songTableBlock(s, songs, { ctx: 'album', scrollId: 'album-detail-rows' });
  }

  function artistDetailHtml(s) {
    const name = s.navParams.artistName || s.navParams.detailName || '林岚';
    const songs = s.tracks.filter((t) => t.artist === name);
    if (!songs.length) return detailCrumb(s, L(s, 'Artist', '艺术家')) + U.emptyState({ icon: 'music', title: L(s, 'Artist not found', '找不到艺术家') });
    const albums = Store.getAlbums(songs);
    const ids = songs.map((t) => t.id).join(',');
    const top = `<div class="row-between wrap" style="margin-bottom:18px">
      <div class="row gap14" style="gap:14px">
        <div class="pc-artist-avatar" style="width:76px;height:76px;font-size:30px;color:var(--accent)">${esc(Array.from(name)[0])}</div>
        <div><div class="muted b11">${esc(L(s, 'ARTIST', '艺术家'))}</div><div class="pc-detail-hero-title" style="font-size:26px">${esc(name)}</div><div class="pc-detail-hero-sub" style="margin:4px 0 0">${esc(L(s, `${albums.length} albums · ${songs.length} songs`, `${albums.length} 张专辑 · ${songs.length} 首`))}</div></div>
      </div>
      ${btn(L(s, 'Play artist', '播放艺术家'), 'primary', 'play-context-all', { icon: 'play', data: { list: ids } })}
    </div>`;
    const albSec = `<div class="pc-section-head"><span>${esc(L(s, 'Albums', '专辑'))}</span></div>
      <div class="pc-album-grid" style="grid-template-columns:repeat(auto-fill,minmax(150px,1fr));max-width:760px;margin-bottom:20px">${albums.map((a) => `<div class="pc-album-card" data-act="open-album-pc" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">
        ${U.coverHtml(a.name, { size: 150, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}
        <div class="pc-album-name">${esc(a.name)}</div><div class="pc-album-sub">${esc(D.tracksLabel(a.songs.length, s.lang))}</div></div>`).join('')}</div>`;
    return detailCrumb(s, L(s, 'Artists', '艺术家')) + top + albSec + `<div class="pc-section-head"><span>${esc(L(s, 'Songs', '歌曲'))}</span></div>` + songTableBlock(s, songs, { ctx: 'artist', scrollId: 'artist-songs' });
  }

  function playlistDetailHtml(s) {
    const p = Store.findPlaylist(s.navParams.detailId || 101) || s.playlists[0];
    if (!p) return detailCrumb(s, L(s, 'Playlist', '歌单')) + U.emptyState({ icon: 'playlists', title: L(s, 'Playlist not found', '歌单不存在') });
    const songs = p.songs.map((id) => Store.track(id)).filter(Boolean);
    const dur = songs.reduce((a, t) => a + t.duration, 0);
    const ids = songs.map((t) => t.id).join(',');
    const meta = `${s.lang === 'zh' ? `${songs.length} 首` : tracksLabel(songs.length, 'en')}  ·  ${fmtDur(dur)}${p.missing.length ? `  ·  <span class="danger">${p.missing.length} ${esc(L(s, 'missing', '首失效'))}</span>` : ''}`;

    const hero = `<div class="pc-detail-hero" style="align-items:flex-start">
      ${U.coverHtml(songs[0] || 'playlist', { size: 180, radius: 14, mode: 'pc' })}
      <div style="min-width:0">
        <div class="pc-detail-hero-meta">${esc(L(s, 'PLAYLIST', '歌单'))}</div>
        <div class="pc-detail-hero-title">${esc(p.name)}</div>
        <div class="pc-detail-hero-sub">${meta}</div>
        <div class="row gap6 wrap">
          ${btn(L(s, 'Play', '播放'), 'primary', 'play-context-all', { icon: 'play', data: { list: ids }, disabled: !songs.length })}
          ${btn(L(s, 'Add songs', '添加歌曲'), 'ghost', 'open-add-songs', { icon: 'add', data: { pid: p.id } })}
          ${p.missing.length ? btn(L(s, 'Locate missing', '定位失效文件'), 'ghost', 'open-missing', { icon: 'locate' }) : ''}
          ${btn(L(s, 'Export M3U', '导出 M3U'), 'ghost', 'export-m3u-toast', { icon: 'download' })}
          ${iconBtn({ icon: 'edit', size: 30, title: L(s, 'Rename', '重命名'), act: 'open-rename-playlist', data: { id: p.id } })}
          ${iconBtn({ icon: 'trash', size: 30, title: L(s, 'Delete', '删除'), act: 'delete-playlist-confirm', data: { id: p.id } })}
        </div>
      </div>
    </div>`;
    const body = !songs.length
      ? U.emptyState({ icon: 'playlists', title: L(s, 'This playlist is empty', '这个歌单是空的'), body: L(s, 'Use Add songs above to build this playlist.', '点击上方「添加歌曲」把歌曲加入这个歌单。'), action: btn(L(s, 'Add songs', '添加歌曲'), 'primary', 'open-add-songs', { data: { pid: p.id } }) })
      : songTableBlock(s, songs, { ctx: 'playlist', ctxId: String(p.id), scrollId: 'pl-detail-pc' });
    return detailCrumb(s, L(s, 'Playlists', '歌单')) + hero + body;
  }

  function queueDetailHtml(s) {
    const q = Store.findQueue(s.navParams.detailId || s.activeQueueId) || s.namedQueues[0];
    if (!q) return detailCrumb(s, L(s, 'Queues', '队列')) + U.emptyState({ icon: 'queue', title: L(s, 'Queue not found', '队列不存在') });
    const idx = s.namedQueues.indexOf(q);
    const songs = q.songs.map((id) => Store.track(id)).filter(Boolean);
    const ids = songs.map((t) => t.id).join(',');
    const isCur = String(q.id) === String(s.activeQueueId);
    const actions = `${iconBtn({ icon: 'edit', size: 30, title: L(s, 'Rename queue', '重命名队列'), act: 'open-rename-queue', data: { id: q.id, qid: q.id } })}${btn(L(s, 'Load a playlist', '装载歌单'), 'ghost', 'load-playlist-into-queue-prompt', { icon: 'playlists', data: { qid: q.id } })}${btn(L(s, 'Export M3U', '导出 M3U'), 'ghost', 'export-m3u-toast', { icon: 'download' })}${btn(isCur ? L(s, 'Resume', '继续播放') : L(s, 'Play', '播放'), 'primary', 'play-named-queue', { icon: 'play', data: { qid: q.id } })}`;
    return `<div class="pc-detail-crumb">${iconBtn({ icon: 'chevronLeft', size: 28, iconSize: 15, act: 'back', title: '返回' })}<span>${esc(L(s, 'Queue', '队列'))} ${idx + 1} / ${s.namedQueues.length}</span></div>
      <div class="pc-page-head" style="margin-bottom:6px">
        <div><div class="pc-page-title">${esc(q.name)}</div><div class="pc-page-sub">${esc(D.tracksLabel(songs.length, s.lang))}  ·  ${esc(isCur ? L(s, 'Currently selected', '当前选中') : L(s, 'Saved for later', '稍后播放'))}${s.reorderMode ? ' · ' + L(s, 'Reordering', '排序中') : ''}</div></div>
        <div class="pc-page-actions">${actions}${btn(s.reorderMode ? L(s, 'Done', '完成') : L(s, 'Reorder', '排序'), 'text', 'toggle-reorder')}</div>
      </div>
      ${s.reorderMode ? `<div class="muted b11" style="margin-bottom:6px">${esc(L(s, 'Use arrows to reorder. Changes save immediately.', '使用箭头调整顺序，修改会立即保存。'))}</div>` : ''}` +
      (!songs.length ? U.emptyState({ icon: 'queue', title: L(s, 'This queue is empty', '这个队列是空的'), body: L(s, 'Tap the queue icon on any song row to add a track.', '在任意歌曲行点队列图标即可加入。') })
        : songTableBlock(s, songs, { ctx: 'queue-detail', ctxId: String(q.id), inQueue: true, queueId: q.id, reorder: s.reorderMode, reorderKind: 'queue-detail', scrollId: 'q-detail-pc' }));
  }

  // ---- Settings (6 tabs exact PC items) ----
  function pcSettingRow(label, controlHtml, sub) {
    return `<div class="pc-set-row"><div class="grow" style="min-width:0"><div>${esc(label)}</div>${sub ? `<div class="sr-sub">${esc(sub)}</div>` : ''}</div><div class="row gap6 wrap" style="justify-content:flex-end">${controlHtml}</div></div>`;
  }

  function pcSettingsHtml(s) {
    const tabs = [['General', '通用', 'General'], ['Library', '曲库', 'Library'], ['Lyrics', '歌词', 'Lyrics'], ['Desktop', '桌面', 'Desktop'], ['Data', '数据', 'Data'], ['About', '关于', 'About']];
    const tabsHtml = `<div class="pc-settings-tabs">${tabs.map(([id, zh, en]) => `<button type="button" class="chip ${s.settingsTabPC === id ? 'selected' : ''}" data-act="pc-settings-tab" data-val="${id}">${esc(L(s, en, zh))}</button>`).join('')}</div>`;

    const tgl = (label, flag, extraSub) => pcSettingRow(label, U.switchHtml(!!s[flag], 'set-setting-flag', { flag }, label), extraSub);
    const setSeg = (labels, current, act) => U.seg(labels, current, act);

    let body = '';
    const tab = s.settingsTabPC || 'General';
    if (tab === 'General') {
      const packsHtml = `<div class="pc-theme-packs">${D.THEME_PACKS.map((p) => {
        const pal = D.pcPalette(p.id, 'dark', s.accent);
        return `<button type="button" class="pc-pack-card ${s.pack === p.id ? 'selected' : ''}" data-act="set-pack" data-val="${p.id}">
          <div class="swatch" style="background:${pal.bg};border-bottom:1px solid ${pal.border}"><span style="position:absolute;left:10px;top:10px;width:28px;height:8px;border-radius:3px;background:${pal.surfaceHi}"></span><span style="position:absolute;left:10px;top:21px;width:44px;height:5px;border-radius:3px;background:${pal.surface}"></span><i style="background:${pal.accent}"></i></div>
          <div class="pk-name ellip">${esc(D.packLabel(p.id, s.lang))}</div>
        </button>`;
      }).join('')}</div>`;

      const modeLabels = [['light', 'Light', '浅色'], ['dark', 'Dark', '深色'], ['black', 'Black', '纯黑'], ['day_night', 'Day/Night', '昼夜'], ['system', 'System', '跟随系统']].map(([v, en, zh]) => ({ value: v, label: L(s, en, zh) }));

      let appInner = packsHtml;
      if (s.pack === 'classic') {
        appInner += `<div style="margin-bottom:8px">${U.seg(modeLabels, s.theme, 'set-theme-mode')}</div>`;
        const accOrder = ['ember', 'sage', 'rose', 'cobalt', 'gold'];
        const accDots = accOrder.map((a) => {
          const col = D.PC_ACCENTS[s.theme === 'light' ? 'light' : 'dark'][a];
          const on = s.accent === a;
          return `<button type="button" data-act="set-accent" data-val="${a}" title="${a}" aria-label="${a}" style="width:24px;height:24px;border-radius:50%;display:inline-flex;align-items:center;justify-content:center;border:1.5px solid ${on ? 'var(--text)' : 'transparent'}"><span style="width:13px;height:13px;border-radius:50%;background:${col}"></span></button>`;
        }).join('');
        appInner += pcSettingRow(L(s, 'Accent', '强调色'), accDots);
      } else if (s.pack === 'custom') {
        appInner += `<div class="row gap8 wrap" style="margin:6px 0 8px">
          <label class="btn btn-ghost btn-sm" style="cursor:pointer">${icon('image' in I.LINE ? 'image' : 'upload')}<span>${esc(L(s, 'Choose wallpaper', '选择壁纸'))}</span><input type="file" accept="image/*" class="sr-only" data-act="file-wallpaper"></label>
          ${s.customWallpaper ? btn(L(s, 'Clear', '清除'), 'ghost', 'clear-wallpaper', { sm: true }) + `<span class="muted b11">${esc(s.customWallpaperName || 'wallpaper.png')}</span>` : ''}
        </div>`;
      }
      appInner += pcSettingRow(L(s, 'Language', '语言'), U.seg([{ value: 'en', label: 'English' }, { value: 'zh', label: '中文' }], s.lang, 'set-lang'));

      const soundCard = `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Sound output', '声音输出'))}</div>
        ${pcSettingRow(L(s, 'Device', '输出设备'), `<select class="pc-field-input" style="width:220px;height:29px;font-size:11.5px" data-act="select-change" data-target="output-device"><option value="" ${!s.outputDevice ? 'selected' : ''}>${esc(L(s, `System default (${s.lang === 'zh' ? '扬声器' : 'Speakers'})`, '系统默认 (扬声器)'))}</option><option value="EDIFIER Halo Soundbar" ${s.outputDevice === 'EDIFIER Halo Soundbar' ? 'selected' : ''}>EDIFIER Halo Soundbar</option><option value="USB DAC" ${s.outputDevice === 'USB DAC' ? 'selected' : ''}>USB DAC</option></select>${btn(L(s, 'Test', '试听'), 'ghost', 'test-output-demo', { icon: 'volume', sm: true })}`)}
      </div>`;

      const pbCard = `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Playback', '播放'))}</div>
        ${tgl(L(s, 'Gapless playback', '无缝播放'), 'gapless')}
        ${pcSettingRow(L(s, 'Previous button', '上一首按钮'), U.seg([{ value: 'restart', label: L(s, 'Restart after 10s', '10 秒后重播') }, { value: 'always', label: L(s, 'Always previous', '总是上一首') }], s.previousAlways ? 'always' : 'restart', 'pc-previous-btn'))}
        ${pcSettingRow(L(s, 'Fade in on play', '播放时淡入'), `<span class="muted mono b11 js-setting-val-fadeInMs">${s.fadeInMs} ms</span>` + U.rangeHtml({ value: s.fadeInMs, min: 0, max: 5000, step: 100, act: 'pc-fade-slider', data: { key: 'fadeInMs' } }))}
        ${pcSettingRow(L(s, 'Fade out on pause', '暂停时淡出'), `<span class="muted mono b11 js-setting-val-fadeOutMs">${s.fadeOutMs} ms</span>` + U.rangeHtml({ value: s.fadeOutMs, min: 0, max: 5000, step: 100, act: 'pc-fade-slider', data: { key: 'fadeOutMs' } }))}
        ${pcSettingRow(L(s, 'Queue name conflict', '队列同名时'), U.seg([{ value: 'replace', label: L(s, 'Replace', '替换') }, { value: 'merge', label: L(s, 'Merge', '合并') }], s.queueConflict, 'set-queue-conflict'))}
        ${pcSettingRow(L(s, 'Play counts after', '计入播放的阈值'), [10, 30, 50, 90].map((v) => `<button type="button" class="chip ${s.minPlayPercent === v ? 'selected' : ''}" style="height:25px;padding:0 10px;font-size:11px" data-act="set-min-play-pct" data-val="${v}">${v}%</button>`).join(''))}
        ${tgl(L(s, 'Remember queue positions', '记住队列位置'), 'rememberQueuePositions')}
        ${tgl(L(s, 'Jump to the next queue', '跳转到下一个队列'), 'jumpQueues')}
      </div>`;

      const audioCard = `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Audio', '音频'))}</div>
        ${tgl(L(s, 'ReplayGain volume', 'ReplayGain 音量'), 'normalize')}
        ${tgl(L(s, 'Equalizer per device', '按设备保存均衡器'), 'eqPerDevice')}
        ${tgl(L(s, 'Audio visualizer', '音频可视化'), 'visualizer')}
      </div>`;

      body = `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Appearance', '外观'))}</div>${appInner}</div>` + soundCard + pbCard + audioCard;
    } else if (tab === 'Library') {
      const rootRows = s.libraryRoots.map((r) => `<div class="row-between" style="padding:6px 0;border-bottom:1px solid var(--border)">
        <div class="row gap8" style="min-width:0">${icon('folder', { px: 16, color: 'var(--muted)' })}<div style="min-width:0"><div class="b12">${esc(r.name)}</div><div class="faint mono ellip" style="font-size:9.5px;max-width:420px">${esc(r.path)}</div></div></div>
        ${iconBtn({ icon: 'trash', size: 26, color: 'var(--danger)', title: L(s, 'Remove folder', '移除文件夹'), act: 'pc-remove-root-prompt', data: { path: r.path } })}
      </div>`).join('');

      const exList = s.excluded.map((p) => `<div class="row-between" style="padding:4px 0;font-size:11px"><span class="mono muted ellip" style="max-width:480px">${esc(p)}</span>${iconBtn({ icon: 'close', size: 22, color: 'var(--danger)', act: 'pc-remove-rule', data: { path: p, kind: 'exclude' }, title: '移除' })}</div>`).join('');
      const inList = s.included.map((p) => `<div class="row-between" style="padding:4px 0;font-size:11px"><span class="mono muted ellip" style="max-width:480px">${esc(p)}</span>${iconBtn({ icon: 'close', size: 22, color: 'var(--danger)', act: 'pc-remove-rule', data: { path: p, kind: 'include' }, title: '移除' })}</div>`).join('');

      body = `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Library', '曲库'))}</div>
        ${rootRows}
        <div class="row gap8" style="margin:10px 0">${btn(L(s, 'Add folder', '添加文件夹'), 'ghost', 'pc-add-folder-demo', { icon: 'add', sm: true })}${btn(L(s, 'Rescan now', '立即重扫'), 'ghost', 'rescan-pc-demo', { icon: 'refresh', sm: true })}</div>
        ${pcSettingRow(L(s, 'Folder structure', '文件夹结构'), U.seg([{ value: 'hier', label: L(s, 'Hierarchical', '层级') }, { value: 'lin', label: L(s, 'Linear', '平铺') }], s.folderHierarchical ? 'hier' : 'lin', 'pc-folder-structure'))}
        ${tgl(L(s, 'Scan hidden folders', '扫描隐藏文件夹'), 'scanHidden')}
        ${tgl(L(s, 'Scan on start', '启动时扫描'), 'scanOnStart')}
        ${tgl(L(s, 'Scan only chosen folders', '仅扫描指定文件夹'), 'onlyScanChosen')}
        <div class="b12" style="margin-top:10px;font-weight:600">${esc(L(s, 'Excluded folders', '排除文件夹'))}</div>
        ${exList}${btn(L(s, 'Exclude a folder', '排除文件夹'), 'ghost', 'pc-add-exclude-demo', { icon: 'close', sm: true })}
        <div class="b12" style="margin-top:10px;font-weight:600">${esc(L(s, 'Included folders', '包含文件夹'))}</div>
        ${inList}${btn(L(s, 'Include a folder', '包含文件夹'), 'ghost', 'pc-add-include-demo', { icon: 'add', sm: true })}
        <div class="row-between wrap" style="margin-top:12px"><span class="${s.missingEntries.length ? 'danger' : 'muted'}" style="font-size:11.5px">${s.missingEntries.length} ${esc(L(s, 'missing file(s)', '个失效文件'))}</span>${btn(L(s, 'Review missing files', '查看失效文件'), 'ghost', 'open-missing', { icon: 'locate', sm: true })}</div>
        <div style="margin-top:6px">${btn(L(s, 'Find duplicate songs', '查找重复歌曲'), 'ghost', 'open-duplicates', { icon: 'search', sm: true })}</div>
        ${pcSettingRow(L(s, 'Skip files shorter than', '忽略短于'), `<input type="number" min="0" max="120" value="${s.minDurationSec}" class="pc-field-input mono" style="width:70px;height:28px;text-align:center" data-act="pc-min-dur-change"><span class="muted b11">s</span>`)}
      </div>`;
    } else if (tab === 'Lyrics') {
      const raw = s.rawBugs;
      const lblOnline = raw ? '????' : L(s, 'Online lyrics', '在线歌词');
      const lblFetch = raw ? '???????' : L(s, 'Fetch lyrics while playing', '播放时获取歌词');
      const lblPref = raw ? '?????' : L(s, 'Preferred source', '首选歌词源');
      const lblSimp = raw ? '???????' : L(s, 'Convert to Simplified Chinese', '转换为简体中文');
      const lblTr = raw ? '????' : L(s, 'Show translation', '显示翻译');
      const lblCacheUnit = raw ? '?????' : L(s, 'cached lookup(s)', '条缓存查询');
      const lblClearCache = raw ? '????' : L(s, 'Clear cache', '清理缓存');
      const provOpts = raw
        ? [['auto', '?????? ? QQ ? LRCLIB?'], ['netease', '?????'], ['qq', 'QQ??'], ['lrclib', 'LRCLIB']]
        : [['auto', L(s, 'Automatic (Netease → QQ → LRCLIB)', '自动（网易云 → QQ → LRCLIB）')], ['netease', L(s, 'Netease Cloud Music', '网易云音乐')], ['qq', L(s, 'QQ Music', 'QQ 音乐')], ['lrclib', 'LRCLIB']];
      const provLabel = (provOpts.find((o) => o[0] === s.lyricsProvider) || provOpts[0])[1];

      body = `<div class="pc-set-card">
        <div class="row-between" style="margin-bottom:6px"><div class="pc-set-card-title" style="margin-bottom:0">${esc(L(s, 'Lyrics', '歌词'))}</div>${btn(L(s, 'Restore defaults', '恢复默认'), 'ghost', 'lyrics-setting-reset', { icon: 'refresh', sm: true })}</div>
        ${pcSettingRow(L(s, 'Font size', '字号'), U.rangeHtml({ value: s.lyricsFontSize, min: 10, max: 24, step: 0.5, act: 'lyrics-setting-slider', data: { key: 'lyricsFontSize' } }) + `<span class="mono b11 js-setting-val-lyricsFontSize" style="width:48px;text-align:right">${Number(s.lyricsFontSize).toFixed(1)} px</span>`)}
        ${pcSettingRow(L(s, 'Opacity', '透明度'), U.rangeHtml({ value: s.lyricsOpacity, min: 30, max: 100, step: 1, act: 'lyrics-setting-slider', data: { key: 'lyricsOpacity' } }) + `<span class="mono b11 js-setting-val-lyricsOpacity" style="width:42px;text-align:right">${Math.round(s.lyricsOpacity)} %</span>`)}
        <div class="js-lyrics-setting-preview-main" style="font-size:${s.lyricsFontSize + 1.5}px;color:var(--accent);opacity:${s.lyricsOpacity / 100};line-height:1.5">${esc(L(s, 'Glass horizon, open wide', '玻璃地平线，向远处展开'))}</div>
        <div class="js-lyrics-setting-preview-sub" style="font-size:${s.lyricsFontSize}px;color:var(--text);opacity:${s.lyricsOpacity / 100};line-height:1.5">${esc(L(s, 'A steady pulse beneath the floor', '地板下稳定的脉搏'))}</div>
      </div>
      <div class="pc-set-card" ${raw ? 'data-raw-bugs="1"' : ''}>
        <div class="pc-set-card-title">${esc(lblOnline)}${raw ? '<span class="pc-bug-raw-tag" title="原生 pages.rs:1915–2015 乱码">raw</span>' : ''}</div>
        ${pcSettingRow(lblFetch, U.switchHtml(s.onlineLyrics, 'set-setting-flag', { flag: 'onlineLyrics' }))}
        <div class="row-between" style="padding:8px 0;font-size:12px"><span class="muted">${esc(lblPref)}</span><select class="pc-field-input" style="width:240px;height:30px;font-size:11.5px" data-act="select-change" data-target="lyrics-provider">${provOpts.map(([v, l]) => `<option value="${v}" ${s.lyricsProvider === v ? 'selected' : ''}>${esc(l)}</option>`).join('')}</select></div>
        ${pcSettingRow(lblSimp, U.switchHtml(s.lyricsSimplified, 'set-setting-flag', { flag: 'lyricsSimplified' }))}
        ${pcSettingRow(lblTr, U.switchHtml(s.lyricsTranslation, 'set-setting-flag', { flag: 'lyricsTranslation' }))}
        <div class="divider" style="margin:6px 0"></div>
        <div class="row-between" style="font-size:11px"><span class="muted">${s.lyricsCacheCount} ${esc(lblCacheUnit)}</span>${btn(lblClearCache, 'ghost', 'clear-lyrics-cache', { icon: 'trash', sm: true })}</div>
      </div>`;
    } else if (tab === 'Desktop') {
      const colSwatch = (key, col, customFlag, label) => `<label class="row gap6" style="cursor:pointer" title="${esc(label)}"><span style="display:inline-block;width:22px;height:22px;border-radius:5px;background:${esc(col)};border:1px solid var(--border-strong)"></span><input type="color" value="${esc(col)}" data-act="pc-lyric-color" data-key="${key}" class="sr-only">${customFlag ? `<button type="button" class="btn btn-sm btn-ghost" data-act="pc-reset-lyric-color" data-key="${key}" title="${esc(L(s, 'Restore default', '恢复默认颜色'))}">↺</button>` : ''}</label>`;
      const hkRows = [['Ctrl + Alt + Space', L(s, 'Play / pause', '播放 / 暂停')], ['Ctrl + Alt + ←', L(s, 'Previous track', '上一首')], ['Ctrl + Alt + →', L(s, 'Next track', '下一首')], ['Ctrl + Alt + ↑ / ↓', L(s, 'Volume ±5%', '音量 ±5%')], ['Ctrl + Alt + L', L(s, 'Desktop lyrics', '桌面歌词')]]
        .map(([k, l]) => `<div class="row-between" style="padding:4px 0;font-size:11px"><span class="mono accent">${esc(k)}</span><span>${esc(l)}</span></div>`).join('');

      body = `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Desktop integration', '桌面集成'))}</div>
        ${tgl(L(s, 'Close to tray', '关闭到托盘'), 'closeToTray')}
        ${tgl(L(s, 'Minimize to tray', '最小化到托盘'), 'minimizeToTray')}
        ${tgl(L(s, 'Global hotkeys', '全局热键'), 'globalHotkeys')}
        ${tgl(L(s, 'Desktop lyrics', '桌面歌词'), 'desktopLyrics')}
        ${tgl(L(s, 'Lock desktop lyrics', '锁定桌面歌词'), 'desktopLyricsLocked')}
        ${pcSettingRow(L(s, 'Desktop lyric size', '桌面歌词字号'), `${btn('A−', 'ghost', 'desktop-lyric-font', { sm: true, data: { val: -2 }, title: L(s, 'Smaller', '缩小') })}${U.rangeHtml({ value: s.desktopLyricSize, min: 18, max: 56, step: 1, act: 'pc-dl-size-slider' })}${btn('A+', 'ghost', 'desktop-lyric-font', { sm: true, data: { val: 2 }, title: L(s, 'Larger', '放大') })}<span class="mono b11" style="width:44px;text-align:right">${Number(s.desktopLyricSize).toFixed(1)} px</span>`)}
        ${pcSettingRow(L(s, 'Played lyric color', '已播放歌词颜色'), colSwatch('desktopLyricPlayedColor', s.desktopLyricPlayedColor, s.desktopLyricCustomPlayed, L(s, 'Played lyric color', '已播放歌词颜色')))}
        ${pcSettingRow(L(s, 'Remaining lyric color', '未播放歌词颜色'), colSwatch('desktopLyricUnplayedColor', s.desktopLyricUnplayedColor, s.desktopLyricCustomUnplayed, L(s, 'Remaining lyric color', '未播放歌词颜色')))}
        <div style="font-size:18px;margin:4px 0 8px"><span style="color:${s.desktopLyricPlayedColor}">${esc(L(s, 'Played part', '已播放部分'))}</span><span class="muted"> / </span><span style="color:${s.desktopLyricUnplayedColor}">${esc(L(s, 'remaining part', '未播放部分'))}</span></div>
        ${tgl(L(s, 'Mini player', '迷你播放器'), 'miniPlayerSetting')}
        <div style="margin-top:8px;border-top:1px solid var(--border);padding-top:6px">${hkRows}</div>
        <div class="row gap8 wrap" style="margin-top:8px">${btn(L(s, 'Preview desktop lyrics window', '预览桌面歌词窗口'), 'tonal', 'open-desktop-lyrics-view', { sm: true })}${btn(L(s, 'Preview mini player', '预览迷你播放器'), 'ghost', 'open-companion-route', { sm: true, data: { val: 'mini-player' } })}</div>
      </div>`;
    } else if (tab === 'Data') {
      body = `${s.removedSongs.length ? `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Removed songs', '已移除的歌曲'))}</div><div class="row-between"><span class="muted b11">${s.removedSongs.length} ${esc(L(s, 'removed', '首已移除'))}</span>${btn(L(s, 'Restore', '恢复'), 'ghost', 'restore-removed-songs', { icon: 'refresh', sm: true })}</div></div>` : ''}
      <div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Backup & restore', '备份与恢复'))}</div>
        <div class="row gap8 wrap" style="margin-top:4px">${btn(L(s, 'Export backup', '导出备份'), 'primary', 'export-backup-toast', { icon: 'download' })}${btn(L(s, 'Restore backup', '恢复备份'), 'ghost', 'restore-backup-prompt', { icon: 'restore' })}</div>
      </div>
      <div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'Developer', '开发者'))}</div>
        ${tgl(L(s, 'Developer mode', '开发者模式'), 'developerMode')}
      </div>`;
    } else if (tab === 'About') {
      body = `<div class="pc-set-card"><div class="pc-set-card-title">${esc(L(s, 'About', '关于'))}</div>
        <div class="serif-title" style="font-size:15px;margin-bottom:10px">Lilt 0.2.6</div>
        <div class="row gap8 wrap">
          ${btn(L(s, 'Check for updates', '检查更新'), 'primary', 'open-about-modal', { icon: 'refresh' })}
          ${btn(L(s, 'Keyboard shortcuts', '键盘快捷键'), 'ghost', 'open-shortcuts-modal', { icon: 'gauge' })}
          ${btn(L(s, 'About this build', '关于此版本'), 'ghost', 'open-about-modal', { icon: 'sparkle' })}
        </div>
      </div>`;
    }

    return pageHeader(s, L(s, 'Settings', '设置'), '', '') + tabsHtml + `<div class="pc-settings-body">${body}</div>`;
  }

  // ---- Search page (PC Baseline CentralPanel search_page) ----
  function searchPageHtml(s, q) {
    const query = String(q || '').trim();
    const r = D.searchLibrary(s.tracks, s.playlists, query);
    const group = s.searchGroup || 'all';
    const emptyHtml = !r || r.isEmpty;
    const groups = [
      ['all', L(s, 'All', '全部'), r ? r.total : 0],
      ['songs', L(s, 'Songs', '歌曲'), r ? r.songs.length : 0],
      ['albums', L(s, 'Albums', '专辑'), r ? r.albums.length : 0],
      ['artists', L(s, 'Artists', '艺术家'), r ? r.artists.length : 0],
      ['folders', L(s, 'Folders', '文件夹'), r ? r.folders.length : 0],
      ['playlists', L(s, 'Playlists', '歌单'), r ? r.playlists.length : 0],
    ];
    const chips = `<div class="pc-search-groups">${groups.map(([id, label, n]) => `<button type="button" class="chip ${group === id ? 'selected' : ''}" data-act="pc-search-group" data-val="${id}">${esc(label)}${group === 'all' || s.lang === 'zh' ? ` (${n})` : ` (${n})`}</button>`).join('')}</div>`;

    const sub = r ? `${songsLabel(r.songs.length, s.lang)}  ·  ${albumsLabel(r.albums.length, s.lang)}  ·  ${L(s, 'from the local library', '来自本地曲库')}` : '';
    const head = pageHeader(s, `“${query}”`, sub, '');

    if (emptyHtml) {
      return `<div class="js-search-results-slot">${head}${U.emptyState({ icon: 'search', title: L(s, 'No matches', '没有匹配项'), body: L(s, 'Check spelling, try an artist, file name or pinyin, or browse your folders.', '检查拼写，试试歌手名、文件名或拼音，也可以清空搜索浏览文件夹。'), action: `<div class="row gap12">${btn(L(s, 'Clear search', '清空搜索'), 'text', 'pc-clear-search')} ${btn(L(s, 'Browse folders', '浏览文件夹'), 'text', 'pc-browse-folders')}</div>` })}</div>`;
    }

    const show = (id) => group === 'all' || group === id;
    let inner = chips;
    if (show('songs') && r.songs.length) {
      const list = group === 'all' ? r.songs.slice(0, 12) : r.songs;
      inner += `<div class="pc-section-head"><span>${esc(L(s, 'Songs', '歌曲'))} <span class="muted" style="font-weight:400;font-size:11px">${r.songs.length}</span></span>${group === 'all' ? `<button type="button" class="btn btn-text btn-sm" data-act="pc-search-group" data-val="songs">${esc(L(s, 'View all', '查看全部'))}</button>` : ''}</div>` +
        songTableBlock(s, list, { ctx: 'search', scrollId: 'pc-search-songs' });
    }
    if (show('albums') && r.albums.length) {
      inner += `<div class="pc-section-head"><span>${esc(L(s, 'Albums', '专辑'))} <span class="muted" style="font-weight:400;font-size:11px">${r.albums.length}</span></span></div><div class="pc-album-grid" style="grid-template-columns:repeat(auto-fill,minmax(140px,1fr))">${r.albums.slice(0, group === 'all' ? 6 : 50).map((a) => `<div class="pc-album-card" data-act="open-album-pc" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">${U.coverHtml(a.name, { size: 140, mode: 'pc', style: 'width:100%;height:auto;aspect-ratio:1/1' })}<div class="pc-album-name">${U.highlightText(a.name, query, 'var(--accent)')}</div><div class="pc-album-sub">${esc(a.artist)}</div></div>`).join('')}</div>`;
    }
    if (show('artists') && r.artists.length) {
      inner += `<div class="pc-section-head"><span>${esc(L(s, 'Artists', '艺术家'))} <span class="muted" style="font-weight:400;font-size:11px">${r.artists.length}</span></span></div>` + r.artists.slice(0, group === 'all' ? 4 : 50).map((a) => `<div class="pc-artist-row" data-act="open-artist-pc" data-name="${esc(a.name)}"><div class="pc-artist-avatar">${esc(Array.from(a.name)[0])}</div><div class="grow"><div style="font-size:12.5px;font-weight:500">${U.highlightText(a.name, query, 'var(--accent)')}</div><div class="muted b11">${a.songs.length} 首</div></div>${icon('chevronRight', { px: 14 })}</div>`).join('');
    }
    if (show('folders') && r.folders.length) {
      inner += `<div class="pc-section-head"><span>${esc(L(s, 'Folders', '文件夹'))} <span class="muted" style="font-weight:400;font-size:11px">${r.folders.length}</span></span></div>` + r.folders.slice(0, group === 'all' ? 6 : 50).map((f) => `<div class="pc-artist-row" data-act="pc-open-folder" data-path="${esc(f.path)}">${icon('folder', { px: 22, color: 'var(--accent)' })}<div class="grow"><div style="font-size:12.5px">${U.highlightText(f.name, query, 'var(--accent)')}</div><div class="muted b11">${esc(f.path)}</div></div>${icon('chevronRight', { px: 14 })}</div>`).join('');
    }
    if (show('playlists') && r.playlists.length) {
      inner += `<div class="pc-section-head"><span>${esc(L(s, 'Playlists', '歌单'))} <span class="muted" style="font-weight:400;font-size:11px">${r.playlists.length}</span></span></div>` + r.playlists.slice(0, group === 'all' ? 4 : 50).map((p) => `<div class="pc-artist-row" data-act="open-playlist-detail-pc" data-id="${p.id}">${icon('playlists', { px: 22, color: 'var(--accent)' })}<div class="grow"><div style="font-size:12.5px">${U.highlightText(p.name, query, 'var(--accent)')}</div><div class="muted b11">${esc(D.tracksLabel(p.songs.length, s.lang))}</div></div></div>`).join('');
    }

    return `<div class="js-search-results-slot" data-group-wrap="1">${head}${inner}</div>`;
  }

  Store.searchRenderers = Store.searchRenderers || {};
  Store.searchRenderers['pc:baseline'] = function (s, q) {
    return searchPageInnerHtml(s, q);
  };

  // ---- Queue drawer (shell.rs queue_overlay) ----
  function queueDrawerHtml(s) {
    const qIds = Store.liveQueueIds();
    const rows = qIds.map((id, i) => {
      const t = Store.track(id);
      if (!t) return '';
      const cur = id === s.currentId;
      return `<div class="pc-qd-row ${cur ? 'cur' : ''}" data-act="qs-play-index" data-idx="${i}">
        ${U.coverHtml(t, { size: 34, radius: 6, mode: 'pc' })}
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:12px;font-weight:${cur ? 600 : 500};color:${cur ? 'var(--accent)' : 'var(--text)'}">${esc(t.title)}</div><div class="muted ellip" style="font-size:10.5px;margin-top:1px">${esc(t.artist)}</div></div>
        ${iconBtn({ icon: 'close', size: 24, iconSize: 12, title: L(s, 'Remove', '移除'), act: 'pc-qd-remove', data: { idx: i } })}
      </div>`;
    }).join('');
    return `<div class="pc-queue-drawer" role="complementary" aria-label="${esc(L(s, 'Play queue', '播放队列'))}">
      <div class="pc-qd-head">
        <div><div class="b13" style="font-weight:700">${esc(L(s, 'Play queue', '播放队列'))}</div><div class="muted" style="font-size:10px;margin-top:3px">${esc(L(s, `Now playing · ${s.activeQueueId || ''}`, `当前播放 · 第 ${s.queueIndex + 1} / ${qIds.length} 首`))}</div></div>
        ${iconBtn({ icon: 'close', size: 26, iconSize: 14, title: L(s, 'Close', '关闭'), act: 'close-queue-drawer' })}
      </div>
      <div class="pc-qd-list">${rows || U.emptyState({ icon: 'queue', title: L(s, 'No queue', '没有队列'), body: L(s, 'Play something to start one.', '播放歌曲即可创建队列。') })}</div>
      <div class="pc-qd-foot">${btn(L(s, 'All queues', '全部队列'), 'ghost', 'pc-goto-queues', { sm: true })}${btn(L(s, 'New queue', '新建队列'), 'text', 'open-new-queue', { sm: true })}</div>
    </div>`;
  }

  // ---- Now Playing full-window (wide & single column) ----
  function nowPlayingHtml(s) {
    const tr = Store.currentTrack();
    const cp = tr && tr.cover ? tr.cover : D.coverPalette(tr ? tr.album : 'Lilt');
    const basePal = D.pcPalette(s.pack, s.theme, s.accent);
    const ptc = D.playerThemeColors(s.design, basePal, cp, s.pack, {});
    const ink = ptc.ink, muted = ptc.muted;
    const W = window.innerWidth, H = window.innerHeight - 34;
    const contentWidth = Math.min(Math.max(W - 48, 560), 2200);
    const singleCol = contentWidth < 840;
    const bottomH = 112;
    const bw = Math.max(280, contentWidth - 48);
    const transportW = 180;
    const sideW = Math.max(0, (bw - transportW) / 2);
    const full = sideW >= 420, compactBtn = !full && sideW >= 340;

    const bgStyle = `background: radial-gradient(ellipse at 78% 20%, ${rgba(cp.tint, ptc.dark ? 0.14 : 0.25)}, transparent 52%), linear-gradient(165deg, ${ptc.bgTop} 0%, ${ptc.bgBottom} 100%);`;

    const abLabel = s.abA != null
      ? (s.abB != null ? `A-B ${fmtDur(s.abA)} – ${fmtDur(s.abB)}` : `${L(s, 'A', 'A')} ${fmtDur(s.abA)} · ${L(s, 'set B', '设置 B')}`)
      : L(s, 'A-B loop', 'A-B 循环');

    const seekRow = `<div class="pc-np-seek-row"><span class="js-pos-text">${fmtDur(s.position)}</span>${U.rangeHtml({ value: Math.round(s.position * 10), min: 0, max: Math.round((tr ? tr.duration : 1) * 10), step: 1, act: 'np-seek-range', cls: 'js-seek-range', label: 'seek' })}<span class="js-dur-text">${fmtDur(tr ? tr.duration : 0)}</span></div>`;

    const sideBtn = (iconName, label, act, on, extraData) => `<button type="button" class="pc-np-txt-btn ${on ? 'on' : ''}" data-act="${act}"${U.dataAttrs(extraData || {})} title="${esc(label)}">${icon(iconName, { px: 14 })}<span>${esc(label)}</span></button>`;
    const iconOnly = (iconName, label, act, on, extraData) => iconBtn({ icon: iconName, size: 32, iconSize: 16, color: on ? 'var(--accent)' : ink, title: label, act, data: extraData || {} });

    const leftHtml = full
      ? sideBtn('repeat', abLabel, 'ab-loop-toggle', s.abA != null) + sideBtn('pause', L(s, 'Stop after this song', '本曲结束后停止'), 'toggle-stop-after', s.stopAfter) + sideBtn('gauge', L(s, 'Equalizer', '均衡器'), 'open-equalizer', s.eq.enabled)
      : compactBtn
        ? sideBtn('repeat', 'A-B', 'ab-loop-toggle', s.abA != null) + sideBtn('pause', L(s, 'Stop after', '本曲后停止'), 'toggle-stop-after', s.stopAfter) + sideBtn('gauge', L(s, 'EQ', '均衡'), 'open-equalizer', s.eq.enabled)
        : iconOnly('repeat', abLabel, 'ab-loop-toggle', s.abA != null) + iconOnly('stopCircle', L(s, 'Stop after this song', '本曲结束后停止'), 'toggle-stop-after', s.stopAfter) + iconOnly('gauge', L(s, 'Equalizer', '均衡器'), 'open-equalizer', s.eq.enabled);

    const sleepShort = L(s, 'Sleep', '定时');
    const rightHtml = full
      ? sideBtn('timer', L(s, 'Sleep timer', '睡眠定时'), 'open-sleep-modal', s.sleep.active) + sideBtn('desktopLyrics', L(s, 'Desktop lyrics', '桌面歌词'), 'toggle-desktop-lyrics', s.desktopLyrics) + sideBtn('tag', L(s, 'Tags', '标签'), 'np-open-tags') + sideBtn('speed', `${L(s, 'Speed', '速度')} ${Number(s.speed).toFixed(2)}×`, 'open-speed-modal', s.speed !== 1)
      : compactBtn
        ? sideBtn('timer', sleepShort, 'open-sleep-modal', s.sleep.active) + sideBtn('desktopLyrics', L(s, 'Desktop', '桌面'), 'toggle-desktop-lyrics', s.desktopLyrics) + sideBtn('tag', L(s, 'Tags', '标签'), 'np-open-tags') + sideBtn('speed', `${Number(s.speed).toFixed(2)}×`, 'open-speed-modal', s.speed !== 1)
        : iconOnly('timer', L(s, 'Sleep timer', '睡眠定时'), 'open-sleep-modal', s.sleep.active) + iconOnly('desktopLyrics', L(s, 'Desktop lyrics', '桌面歌词'), 'toggle-desktop-lyrics', s.desktopLyrics) + iconOnly('tag', L(s, 'Tags', '标签'), 'np-open-tags') + iconOnly('speed', `${L(s, 'Speed', '速度')} ${Number(s.speed).toFixed(2)}×`, 'open-speed-modal', s.speed !== 1);

    const bottomBar = `<div class="pc-np-bottom" style="--np-bw:${bw}px;width:${bw}px;color:${ink}">
      ${seekRow}
      <div class="pc-np-trans-row">
        <div class="pc-np-side-group" style="max-width:${Math.round(sideW)}px">${leftHtml}</div>
        <div style="width:${transportW}px;display:flex;justify-content:center">${U.transportPC({ playing: s.playing, mode: s.mode, favorite: null, lang: s.lang, playSize: 44 })}</div>
        <div class="pc-np-side-group right" style="max-width:${Math.round(sideW)}px">${rightHtml}</div>
      </div>
    </div>`;

    const srcLabel = tr ? (tr.lyricsProvider ? ({ netease: L(s, 'NetEase', '网易云'), qq: 'QQ', lrclib: 'LRCLIB' }[tr.lyricsProvider] || tr.lyricsProvider) : (tr.lyricsSource === 'user' ? L(s, 'Edited', '已编辑') : L(s, 'Local', '本地'))) : '';
    const showLyrics = s.playerTabPC !== 'details';

    const offsetRow = showLyrics ? `<div class="pc-offset-row" style="color:${muted}">
      <span style="margin-right:4px">${esc(L(s, 'Offset', '偏移'))} <b class="mono js-offset-label">${(tr?.lyricsOffsetMs || 0) > 0 ? '+' : ''}${tr?.lyricsOffsetMs || 0} ms</b></span>
      ${[-500, -100, 100, 500].map((v) => `<button type="button" data-act="lyrics-offset-step" data-val="${v}" data-key="${esc(tr ? tr.id : '')}">${v > 0 ? '+' : ''}${v}</button>`).join('')}
      <button type="button" data-act="lyrics-offset-reset" data-key="${esc(tr ? tr.id : '')}" style="font-family:inherit">${esc(L(s, 'Reset', '重置'))}</button>
    </div>` : '';

    const paneTabs = `<div class="pc-np-pane-tabs" style="justify-content:space-between">
      <div class="row gap6">
        <button type="button" class="pc-np-pane-tab ${showLyrics ? 'selected' : ''}" data-act="np-pane-tab" data-val="lyrics">${esc(L(s, 'Lyrics', '歌词'))}</button>
        <button type="button" class="pc-np-pane-tab ${!showLyrics ? 'selected' : ''}" data-act="np-pane-tab" data-val="details">${esc(L(s, 'Details', '详情'))}</button>
        ${showLyrics && tr && tr.lyrics ? `<span style="font-size:9px;color:${muted};margin-left:4px">${esc(srcLabel)}</span>` : ''}
      </div>
      <div class="row gap4">${showLyrics ? iconBtn({ icon: 'desktopLyrics', size: 28, iconSize: 15, color: s.desktopLyrics ? 'var(--accent)' : ink, title: L(s, 'Desktop lyrics', '桌面歌词'), act: 'toggle-desktop-lyrics' }) : ''}${s.onlineLyrics && showLyrics ? iconBtn({ icon: 'list', size: 28, iconSize: 15, color: ink, title: L(s, 'Lyrics search', '歌词搜索'), act: 'open-lyrics-search', data: { key: tr ? tr.id : '' } }) : ''}${showLyrics ? iconBtn({ icon: 'edit', size: 28, iconSize: 15, color: ink, title: L(s, 'Edit lyrics', '编辑歌词'), act: 'open-lyrics-edit', data: { key: tr ? tr.id : '' } }) : iconBtn({ icon: 'edit', size: 28, iconSize: 15, color: ink, title: L(s, 'Edit tags', '编辑标签'), act: 'np-open-tags' })}</div>
    </div>`;

    const lyricsDoc = Store.currentLyricsDoc();
    const lyricsBody = !tr
      ? `<div style="flex:1;display:flex;align-items:center;justify-content:center;color:${muted}">${esc(L(s, 'Nothing playing', '暂无播放'))}</div>`
      : `<div class="pc-lyrics-pane lyrics-scroll-pane" data-scroll-id="pc-np-lyrics" style="min-height:${singleCol ? 160 : 250}px">${U.lyricsLinesHtml(lyricsDoc, s.position, tr.lyricsOffsetMs || 0, {
        lang: s.lang, fontSize: s.lyricsFontSize + (singleCol ? 4 : 6), opacity: s.lyricsOpacity / 100, showTranslation: s.lyricsTranslation,
        emptyTitle: tr.fetchStatus === 'not_found' ? L(s, 'No verified lyrics match was found for this track.', '没有找到可靠的歌词匹配。') : L(s, 'No lyrics found for this track. Add a .lrc file to the Lyrics subfolder or write them here.', '这首歌没有歌词。可以把 .lrc 文件放进 Lyrics 子目录，或直接编辑。'),
        actions: `<div class="row gap8 wrap" style="justify-content:center;margin-top:14px">${btn(L(s, 'Edit lyrics', '编辑歌词'), 'tonal', 'open-lyrics-edit', { sm: true, data: { key: tr.id } })}${s.onlineLyrics ? btn(L(s, 'Lyrics search', '歌词搜索'), 'ghost', 'open-lyrics-search', { sm: true, data: { key: tr.id } }) : ''}</div>`,
      })}</div>`;

    const detailsPane = `<div class="pc-np-details" style="color:${ink}">
      <div class="row-between" style="margin-bottom:8px"><b style="font-size:13px">${esc(L(s, 'FILE', '文件'))}</b>${btn(L(s, 'Show in folder', '打开所在文件夹'), 'ghost', 'locate-file-demo', { sm: true })}</div>
      <div class="mono" style="font-size:10.5px;color:${muted};word-break:break-all;background:rgba(0,0,0,.2);padding:10px;border-radius:8px;margin-bottom:14px">${esc(tr ? tr.pcPath : '')}</div>
      <div style="font-size:11px;font-weight:700;letter-spacing:.06em;color:${muted};margin:8px 0 4px">${esc(L(s, 'Tags', '标签'))}</div>
      ${tr ? [['Title', '标题', tr.title], ['Artist', '艺术家', tr.artist], ['Album', '专辑', tr.album], ['Genre', '流派', tr.genre || '—'], ['Year', '年份', tr.year || '—'], ['Track', '音轨号', tr.track || '—']].map(([en, zh, v]) => `<div class="pc-np-kv" style="border-bottom-color:rgba(128,120,110,.2)"><span style="color:${muted}">${esc(L(s, en, zh))}</span><span>${esc(v)}</span></div>`).join('') : ''}
      <div style="font-size:11px;font-weight:700;letter-spacing:.06em;color:${muted};margin:14px 0 4px">${esc(L(s, 'Audio', '音频'))}</div>
      ${tr ? [['Format', '格式', `${tr.format} · ${tr.sampleRate} Hz · ${tr.channels} ch`], ['Bitrate', '码率', `${tr.bitrate} kb/s`], ['Size', '大小', `${(tr.size / 1048576).toFixed(2)} MB`], ['Duration', '时长', fmtDur(tr.duration)], ['Source', '歌词来源', srcLabel || '—'], ['Offset', '歌词偏移', `${tr.lyricsOffsetMs || 0} ms`]].map(([en, zh, v]) => `<div class="pc-np-kv" style="border-bottom-color:rgba(128,120,110,.2)"><span style="color:${muted}">${esc(L(s, en, zh))}</span><span>${esc(String(v))}</span></div>`).join('') : ''}
      <div class="row gap8" style="margin-top:14px">${btn(L(s, 'Edit tags', '编辑标签'), 'tonal', 'np-open-tags', { sm: true })}${btn(L(s, 'Delete', '删除'), 'ghost', 'delete-song-prompt', { sm: true, data: { key: tr ? tr.id : '' } })}</div>
    </div>`;

    const midContent = showLyrics ? lyricsBody + offsetRowOrderFix(offsetRow, true) : detailsPane;

    if (singleCol) {
      const room = (window.innerHeight) - 136;
      const cover = room >= 420 ? 104 : 88;
      const titleSize = clamp(cover * 0.24, 19, 24);
      const actionList = ['trash', 'heart', 'playlistAdd', 'queue', 'locate', 'desktopLyrics'];
      const actionsHtml = actionList.map((ic) => {
        if (ic === 'heart') return iconBtn({ icon: 'heart', filled: !!(tr && tr.favorite), size: 30, iconSize: 16, color: tr && tr.favorite ? D.FAV_RED : ink, title: L(s, 'Favorite', '收藏'), act: 'toggle-favorite-current' });
        if (ic === 'trash') return iconBtn({ icon: 'trash', size: 30, iconSize: 15, color: 'var(--danger)', title: L(s, 'Delete', '删除'), act: 'delete-song-prompt', data: { key: tr ? tr.id : '' } });
        if (ic === 'playlistAdd') return iconBtn({ icon: 'playlistAdd', size: 30, iconSize: 15, color: ink, title: L(s, 'Add to playlist', '加入歌单'), act: 'open-add-to-playlist', data: { keys: tr ? tr.id : '' } });
        if (ic === 'queue') return iconBtn({ icon: 'queue', size: 30, iconSize: 15, color: s.queueDrawer ? 'var(--accent)' : ink, title: L(s, 'Queue', '队列'), act: 'toggle-queue-drawer' });
        if (ic === 'locate') return iconBtn({ icon: 'locate', size: 30, iconSize: 15, color: ink, title: L(s, 'Locate', '定位'), act: 'locate-current' });
        return iconBtn({ icon: 'desktopLyrics', size: 30, iconSize: 15, color: s.desktopLyrics ? 'var(--accent)' : ink, title: L(s, 'Desktop lyrics', '桌面歌词'), act: 'toggle-desktop-lyrics' });
      }).join('');
      const actionCount = 6; // drawn 6, Baseline reserves 5 (174px) when rawBugs is on
      const reservedW = s.rawBugs ? 5 * 30 + 4 * 6 : 6 * 30 + 5 * 6;

      return `<div class="pc-np single-col ${s.rawBugs ? 'raw-bugs' : ''}" style="${bgStyle}color:${ink};--np-ink:${ink};--np-halo:${rgba(cp.tint, .18)};--np-aura:${cp.tint}">
        <div class="pc-np-bg"></div>
        <div class="pc-np-inner">
          <div class="pc-np-compact-header" style="max-width:${contentWidth}px;width:100%">
            ${iconBtn({ icon: 'chevronDown', size: 32, iconSize: 18, color: ink, title: L(s, 'Collapse player', '收起播放页'), act: 'close-player' })}
            <div class="pc-np-cover-wrap" style="margin-bottom:0;flex:none">
              <div class="pc-np-cover-aura" style="background:${cp.tint};opacity:${s.playing ? .5 : .28}"></div>
              ${tr ? U.coverHtml(tr, { size: cover, radius: 12, mode: 'pc', style: 'position:relative' }) : ''}
            </div>
            <div class="pc-np-compact-info">
              <div class="pc-np-compact-title ellip" style="font-size:${titleSize}px;color:${ink}">${esc(tr ? tr.title : L(s, 'Nothing playing', '暂无播放'))}</div>
              <div style="font-size:13px;margin-top:4px;color:${ink}" class="row gap6"><span>${esc(tr ? tr.artist : '—')}</span><span style="width:4px;height:4px;border-radius:50%;background:var(--accent);display:inline-block"></span></div>
              <div class="pc-np-track-meta" style="color:${muted}">${esc(tr ? [tr.album, tr.year || tr.format, tr.format, fmtDur(tr.duration)].filter(Boolean).join('  ·  ') : '')}</div>
            </div>
            <div class="pc-np-compact-actions">${actionsHtml}</div>
          </div>
          <div class="pc-np-body" style="width:${contentWidth}px;max-width:100%;flex-direction:column;flex:1;min-height:0">
            <div class="pc-np-right" style="padding:4px 20px 0;flex:1;min-height:0">
              ${paneTabs}
              ${showLyrics ? offsetRow : ''}
              ${showLyrics ? lyricsBody : detailsPane}
            </div>
          </div>
          <div style="width:100%;display:flex;justify-content:center">${bottomBar}</div>
        </div>
      </div>`;
    }

    // Wide two-column now playing
    const leftW = clamp(contentWidth * 0.31, 286, 700);
    const bodyH = Math.max(250, H - 12 - bottomH - (6 + 44 + 4) - 6);
    const leftScale = clamp(leftW / 352, 1, 1.7);
    const textScale = Math.min(leftScale, 1.35);
    const innerLeftH = Math.max(220, bodyH - 32);
    const compactLeft = innerLeftH < 460;
    const cover = compactLeft
      ? Math.min(Math.min(clamp(innerLeftH * 0.36, 112, 180 * textScale), leftW - 32), 220)
      : Math.min(clamp(innerLeftH - 292 * textScale, 180 * textScale, 292 * leftScale), leftW - 32);

    const leftCol = `<div class="pc-np-left" style="width:${leftW}px">
      <div class="pc-np-cover-wrap" style="width:${cover}px;height:${cover}px">
        <div class="pc-np-cover-aura" style="background:${cp.tint};opacity:${s.playing ? .48 : .26}"></div>
        ${tr ? U.coverHtml(tr, { size: cover, radius: s.pack === 'zzz' ? 0 : 14, mode: 'pc', style: 'position:relative' }) : ''}
      </div>
      <div class="pc-np-track-title ellip" style="color:${ink};font-size:${Math.round(22 * textScale)}px" title="${esc(tr ? tr.title : '')}">${esc(tr ? tr.title : L(s, 'Nothing playing', '暂无播放'))}</div>
      <div class="pc-np-track-artist ellip" style="color:${ptc.muted}">${esc(tr ? tr.artist : '—')}</div>
      <div class="pc-np-track-meta ellip" style="color:${ptc.muted}">${esc(tr ? [tr.album, tr.year || tr.format].filter(Boolean).join('  ·  ') : '')}</div>
      ${tr ? `<div class="pc-np-tag-row"><span class="pc-np-tag">${esc(tr.format)}</span><span class="pc-np-tag">${(tr.sampleRate / 1000).toFixed(0)} kHz</span><span class="pc-np-tag">${tr.bitrate} kb/s</span></div>` : ''}
      ${s.visualizer ? `<div class="pc-np-spec-head"><span>${esc(L(s, 'LIVE SPECTRUM', '实时频谱'))}</span><span class="js-visual-badge">${s.playing ? L(s, 'LIVE', '实时') : 'PAUSED'}</span></div><div class="spectrum-box" style="height:40px"><canvas class="js-spectrum-canvas"></canvas></div>` : ''}
      <div class="pc-np-action-row">
        ${iconBtn({ icon: 'heart', filled: !!(tr && tr.favorite), size: 28, iconSize: 15, color: tr && tr.favorite ? D.FAV_RED : ink, title: L(s, 'Favorite', '收藏'), act: 'toggle-favorite-current' })}
        ${iconBtn({ icon: 'playlistAdd', size: 28, iconSize: 15, color: ink, title: L(s, 'Add to playlist', '加入歌单'), act: 'open-add-to-playlist', data: { keys: tr ? tr.id : '' } })}
        ${iconBtn({ icon: 'queue', size: 28, iconSize: 15, color: s.queueDrawer ? 'var(--accent)' : ink, title: L(s, s.queueDrawer ? 'Close queue' : 'Queue', s.queueDrawer ? '关闭队列' : '队列'), act: 'toggle-queue-drawer' })}
        ${iconBtn({ icon: 'locate', size: 28, iconSize: 15, color: ink, title: L(s, 'Locate', '定位'), act: 'locate-current' })}
        ${iconBtn({ icon: 'desktopLyrics', size: 28, iconSize: 15, color: s.desktopLyrics ? 'var(--accent)' : ink, title: L(s, 'Desktop lyrics', '桌面歌词'), act: 'toggle-desktop-lyrics' })}
        ${iconBtn({ icon: 'trash', size: 28, iconSize: 15, color: 'var(--danger)', title: L(s, 'Delete', '删除'), act: 'delete-song-prompt', data: { key: tr ? tr.id : '' } })}
      </div>
    </div>`;

    const rightCol = `<div class="pc-np-right" style="color:${ink}">
      ${paneTabs}
      ${showLyrics ? offsetRow : ''}
      ${showLyrics ? lyricsBody : detailsPane}
    </div>`;

    return `<div class="pc-np ${s.rawBugs ? 'raw-bugs' : ''}" style="${bgStyle}color:${ink};--np-ink:${ink};--np-aura:${cp.tint};--np-halo:${rgba(cp.tint, .2)}">
      <div class="pc-np-bg"></div>
      <div class="pc-np-inner">
        <div class="pc-np-content" style="--np-cw:${contentWidth}px;width:${contentWidth}px">
          <div class="pc-np-head">
            <div class="row gap8">
              ${iconBtn({ icon: 'chevronDown', size: 34, iconSize: 18, color: ink, title: L(s, 'Collapse player', '收起播放页'), act: 'close-player' })}
              <div><div class="pc-np-title-kicker" style="color:${ink}">${esc(L(s, 'NOW PLAYING', '正在播放'))}</div><div class="pc-np-sub" style="color:${ptc.muted}">${esc(tr ? `${L(s, 'LOCAL', '本地')} · ${tr.format} · ${(tr.sampleRate / 1000).toFixed(1)} kHz` : L(s, 'LOCAL MUSIC', '本地音乐'))}</div></div>
            </div>
            <div class="row gap8">
              ${W > 980 ? `<span class="pc-quality-chip">${icon('equalizer', { px: 12 })}<span>${(tr ? tr.sampleRate / 1000 : 48).toFixed(1)} kHz · ${tr ? tr.bitrate : 453} kb/s</span></span>` : ''}
              <div style="position:relative">
                ${iconBtn({ icon: 'queue', size: 34, iconSize: 17, color: s.queueDrawer ? 'var(--accent)' : ink, title: L(s, 'Queue', '队列'), act: 'toggle-queue-drawer' })}
                ${s.queueIds.length ? `<span class="pc-badge-dot" style="top:-2px;right:-2px">${s.queueIds.length}</span>` : ''}
              </div>
            </div>
          </div>
          <div class="pc-np-body" style="min-height:${bodyH}px">${leftCol}${rightCol}</div>
          <div style="width:100%;display:flex;justify-content:center">${bottomBar}</div>
        </div>
      </div>
      ${s.queueDrawer ? queueDrawerHtml(s) : ''}
    </div>`;
  }

  function offsetRowOrderFix(rowHtml) { return ''; }

  // ---- Companion windows & desktop stage ----
  function winNativeCaptionHtml() {
    return `<div class="win-native-caption"><span class="wn-ico">♫</span><span>Lilt Mini Player</span><div class="wn-btns"><span>—</span><span>□</span><span style="background:#fff">✕</span></div></div>`;
  }

  function miniPlayerWindowHtml(s) {
    const tr = Store.currentTrack();
    const dur = tr ? tr.duration : 252;
    const pct = (s.position / (dur || 1)) * 100;
    const m = D.modeMeta(s.mode, s.lang);
    const hasCap = s.miniNativeCaption && s.design === 'baseline';
    const card = `<div class="pc-mini-win ${hasCap ? 'with-caption' : 'no-native-caption'}" data-pack="${esc(s.pack)}">
      <div class="pc-mini-grip">
        <span class="row gap6">${icon('grip', { px: 12 })}<span>LILT</span></span>
        <span class="row gap2">
          ${iconBtn({ icon: 'expand', size: 22, iconSize: 13, color: 'var(--muted)', title: L(s, 'Open full player', '打开完整播放器'), act: 'close-companion-to-player' })}
          ${iconBtn({ icon: 'close', size: 22, iconSize: 13, color: 'var(--muted)', title: L(s, 'Close mini player', '关闭迷你播放器'), act: 'mini-win-close' })}
        </span>
      </div>
      <div class="pc-mini-body" data-act="open-full-from-mini" style="cursor:pointer">
        ${tr ? U.coverHtml(tr, { size: 62, radius: 8, mode: 'pc' }) : ''}
        <div class="grow" style="min-width:0">
          <div class="pc-mini-title">${esc(tr ? tr.title : 'Lilt')}</div>
          <div class="pc-mini-artist">${esc(tr ? tr.artist : '')}</div>
          <div class="pc-mini-album">${esc(tr ? tr.album : '')}</div>
        </div>
      </div>
      <div class="pc-mini-ctrls">
        ${iconBtn({ icon: m.icon, size: 24, iconSize: 15, color: s.mode === 'sequential' ? 'var(--muted)' : 'var(--accent)', title: m.label, act: 'cycle-mode' })}
        ${iconBtn({ icon: 'prev', size: 27, iconSize: 15, color: '#F8F3EA', title: L(s, 'Previous', '上一首'), act: 'prev-track' })}
        <button type="button" class="pc-play-circle" style="width:34px;height:34px" data-act="toggle-play" aria-label="Play/Pause">${icon(s.playing ? 'pause' : 'play', { filled: true, px: 15, color: 'var(--on-accent)' })}</button>
        ${iconBtn({ icon: 'next', size: 27, iconSize: 15, color: '#F8F3EA', title: L(s, 'Next', '下一首'), act: 'next-track' })}
        ${iconBtn({ icon: 'heart', filled: !!(tr && tr.favorite), size: 24, iconSize: 14, color: tr && tr.favorite ? D.FAV_RED : '#F8F3EA', title: L(s, 'Favorite', '收藏'), act: 'toggle-favorite-current' })}
      </div>
      <div class="pc-mini-prog"><span class="js-pos-text">${fmtDur(s.position)}</span><input type="range" class="lilt-range js-seek-range" min="0" max="1000" value="${Math.round(pct * 10)}" style="--fill:${pct.toFixed(2)}%" aria-label="seek"><span class="js-dur-text">${fmtDur(dur)}</span></div>
    </div>`;
    return hasCap ? `<div class="pc-mini-with-native">${winNativeCaptionHtml()}${card}</div>` : card;
  }

  function desktopLyricsWindowHtml(s) {
    const tr = Store.currentTrack();
    const doc = Store.currentLyricsDoc();
    const locked = s.desktopLyricsLocked;
    const played = s.desktopLyricPlayedColor, unplayed = s.desktopLyricUnplayedColor;
    const off = tr ? (tr.lyricsOffsetMs || 0) : 0;
    const idx = doc.empty ? -1 : Math.max(0, D.activeLyricIndex(doc, s.position, off));

    const fmtPair = (line) => {
      if (!line) return '';
      const sp = D.splitTranslation(line);
      return s.lyricsTranslation && sp.sub ? `${sp.main}\n${sp.sub}` : sp.main;
    };
    let mainTxt = tr ? tr.title : '', subTxt = L(s, 'No lyrics for this track', '这首歌没有歌词');
    if (!doc.empty) {
      mainTxt = fmtPair(doc.lines[idx >= 0 ? idx : 0]);
      subTxt = idx + 1 < doc.lines.length ? fmtPair(doc.lines[idx + 1]) : '';
    }
    const mainColor = doc.empty ? 'rgba(248,243,234,.92)' : unplayed;
    const prog = doc.empty || idx < 0 ? 0 : D.lyricProgress(doc, idx, s.position, off);
    const mainBg = `linear-gradient(to right, ${played} ${(prog * 100).toFixed(1)}%, ${mainColor} ${(prog * 100).toFixed(1)}%)`;
    const mainPx = clamp(Math.floor((190 - 32 - 12 - 10) / 4.3), 12, Math.round(s.desktopLyricSize * 0.62));
    const subPx = Math.round(mainPx * 0.88);

    const toolIcon = (ico, title, act, extra = '') => `<button type="button" class="icon-btn ${extra}" style="width:24px;height:24px" data-act="${act}" title="${esc(title)}" aria-label="${esc(title)}">${icon(ico, { px: 14 })}</button>`;

    return `<div class="pc-dl-wrap" style="width:min(900px, 94%)">
      ${locked ? `<button type="button" class="pc-dl-puck hover-only ${s.companionHoverUnlock ? 'force-show' : ''}" data-act="unlock-desktop-lyrics">${icon('unlock', { px: 15 })}<span>${esc(L(s, 'Unlock', '解锁'))}</span></button>` : ''}
      <div class="pc-dl-card ${locked ? 'locked' : 'unlocked'}" style="--accent:var(--accent)">
        ${!locked ? `<div class="pc-dl-header">
          <div class="pc-dl-grip">${icon('grip', { px: 18 })}</div>
          <div class="pc-dl-toolbar-pill">
            <button type="button" class="icon-btn ${tr && tr.favorite ? 'fav' : ''}" style="width:24px;height:24px;color:${tr && tr.favorite ? D.FAV_RED : 'rgba(255,255,255,.88)'}" data-act="toggle-favorite-current" title="${esc(L(s, 'Favorite', '收藏'))}">${icon('heart', { px: 14, filled: !!(tr && tr.favorite) })}</button>
            ${toolIcon('prev', L(s, 'Previous', '上一首'), 'prev-track')}
            ${toolIcon(s.playing ? 'pause' : 'play', L(s, 'Play / pause', '播放 / 暂停'), 'toggle-play')}
            ${toolIcon('next', L(s, 'Next', '下一首'), 'next-track')}
            ${toolIcon('expand', L(s, 'Open player', '打开播放页'), 'close-companion-to-player')}
            ${toolIcon('lock', L(s, 'Lock and click through', '锁定并鼠标穿透'), 'lock-desktop-lyrics-on')}
            ${toolIcon('close', L(s, 'Close desktop lyrics', '关闭桌面歌词'), 'dl-win-close')}
          </div>
        </div>` : ''}
        <div class="pc-dl-body">
          ${mainTxt.trim() ? `<div class="pc-dl-main" style="font-size:${mainPx}px;color:${mainColor};background:${mainBg};-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;max-width:74%">${esc(mainTxt)}</div>` : ''}
          ${subTxt.trim() ? `<div class="pc-dl-sub" style="font-size:${subPx}px;color:${rgba(unplayed, 150 / 255)};max-width:72%">${esc(subTxt)}</div>` : ''}
        </div>
      </div>
    </div>`;
  }

  function smtcPopoverHtml(s) {
    const tr = Store.currentTrack();
    return `<div class="pc-smtc-pop" role="dialog" aria-label="Windows 媒体控制（模拟）">
      <div class="row-between" style="font-size:11px;color:#B9C2CC;margin-bottom:12px"><span>Windows 媒体控制 · SMTC（模拟）</span><span class="tag neutral">系统示意</span></div>
      <div class="row gap12">
        ${tr ? U.coverHtml(tr, { size: 58, radius: 8, mode: 'pc' }) : ''}
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14px;font-weight:700">${esc(tr ? tr.title : '')}</div><div style="font-size:12px;color:#B9C2CC;margin-top:3px">${esc(tr ? tr.artist : '')}</div><div style="font-size:10.5px;color:#8E98A6;margin-top:4px">Lilt · 本地播放</div></div>
      </div>
      <div class="row" style="justify-content:space-between;margin-top:14px">
        <span class="mono" style="font-size:11px;color:#B9C2CC" class="js-pos-text">${fmtDur(s.position)}</span>
        <div class="row gap10">
          ${iconBtn({ icon: 'prev', size: 32, color: '#fff', act: 'prev-track' })}
          <button type="button" class="pc-play-circle" style="width:38px;height:38px" data-act="toggle-play">${icon(s.playing ? 'pause' : 'play', { px: 18, filled: true, color: '#1C1410' })}</button>
          ${iconBtn({ icon: 'next', size: 32, color: '#fff', act: 'next-track' })}
        </div>
        <span class="mono" style="font-size:11px;color:#B9C2CC">${fmtDur(tr ? tr.duration : 0)}</span>
      </div>
    </div>`;
  }

  function trayFlyoutHtml(s) {
    return `<div class="pc-tray-pop" role="menu">
      <div class="pc-tray-item" data-act="close-tray-to-app">${icon('music', { px: 15 })}<span>显示主窗口</span></div>
      <div class="pc-tray-item" data-act="toggle-play">${icon(s.playing ? 'pause' : 'play', { px: 15 })}<span>${s.playing ? '暂停' : '播放'}</span></div>
      <div class="pc-tray-item" data-act="next-track">${icon('next', { px: 15 })}<span>下一首</span></div>
      <div class="divider" style="margin:4px 6px;background:rgba(255,255,255,.1)"></div>
      <div class="pc-tray-item" data-act="toggle-desktop-lyrics">${icon('desktopLyrics', { px: 15 })}<span>桌面歌词${s.desktopLyrics ? '（已开启）' : ''}</span></div>
      <div class="pc-tray-item" data-act="open-companion-route" data-val="mini-player">${icon('miniPlayer', { px: 15 })}<span>迷你播放器</span></div>
      <div class="divider" style="margin:4px 6px;background:rgba(255,255,255,.1)"></div>
      <div class="pc-tray-item" data-act="close-tray-to-app">${icon('close', { px: 15 })}<span>退出托盘预览</span></div>
    </div>`;
  }

  function companionStageHtml(s, mode) {
    const isTrayRoute = s.route === 'tray';
    const isSmtcRoute = s.route === 'smtc';
    const showMini = mode === 'mini' || s.miniPlayerSetting || isTrayRoute || isSmtcRoute;
    const showDl = mode === 'lyrics' || s.desktopLyrics || isTrayRoute;
    return `<div class="pc-desktop-stage" data-nav="${esc(s.navStyle)}">
      <div class="pc-stage-hint row gap12" style="pointer-events:auto">
        <span>${esc(mode === 'mini' ? 'Lilt 迷你播放器 · 独立置顶伴随窗（模拟桌面背景，无外部素材）' : mode === 'lyrics' ? 'Lilt 桌面歌词 · 独立置顶伴随窗（可切换锁定/悬停解锁）' : 'Windows 托盘 / SMTC / 伴随窗示意场景')}</span>
        ${mode === 'mini' ? `<label class="row gap6" style="font-size:11px;cursor:pointer"><input type="checkbox" ${s.miniNativeCaption ? 'checked' : ''} data-act="mini-native-caption-toggle">显示实测 Win11 白标题条</label>` : ''}
        ${mode === 'lyrics' ? `<label class="row gap6" style="font-size:11px;cursor:pointer"><input type="checkbox" ${s.companionHoverUnlock ? 'checked' : ''} data-act="dl-hover-unlock-toggle">锁定态显示解锁胶囊</label>` : ''}
        <button type="button" class="btn btn-sm btn-tonal" data-act="pc-stage-back-main">返回主窗口</button>
      </div>
      ${showDl ? desktopLyricsWindowHtml(s) : ''}
      ${showMini ? `<div class="pc-mini-win-wrap">${miniPlayerWindowHtml(s)}</div>` : ''}
      <div class="pc-taskbar">
        <div class="tb-task-ico">⊞</div>
        <div class="tb-task-ico" style="border-radius:16px;width:92px;justify-content:flex-start;padding-left:10px;font-size:11px;color:#B9C2CC">🔍 搜索</div>
        <div class="tb-task-ico">📁</div>
        <div class="tb-task-ico lilt" data-act="pc-stage-back-main" title="Lilt">${icon('music', { px: 18, filled: true })}</div>
        <div class="tb-task-ico">🌐</div>
      </div>
      <div class="pc-tray-icons">
        <button type="button" data-act="toggle-tray" title="系统托盘" style="background:none;color:#E8EEF5;padding:4px;border-radius:4px">${icon('chevronUp', { px: 14 })}</button>
        <button type="button" data-act="toggle-smtc" title="媒体控制 SMTC" style="background:none;color:#E8EEF5;padding:4px">${icon('music', { px: 15 })}</button>
        <span style="font-size:12px">🔊  WLAN</span>
      </div>
      <div class="pc-clock" data-act="toggle-smtc"><span>23:59</span><span style="font-size:10px;color:#C7CDD6">2026/12/24</span></div>
      ${(s.trayOpen || isTrayRoute) ? trayFlyoutHtml(s) : ''}
      ${(s.smtcOpen || isSmtcRoute) ? smtcPopoverHtml(s) : ''}
    </div>`;
  }

  // ---- Onboarding & scan feedback ----
  function onboardingHtml(s, mode) {
    const folderPathTxt = (s.libraryRoots[0] && s.libraryRoots[0].path) || 'C:\\Music';
    let iconName = 'folder', title = '', body = '', actions = '', extra = '';
    if (mode === 'scanning') {
      title = L(s, 'Finding your music', '正在查找你的音乐');
      body = L(s, 'Scanning your library folders. You can keep browsing while the scan runs.', '正在扫描曲库文件夹。扫描在后台进行，你可以继续浏览其他页面。');
      extra = `<div style="margin:18px auto 8px;max-width:420px;height:6px;border-radius:6px;background:var(--surface-hi);overflow:hidden"><div style="width:58%;height:100%;background:var(--accent)"></div></div><div class="muted b12">${esc(L(s, 'Audio files checked: ', '已检查音频文件：'))}<b class="mono accent">31</b></div>`;
      actions = `<div class="row gap8 wrap" style="justify-content:center;margin-top:18px">${btn(L(s, 'Hide progress', '隐藏进度'), 'ghost', 'pc-nav', { data: { route: 'folders' } })}${btn(L(s, 'Show details', '查看详情'), 'text', 'onboarding-detail-demo')}</div>`;
    } else if (mode === 'error') {
      iconName = 'warning';
      title = L(s, 'The scan could not finish', '扫描未能完成');
      body = L(s, 'Check that your music drive is connected and its folders are readable, then retry. Your personal data has been kept.', '请确认音乐所在磁盘已连接、文件夹可读取，再重新扫描。你的个人数据已保留。');
      actions = `<div class="row gap8 wrap" style="justify-content:center;margin-top:18px">${btn(L(s, 'Retry', '重试'), 'primary', 'rescan-pc-demo', { icon: 'refresh' })}${btn(L(s, 'Dismiss', '收起'), 'ghost', 'pc-nav', { data: { route: 'folders' } })}</div>`;
    } else if (mode === 'empty-found') {
      iconName = 'music';
      title = L(s, 'No playable music found', '未找到可播放的音乐');
      body = L(s, 'The selected folders may be empty or excluded by your scan rules. Add a music folder, or check the folder and minimum-duration rules.', '所选文件夹可能没有音频，或被扫描规则过滤。请添加音乐文件夹，或检查文件夹与最短时长规则。');
      actions = `<div class="row gap8 wrap" style="justify-content:center;margin-top:18px">${btn(L(s, 'Add music folder', '添加音乐文件夹'), 'primary', 'pc-add-folder-demo', { icon: 'add' })}${btn(L(s, 'Check scan rules', '检查扫描规则'), 'ghost', 'pc-open-scan-rules')}</div>`;
    } else {
      // fresh
      title = L(s, 'Start with your music', '从你的音乐开始');
      body = L(s, 'Choose a folder with local audio files. Lilt reads it on this device; your music files stay where they are.', '选择存放本地音频的文件夹。Lilt 只在本机读取，音乐文件保留在原来的位置。');
      extra = `<div class="card" style="max-width:440px;margin:18px auto 0;text-align:left;padding:12px 14px;background:var(--surface-hi)"><div class="row gap8">${icon('folder', { px: 20, color: 'var(--accent)' })}<div class="grow"><div class="b12" style="font-weight:600">${esc(L(s, 'Library folders', '曲库文件夹'))}</div><div class="mono muted" style="font-size:10.5px;margin-top:2px;word-break:break-all">${esc(folderPathTxt)}</div></div><span class="tag neutral">${s.libraryRoots.length}</span></div></div>`;
      actions = `<div class="row gap8 wrap" style="justify-content:center;margin-top:20px">${btn(L(s, 'Add music folder', '添加音乐文件夹'), 'primary', 'pc-add-folder-demo', { icon: 'add' })}${btn(L(s, 'Rescan', '重新扫描'), 'ghost', 'rescan-pc-demo', { icon: 'refresh' })}</div>`;
    }
    return `<div class="pc-onboard-card">
      <div style="width:72px;height:72px;border-radius:50%;background:var(--accent-soft);color:var(--accent);margin:0 auto 16px;display:flex;align-items:center;justify-content:center">${icon(iconName, { px: 34 })}</div>
      <div class="serif-title" style="font-size:24px;font-weight:600">${esc(title)}</div>
      <div class="muted" style="font-size:13px;line-height:1.65;margin-top:8px;max-width:480px;margin-left:auto;margin-right:auto">${esc(body)}</div>
      ${extra}${actions}
    </div>`;
  }

  function scanBannerHtml(s) {
    if (s.scanState !== 'scanning') return '';
    return `<div class="pc-scan-banner">${icon('refresh', { px: 16, color: 'var(--accent)' }).replace('class="ico ', 'class="ico spin ')}<div class="grow"><div class="b12">${esc(L(s, `Checking audio files: ${s.scanSeen || 0} found`, `正在检查音频文件：已发现 ${s.scanSeen || 0}`))}</div><div class="muted b11">C:\\Music</div></div>${btn(L(s, 'Hide progress', '隐藏进度'), 'text', 'pc-hide-scan-banner', { sm: true })}</div>`;
  }

  function settingsOrDetailOrPage(s, baseRoute) {
    switch (baseRoute) {
      case 'folders': return foldersPageHtml(s);
      case 'playlists': return playlistsPageHtml(s);
      case 'songs': return songListPageHtml(s, { tracks: Store.visibleTracks(), title: L(s, 'Songs', '歌曲'), ctx: 'songs', emptyIcon: 'music', emptyTitle: L(s, 'Nothing here yet', '这里还没有歌曲') });
      case 'favorites': {
        const favs = Store.visibleTracks().filter((t) => t.favorite);
        return songListPageHtml(s, { tracks: favs, favorites: true, title: L(s, 'Favorites', '我喜欢'), ctx: 'favorites', emptyIcon: 'heart', emptyTitle: L(s, 'No favorites yet', '还没有喜欢的歌曲'), emptyBody: L(s, 'Tap the heart beside a song to save it here.', '点击歌曲旁的心形即可收藏到这里。') });
      }
      case 'albums': return albumsPageHtml(s);
      case 'artists': return artistsPageHtml(s);
      case 'queues': return queuesPageHtml(s);
      case 'leaderboard': return leaderboardPageHtml(s);
      case 'recent': {
        const sorted = Store.visibleTracks().slice().sort((a, b) => b.dateAdded - a.dateAdded || D.cmpText(a.title, b.title));
        return songListPageHtml(s, { tracks: sorted, preSorted: sorted, title: L(s, 'Recently added', '最近添加'), sub: `${s.lang === 'zh' ? `${sorted.length} 首` : `${sorted.length} tracks`}  ·  ${L(s, 'Newest files in the library.', '曲库中最新加入的文件。')}`, ctx: 'recent', sortOverride: 'date_added', emptyIcon: 'clock' });
      }
      case 'history': return historyPageHtml(s);
      case 'bookmarks': return bookmarksPageHtml(s);
      case 'equalizer': return equalizerPageHtml(s);
      case 'settings': return pcSettingsHtml(s);
      case 'album-detail': return albumDetailHtml(s);
      case 'artist-detail': return artistDetailHtml(s);
      case 'playlist-detail': return playlistDetailHtml(s);
      case 'queue-detail': return queueDetailHtml(s);
      case 'missing': return `<div class="pc-set-card">${renderMissingInline(s)}</div>`;
      default: return foldersPageHtml(s);
    }
  }

  function renderMissingInline(s) {
    return `<div class="pc-set-card-title">${esc(L(s, 'Missing files', '失效文件'))}</div>` + s.missingEntries.map((m) => `<div class="row-between" style="padding:10px 0;border-bottom:1px solid var(--border)"><div><b class="b12">${esc(m.title)}</b><div class="muted b11 mono">${esc(m.path)}</div></div>${btn(L(s, 'Locate…', '定位…'), 'ghost', 'open-relink-missing', { sm: true, data: { mid: m.id } })}</div>`).join('') + `<div style="margin-top:10px">${btn(L(s, 'Back', '返回'), 'ghost', 'back', { sm: true })}</div>`;
  }

  function renderPcBaseline(s) {
    // Companion standalone stage routes
    if (s.route === 'mini-player') return `<div class="pc-b" data-route="mini-player">${companionStageHtml(s, 'mini')}</div>`;
    if (s.route === 'desktop-lyrics') return `<div class="pc-b" data-route="desktop-lyrics">${companionStageHtml(s, 'lyrics')}</div>`;
    if (s.route === 'tray' || s.route === 'smtc') return `<div class="pc-b" data-route="${s.route}">${companionStageHtml(s, 'system')}</div>`;
    if (s.route === 'player') return `<div style="position:relative;width:100%;height:100%;overflow:hidden">${`<div class="pc-titlebar"><span class="tb-logo">${icon('musicNote', { px: 12, filled: true })}</span><span class="tb-name">Lilt</span><span class="tb-sub">${esc(L(s, 'LOCAL MUSIC', '本地音乐'))}</span><div class="tb-winbtns"><span>—</span><span>□</span><span>✕</span></div></div>`}${nowPlayingHtml(s)}</div>`;

    const compact = W_isCompact();
    const hasCustomWallpaper = s.pack === 'custom' && !!s.customWallpaper;

    // Base route when search is active (PC native keeps app.page and overlays search_page).
    let baseRoute = s.route;
    const isSearchView = !!s.searchQuery.trim() || s.route === 'search';
    if (s.route === 'search') baseRoute = s.navParams.underlyingRoute || 'folders';

    let contentHtml = '';
    if (s.route === 'onboarding') {
      contentHtml = onboardingHtml(s, s.navParams.onboard || 'fresh');
    } else if (s.route === 'empty-library') {
      contentHtml = onboardingHtml(s, 'empty-found');
    } else if (s.tracks.length === 0) {
      contentHtml = onboardingHtml(s, 'fresh');
    } else if (isSearchView) {
      contentHtml = `<div class="js-search-results-slot">${searchPageInnerHtml(s, s.searchQuery || s.navParams.query || 'a')}</div>`;
    } else {
      contentHtml = settingsOrDetailOrPage(s, baseRoute);
    }

    const selBar = (s.selected.length || s.selectionMode) && !s.modal ? U.pcSelectionBar(s.selected.length, s.lang, {
      allowRemove: s.route === 'playlist-detail', allowDelete: false,
    }).replace('data-act="sel-remove-from-container"', `data-act="sel-remove-from-container" data-pid="${esc(s.navParams.detailId || '')}"`) : '';

    // When selectionMode is on in Baseline PC rows show checkbox selection highlight (always drawn; clicking left circle toggles).
    const wallpaper = hasCustomWallpaper ? `<div class="pc-wallpaper-layer" style="background-image:url('${esc(s.customWallpaper)}')"></div>` : '';

    return `<div class="pc-b ${compact ? 'is-compact' : ''} ${hasCustomWallpaper ? 'has-custom-wallpaper' : ''}" data-route="${esc(s.route)}" data-pack="${esc(s.pack)}">
      ${wallpaper}
      <div class="pc-titlebar">
        <span class="tb-logo">${icon('musicNote', { px: 12, filled: true })}</span>
        <span class="tb-name">Lilt</span><span class="tb-sub">${esc(L(s, 'LOCAL MUSIC', '本地音乐'))}</span>
        <div class="tb-winbtns"><span title="最小化">—</span><span title="最大化">□</span><button type="button" class="close" data-act="pc-close-main-to-tray" title="关闭" style="width:44px;background:transparent;border:none;color:inherit">✕</button></div>
      </div>
      <div class="pc-b-body">
        ${sidebarHtml(s)}
        <div class="pc-main-col">
          ${topBarHtml(s)}
          <div class="pc-content" data-scroll-id="pc-main-content" style="padding:${compact ? '16px 18px 20px' : '18px var(--content-pad) 20px'}">
            ${scanBannerHtml(s)}
            ${contentHtml}
            ${selBar}
          </div>
          ${s.queueDrawer ? queueDrawerHtml(s) : ''}
        </div>
      </div>
      ${playerBarHtml(s)}
      ${s.desktopLyrics ? `<div class="pc-dl-inline-host" style="position:absolute;left:0;right:0;bottom:70px;z-index:80;pointer-events:none;display:flex;justify-content:center"><div style="pointer-events:auto;width:min(880px, 84vw)" class="pc-dl-inline-wrap">${desktopLyricsWindowHtml(s)}</div></div>` : ''}
    </div>`;
  }

  function searchPageInnerHtml(s, q) {
    const raw = searchPageHtml(s, q);
    const start = raw.indexOf('>') + 1;
    return raw.slice(start, raw.lastIndexOf('</div>'));
  }

  function W_isCompact() { return window.innerWidth < 900; }

  Store.registerRenderer('baseline', 'pc', renderPcBaseline);

  // PC Baseline Actions
  const pcActs = {
    'pc-nav': (el, ev, s) => {
      const r = el.dataset.route || el.dataset.val || 'folders';
      s.folderPath = '';
      s.searchQuery = '';
      s.navParams = {};
      Store.navigate(r, {}, { recordHistory: false });
    },
    'open-player': (el, ev, s) => {
      if (s.route !== 'player') { s.lastNonPlayerRoute = s.route; s.route = 'player'; Store.render({ full: true }); }
    },
    'close-player': (el, ev, s) => {
      s.route = s.lastNonPlayerRoute && s.lastNonPlayerRoute !== 'player' ? s.lastNonPlayerRoute : 'folders';
      Store.render({ full: true });
    },
    'pc-clear-search': () => { const s = Store.S; s.searchQuery = ''; const inp = document.getElementById('pc-top-search-input'); if (inp) inp.value = ''; Store.render({ full: true }); },
    'pc-browse-folders': () => { const s = Store.S; s.searchQuery = ''; Store.navigate('folders'); },
    'pc-search-group': (el, ev, s) => {
      s.searchGroup = el.dataset.val || 'all';
      // Re-render search results slot only (keep top search input & focus intact).
      const slot = document.querySelector('.js-search-results-slot');
      if (slot) { slot.innerHTML = searchPageInnerHtml(s, s.searchQuery); Store.syncPlaybackDom(true); }
      else Store.render({ full: true });
    },
    'pc-open-sort-menu': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect();
      Store.openMenu('sort', r, { align: 'left', x: r.left, y: r.bottom + 4 });
    },
    'open-theme-menu': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect();
      Store.openMenu('theme', r, { align: 'right' });
    },
    'pc-select-all-visible': (el, ev, s) => {
      const ids = (el.dataset.list || '').split(',').filter(Boolean);
      s.selectionMode = true;
      const allOn = ids.length > 0 && ids.every((id) => s.selected.includes(id));
      s.selected = allOn ? [] : ids.slice();
      Store.render({ full: true });
    },
    'pc-open-folder': (el, ev, s) => { s.folderPath = el.dataset.path || ''; s.selected = []; Store.render({ full: true }); },
    'pc-add-folder-demo': () => {
      const s = Store.S;
      const sample = { name: 'Live Recordings', path: 'D:\\Music\\Live Recordings' };
      if (!s.libraryRoots.some((r) => r.path === sample.path)) s.libraryRoots.push(sample);
      Store.toast(L(s, 'Folder added to library roots (UI state)', '已添加曲库文件夹（本地状态）'));
      Store.render({ full: true });
    },
    'pc-add-exclude-demo': (el, ev, s) => { const p = 'D:\\Music\\Live Recordings\\Short'; if (!s.excluded.includes(p)) s.excluded.push(p); Store.render({ full: true }); },
    'pc-add-include-demo': (el, ev, s) => { const p = 'C:\\Music\\华语'; if (!s.included.includes(p)) s.included.push(p); Store.render({ full: true }); },
    'pc-remove-rule': (el, ev, s) => {
      const p = el.dataset.path, arr = el.dataset.kind === 'exclude' ? s.excluded : s.included;
      const i = arr.indexOf(p); if (i >= 0) arr.splice(i, 1);
      Store.render({ full: true });
    },
    'pc-remove-root-prompt': (el, ev, s) => {
      Store.openModal('confirm', { title: L(s, 'Remove this folder?', '移除此文件夹？'), body: L(s, 'The files stay on disk. They leave the library view.', '文件仍在磁盘上，只会从曲库视图中移除。'), confirmLabel: L(s, 'Remove', '移除'), confirmKind: 'danger', confirmAct: 'pc-confirm-remove-root', confirmVal: el.dataset.path });
    },
    'pc-confirm-remove-root': (el, ev, s) => {
      s.libraryRoots = s.libraryRoots.filter((r) => r.path !== el.dataset.val);
      Store.toast(L(s, 'Folder removed from library view', '已从曲库视图移除文件夹'));
      Store.render({ full: true });
    },
    'rescan-pc-demo': (el, ev, s) => {
      s.scanState = 'scanning'; s.scanSeen = 0;
      Store.render({ full: true });
      setTimeout(() => { if (!Store.S) return; Store.S.scanState = 'done'; Store.S.scanSeen = Store.S.tracks.length; Store.S.lastScanTs = Math.floor(Date.now() / 1000); Store.render({ full: true }); Store.toast(L(Store.S, 'Rescan complete', '重新扫描完成')); }, 950);
    },
    'pc-hide-scan-banner': (el, ev, s) => { s.scanState = 'idle'; Store.render({ full: true }); },
    'onboarding-detail-demo': () => Store.toast(L(Store.S, 'Scanning folder: C:\\Music (simulated)', '正在扫描 C:\\Music（模拟）')),
    'pc-open-scan-rules': (el, ev, s) => { s.settingsTabPC = 'Library'; Store.navigate('settings'); },
    'pc-settings-tab': (el, ev, s) => { s.settingsTabPC = el.dataset.val; Store.render({ full: true }); },
    'pc-previous-btn': (el, ev, s) => { s.previousAlways = el.dataset.val === 'always'; Store.render({ full: true }); },
    'pc-folder-structure': (el, ev, s) => { s.folderHierarchical = el.dataset.val === 'hier'; Store.render({ full: true }); },
    'pc-fade-slider': (el, ev, s) => {
      const k = el.dataset.key, v = Number(el.value);
      s[k] = v; el.style.setProperty('--fill', `${(v / 5000) * 100}%`);
      document.querySelectorAll(`.js-setting-val-${k}`).forEach((n) => n.textContent = `${v} ms`);
    },
    'pc-dl-size-slider': (el, ev, s) => { s.desktopLyricSize = Number(el.value); Store.render({ full: true }); },
    'pc-lyric-color': (el, ev, s) => {
      const k = el.dataset.key; s[k] = el.value;
      if (k === 'desktopLyricPlayedColor') s.desktopLyricCustomPlayed = true; else s.desktopLyricCustomUnplayed = true;
      Store.render({ full: true });
    },
    'pc-reset-lyric-color': (el, ev, s) => {
      if (el.dataset.key === 'desktopLyricPlayedColor') { s.desktopLyricPlayedColor = '#7CFC00'; s.desktopLyricCustomPlayed = false; }
      else { s.desktopLyricUnplayedColor = '#87CEEB'; s.desktopLyricCustomUnplayed = false; }
      Store.render({ full: true });
    },
    'pc-min-dur-change': (el, ev, s) => { s.minDurationSec = Math.max(0, Math.min(120, Number(el.value) || 0)); },
    'test-output-demo': () => Store.toast(L(Store.S, 'Playing test tone on selected output (simulated)', '正在向所选输出设备播放试听音（模拟）')),
    'open-album-pc': (el, ev, s) => Store.navigate('album-detail', { detailId: el.dataset.name, albumName: el.dataset.name, artist: el.dataset.artist || '' }),
    'open-artist-pc': (el, ev, s) => Store.navigate('artist-detail', { detailId: el.dataset.name, artistName: el.dataset.name }),
    'open-playlist-detail-pc': (el, ev, s) => Store.navigate('playlist-detail', { detailId: Number(el.dataset.id) }),
    'open-queue-detail-pc': (el, ev, s) => Store.navigate('queue-detail', { detailId: Number(el.dataset.id) }),
    'pc-queue-more': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect();
      Store.openMenu('queue-card', r, { id: Number(el.dataset.id), x: r.right - 210, y: r.bottom + 2 });
    },
    'pc-add-ids-queue': (el, ev, s) => Store.addToQueue((el.dataset.keys || '').split(',').filter(Boolean)),
    'play-named-queue': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); Store.playNamedQueue(Number(el.dataset.qid || el.dataset.id)); },
    'pb-seek-strip': (el, ev) => {
      if (ev.clientX == null || !ev.clientX) return;
      const r = el.getBoundingClientRect();
      Store.seekFraction((ev.clientX - r.left) / Math.max(1, r.width));
    },
    'row-click-pc': (el, ev, s) => {
      if (ev.target.closest('button')) return;
      const key = el.dataset.key;
      // Left check circle is a separate button (toggle-select). Row body click plays or toggles in selectionMode.
      if (s.selectionMode) {
        if (s.selected.includes(key)) s.selected = s.selected.filter((x) => x !== key); else s.selected.push(key);
        Store.render({ full: true });
        return;
      }
      const list = el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : [key];
      const pos = Number(el.dataset.pos || 0);
      Store.playContext(list, pos, false);
    },
    'row-menu': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('song-row', r, { key: el.dataset.key, ctx: el.dataset.ctx || 'library', ctxId: el.dataset.ctxId || '' });
    },
    'remove-from-queue-item': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const key = el.dataset.key;
      const sIdx = s.queueIds.indexOf(key);
      if (s.route === 'queue-detail' && s.navParams.detailId) {
        const q = Store.findQueue(s.navParams.detailId);
        if (q) { q.songs = q.songs.filter((k) => k !== key); Store.render({ full: true }); return; }
      }
      if (sIdx >= 0) Store.removeFromLiveQueue(sIdx);
    },
    'pc-qd-remove': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      Store.removeFromLiveQueue(Number(el.dataset.idx));
      Store.render({ full: true });
    },
    'pc-goto-queues': (el, ev, s) => { s.queueDrawer = false; Store.navigate('queues'); },
    'set-stats-unit-val': (el, ev, s) => { s.statsUnit = el.dataset.val || 'auto'; Store.render({ full: true }); },
    'set-stats-range': (el, ev, s) => { s.statsRangeTab = el.dataset.val; Store.render({ full: true }); },
    'np-pane-tab': (el, ev, s) => { s.playerTabPC = el.dataset.val || 'lyrics'; Store.render({ full: true }); },
    'np-seek-range': (el, ev, s) => { Store.seekFraction(Number(el.value) / Number(el.max || 1000)); },
    'np-open-tags': (el, ev, s) => { Store.openModal('tag-editor', { keys: [s.currentId] }); },
    'np-toggle-desktop-lyrics': (el, ev, s) => { s.desktopLyrics = !s.desktopLyrics; Store.render({ full: true }); },
    'close-companion-to-player': (el, ev, s) => {
      s.desktopLyrics = false; s.miniPlayerSetting = false; s.route = 'player'; Store.render({ full: true });
    },
    'mini-win-close': (el, ev, s) => { s.miniPlayerSetting = false; s.route = 'folders'; Store.render({ full: true }); },
    'dl-win-close': (el, ev, s) => { s.desktopLyrics = false; if (s.route === 'desktop-lyrics') s.route = 'folders'; Store.render({ full: true }); },
    'pc-stage-back-main': (el, ev, s) => { s.route = s.lastNonPlayerRoute || 'folders'; s.trayOpen = false; s.smtcOpen = false; Store.render({ full: true }); },
    'close-tray-to-app': (el, ev, s) => { s.trayOpen = false; s.route = s.lastNonPlayerRoute || 'folders'; Store.render({ full: true }); },
    'pc-close-main-to-tray': (el, ev, s) => {
      s.trayOpen = true; s.lastNonPlayerRoute = s.route; s.route = 'tray'; Store.toast(L(s, 'Closed to system tray (simulated)', '已关闭到系统托盘（模拟）')); Store.render({ full: true });
    },
  };

  Store.registerActions(pcActs, 'pc:baseline');
  // Also expose generic pc shared fallbacks for R1 overrides to call if needed
  Store.pcBaselineHelpers = { songTableBlock, pageHeader, sortButtonHtml, sidebarHtml, topBarHtml, playerBarHtml, queueDrawerHtml, onboardingHtml, miniPlayerWindowHtml, desktopLyricsWindowHtml };
})();
