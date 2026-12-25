/* R1 Android "Lilt 声场" renderer — persistent 4-tab IA, floating mini player without QueueButton strip,
 * unified transport (mode left / prev-play-next center / heart right), 5 bottom actions incl. Tools sheet,
 * library capsules (first 4 visible), row left-swipe, queues hub (live vs named N/20), cover hero details. */
(function () {
  'use strict';
  const D = window.LiltData, U = window.LiltUI, I = window.LiltIcons, Store = window.LiltStore, R1 = window.LiltR1;
  const { esc, fmtDur, rgba, mix } = D;
  const icon = (name, o) => I.icon(name, o);
  function L(s, en, zh) { return s.lang === 'zh' ? zh : en; }

  const B = Store._m3bScreens || {};

  const iconBtn = (o) => U.iconBtn(o);

  function mBtn(o) {
    return `<button type="button" class="r1-m-icon-btn ${o.cls || ''}" style="${o.color ? 'color:' + o.color + ';' : ''}" data-act="${esc(o.act || '')}"${U.dataAttrs(o.data || {})} aria-label="${esc(o.title || '')}" title="${esc(o.title || '')}"${o.disabled ? ' disabled' : ''}>${icon(o.icon, { style: 'm3', px: o.px || 23, filled: o.filled })}</button>`;
  }

  function statusBarR1(s, onDark = false) {
    const col = onDark ? '#fff' : 'var(--text)';
    return `<div class="r1-m-status" style="color:${col}">
      <span>${esc(s.clockTime || '3:41')}</span>
      <span class="s-icons"><span>▲  WiFi</span><span style="border:1.2px solid currentColor;border-radius:3px;padding:0 3px;font-size:10px">86</span></span>
    </div>`;
  }

  function navBarR1(s) {
    if (s.navStyle === '3btn') {
      return `<div class="r1-m-navbar" data-nav="3btn">
        <button type="button" data-act="back" aria-label="返回">◁</button>
        <button type="button" data-act="android-home-press" aria-label="主屏幕">○</button>
        <button type="button" data-act="android-recents-press" aria-label="最近任务">□</button>
      </div>`;
    }
    return `<div class="r1-m-navbar" data-nav="gesture"><span class="g-pill"></span></div>`;
  }

  // R1 mini player: floating rounded card, right [mode][play circle][heart], left/right swipe strip with preview.
  function r1MiniFloatHtml(s, opts = {}) {
    const tr = Store.currentTrack();
    if (!tr) return '';
    const m = D.modeMeta(s.mode, s.lang);
    const modeCol = s.mode === 'sequential' ? 'var(--muted)' : 'var(--accent)';
    const q = Store.liveQueueIds();
    const qi = Math.max(0, q.indexOf(s.currentId));
    const prevT = qi > 0 ? Store.track(q[qi - 1]) : (s.previousAlways || s.position > 10 || s.mode !== 'sequential' ? tr : null);
    const nextT = q.length ? Store.track(q[(qi + 1) % q.length]) : null;
    const pct = ((s.position / (tr.duration || 1)) * 100).toFixed(2);

    const stripInfo = (song, tag) => `<div style="min-width:0;flex:1"><div class="r1-mini-title">${tag ? `<span style="color:var(--accent);font-size:10px;margin-right:4px">${esc(tag)}</span>` : ''}${esc(song.title)}</div><div class="r1-mini-artist">${esc(song.artist)}</div></div>`;

    return `<div class="r1-mini-wrap" data-r1-mini="1">
      <div class="r1-mini-float" style="background:${opts.legacy ? 'var(--surface)' : 'var(--surface-hi)'};border-radius:${opts.legacy ? '20px 20px 0 0' : '22px'}">
        <div class="r1-mini-topline"><i class="js-progress-fill" style="width:${pct}%"></i></div>
        <div class="r1-mini-inner">
          <div class="r1-mini-strip-viewport js-mini-swipe" data-act="r1-open-player" role="button" aria-label="${esc(tr.title)}" title="${esc(L(s, 'Swipe left/right to switch track', '左右滑动切换歌曲，点击打开播放页'))}">
            <div class="mini-strip r1-mini-strip js-mini-cur-strip">${U.coverHtml(tr, { size: 44, radius: 11, mode: 'android' })}${stripInfo(tr, '')}</div>
            ${prevT ? `<div class="mini-strip mini-strip-abs js-mini-neighbor-prev" style="transform:translateX(-100%);opacity:0">${U.coverHtml(prevT, { size: 44, radius: 11, mode: 'android' })}${stripInfo(prevT, L(s, 'Previous', '上一首'))}</div>` : ''}
            ${nextT ? `<div class="mini-strip mini-strip-abs js-mini-neighbor-next" style="transform:translateX(100%);opacity:0">${U.coverHtml(nextT, { size: 44, radius: 11, mode: 'android' })}${stripInfo(nextT, L(s, 'Next', '下一首'))}</div>` : ''}
          </div>
          <div class="r1-mini-ctrls">
            <button type="button" class="r1-m-icon-btn" style="width:40px;height:40px" data-act="cycle-mode" title="${esc(m.label)}" aria-label="${esc(m.label)}">${icon(m.icon, { style: 'm3', px: 21, color: modeCol })}</button>
            <button type="button" class="r1-mini-play-circle" data-act="toggle-play" aria-label="${esc(L(s, 'Play or pause', '播放或暂停'))}" title="${esc(L(s, 'Play or pause', '播放或暂停'))}">${icon(s.playing ? 'pause' : 'play', { style: 'm3', filled: true, px: 22 })}</button>
            <button type="button" class="r1-heart-btn ${tr.favorite ? 'is-fav' : ''}" style="width:40px;height:40px" data-act="toggle-favorite" data-key="${esc(tr.id)}" aria-label="${esc(L(s, 'Favorite', '收藏'))}">${U.heartSvg(tr.favorite, 22)}</button>
          </div>
        </div>
      </div>
    </div>`;
  }

  // Legacy QueueButton pill for R1 iaMode='legacy' comparison (native QueueButton strip).
  function legacyQueueButtonHtml(s) {
    if (!s.queueIds.length) return '';
    return `<div style="padding:0 12px;background:transparent;flex:none"><div class="m3-queue-btn" data-act="open-queue-sheet" style="margin:4px 0;height:37px">
      ${icon('queue', { style: 'm3', px: 19, color: 'var(--accent)' })}<span class="qb-label">${esc(L(s, 'Playback queue', '播放队列'))}</span><span class="qb-count">${esc(D.tracksLabel(s.queueIds.length, s.lang))}</span>
    </div></div>`;
  }

  const TAB_ITEMS = [
    { id: 'home', icon: 'home', zh: '首页', en: 'Home' },
    { id: 'library', icon: 'library', zh: '曲库', en: 'Library' },
    { id: 'search', icon: 'search', zh: '搜索', en: 'Search' },
    { id: 'queues-hub', icon: 'queue', zh: '队列', en: 'Queues' },
  ];

  function bottomTabBarHtml(s, activeId) {
    return `<div class="r1-m-tabbar" role="tablist">${TAB_ITEMS.map((t) => {
      const on = activeId === t.id;
      return `<button type="button" class="r1-m-tab ${on ? 'active' : ''}" role="tab" aria-selected="${on}" data-act="r1-tab" data-val="${t.id}">
        <span class="t-pill">${icon(t.icon, { style: 'm3', px: 21 })}</span><span>${esc(L(s, t.en, t.zh))}</span>
      </button>`;
    }).join('')}</div>`;
  }

  function r1SelFloatBarHtml(s, listIds) {
    const n = s.selected.length;
    const list = s.selected.map((id) => Store.track(id)).filter(Boolean);
    const allFav = list.length > 0 && list.every((t) => t.favorite);
    const allSelected = listIds && listIds.length > 0 && listIds.every((id) => s.selected.includes(id));
    return `<div class="r1-sel-bar-float">
      ${mBtn({ icon: 'close', act: 'cancel-selection', title: L(s, 'Cancel', '取消多选') })}
      <span class="s-cnt">${n} ${esc(L(s, 'selected', '项已选'))}</span>
      ${mBtn({ icon: 'heart', act: 'r1-batch-fav', title: L(s, 'Favorite', '收藏'), color: allFav ? D.FAV_RED : 'var(--text)', filled: allFav })}
      ${mBtn({ icon: 'queue', act: 'r1-batch-queue', title: L(s, 'Add to queue', '加入队列') })}
      ${mBtn({ icon: 'playlistAdd', act: 'open-add-to-playlist-sel', title: L(s, 'Add to playlist', '加入歌单') })}
      <button type="button" class="m3-sel-text-btn" data-act="r1-batch-toggle-all" data-list="${esc((listIds || []).join(','))}">${esc(allSelected ? L(s, 'None', '全不选') : L(s, 'All', '全选'))}</button>
    </div>`;
  }

  // Bottom stack builder for R1 mobile pages
  function bottomStackR1(s, opts = {}) {
    // opts: { tab: 'home'|'library'|'search'|'queues-hub'|null, listIds: [], allowMini: bool, legacyMode: bool }
    const children = [];
    if (s.selectionMode || s.selected.length) {
      children.push(r1SelFloatBarHtml(s, opts.listIds || []));
    } else if (opts.allowMini !== false && Store.currentTrack()) {
      if (opts.legacyMode) {
        children.push(`<div style="background:var(--surface);border-radius:22px 22px 0 0;padding-top:0">${legacyQueueButtonHtml(s)}</div>`);
        // Render mini directly without outer wrapper radius override:
        children.push(r1MiniFloatHtml(s, { legacy: true }).replace('class="r1-mini-wrap"', 'class="r1-mini-wrap" style="padding:0"').replace('border-radius:20px 20px 0 0', 'border-radius:22px 22px 0 0'));
      } else {
        children.push(r1MiniFloatHtml(s, {}));
      }
    }
    if (opts.tab && !opts.legacyMode) children.push(bottomTabBarHtml(s, opts.tab));
    children.push(navBarR1(s));
    return `<div class="r1-m-bottom-stack">${children.join('')}</div>`;
  }

  // ---- R1 Home (local data dashboard + 8-grid shortcuts) ----
  function homeR1Html(s) {
    const vis = Store.visibleTracks();
    const st = D.listenStatsForDays(s.listenDays || {});
    const today = st.today, wk = st.week;
    const favCount = s.tracks.filter((t) => t.favorite).length;
    const recent = s.historyKeys.map((id) => Store.track(id)).filter(Boolean).slice(0, 10);
    const most = vis.slice().sort((a, b) => b.playCount - a.playCount).slice(0, 4);
    const activeQ = Store.findQueue(s.activeQueueId);

    const g8 = (ico, label, act, data) => `<button type="button" class="r1-m-g8-card" data-act="${act}"${U.dataAttrs(data || {})}>
      <span class="r1-m-g8-ico">${icon(ico, { style: 'm3', px: 20 })}</span><span class="r1-m-g8-label">${esc(label)}</span>
    </button>`;

    const listIdsAll = vis.map((t) => t.id).join(',');

    return `<div class="r1-m-body">
      <div class="r1-m-topbar">
        <div class="grow"><div class="r1-m-title-xl">${esc(L(s, 'Lilt Soundfield', 'Lilt 声场'))}</div><div class="r1-m-sub">${esc(L(s, 'Good evening · local music, your way', '晚上好 · 本地音乐，你的节奏'))}</div></div>
        ${mBtn({ icon: 'settings', act: 'navigate', data: { route: 'settings' }, title: L(s, 'Settings', '设置') })}
      </div>
      <div class="r1-m-scroll r1-m-pad" data-scroll-id="r1-home-scroll">
        <div class="r1-m-hero-stats" data-act="r1-goto-lib-tab" data-tab="leaderboard" role="button">
          <div class="row-between"><span class="muted b12">${esc(L(s, 'Today listening', '今日听歌'))}</span><span class="accent b12" style="font-weight:600">${esc(L(s, 'Stats →', '排行榜 →'))}</span></div>
          <div class="r1-m-hero-big">${esc(D.fmtTotal(today, s.lang))}</div>
          <div class="r1-m-stats-subgrid">
            <div class="r1-m-stats-subbox"><div class="k">${esc(L(s, 'Last 7 days', '近 7 天'))}</div><div class="v">${esc(D.fmtTotal(wk, s.lang))}</div></div>
            <div class="r1-m-stats-subbox"><div class="k">${esc(L(s, 'Library', '本地曲库'))}</div><div class="v">${vis.length} ${esc(L(s, 'songs', '首'))} · ${s.playlists.length} ${esc(L(s, 'lists', '单'))}</div></div>
          </div>
        </div>

        <div class="r1-m-grid8">
          ${g8('heart', L(s, 'Favorites', '我喜欢'), 'r1-goto-lib-tab', { tab: 'favorites' })}
          ${g8('playlists', L(s, 'Playlists', '歌单'), 'r1-goto-lib-tab', { tab: 'playlists' })}
          ${g8('folder', L(s, 'Folders', '文件夹'), 'r1-goto-lib-tab', { tab: 'folders' })}
          ${g8('clock', L(s, 'Recent', '最近添加'), 'r1-goto-lib-tab', { tab: 'recent' })}
          ${g8('leaderboard', L(s, 'Top played', '排行榜'), 'r1-goto-lib-tab', { tab: 'leaderboard' })}
          ${g8('history', L(s, 'History', '历史'), 'r1-goto-lib-tab', { tab: 'history' })}
          ${g8('bookmark', L(s, 'Bookmarks', '书签'), 'r1-goto-lib-tab', { tab: 'bookmarks' })}
          ${g8('equalizer', L(s, 'EQ', '均衡器'), 'r1-goto-eq')}
        </div>

        <div class="r1-m-sec-head"><span class="r1-m-sec-title">${esc(L(s, 'Quick play', '快速播放'))}</span></div>
        <div class="row gap8" style="padding-bottom:2px">
          <button type="button" class="r1-m-btn-pill primary" data-act="play-context-all" data-list="${listIdsAll}">${icon('play', { style: 'm3', px: 19, filled: true })}<span>${esc(L(s, 'Play all', '播放全部'))}</span></button>
          <button type="button" class="r1-m-btn-pill tonal" data-act="shuffle-context" data-list="${listIdsAll}">${icon('shuffle', { px: 18 })}<span>${esc(L(s, 'Shuffle', '随机播放'))}</span></button>
        </div>

        ${recent.length ? `<div class="r1-m-sec-head"><span class="r1-m-sec-title">${esc(L(s, 'Recently played', '最近播放'))}</span><button type="button" class="r1-m-more-link" data-act="r1-goto-lib-tab" data-tab="history">${esc(L(s, 'All', '全部'))}</button></div>
          <div class="r1-m-shelf">${recent.map((t) => `<div class="r1-m-shelf-card" data-act="r1-play-from-list" data-key="${esc(t.id)}" data-list="${recent.map((x) => x.id).join(',')}" role="button" tabindex="0">
            ${U.coverHtml(t, { size: 124, radius: 16, mode: 'android' })}
            <div class="r1-m-shelf-name" style="color:${t.id === s.currentId ? 'var(--accent)' : 'var(--text)'}">${esc(t.title)}</div><div class="r1-m-shelf-sub">${esc(t.artist)}</div>
          </div>`).join('')}</div>` : ''}

        ${activeQ ? `<div class="r1-m-sec-head"><span class="r1-m-sec-title">${esc(L(s, 'Your queues', '你的队列'))}</span><button type="button" class="r1-m-more-link" data-act="r1-tab" data-val="queues-hub">${esc(L(s, `${s.namedQueues.length}/20`, `${s.namedQueues.length}/20`))}</button></div>
          <div class="r1-m-queue-card" data-act="open-queue-detail-r1" data-id="${activeQ.id}" role="button">
            <div class="row-between"><b class="b13 ellip grow" style="max-width:210px">${esc(activeQ.name)}</b><span class="r1-m-nq-badge">${s.namedQueues.length}/20</span></div>
            <div class="muted b12" style="margin-top:5px">${esc(D.tracksLabel(activeQ.songs.length, s.lang))} · ${s.rememberQueuePositions ? `${L(s, 'resume', '续播')} ${fmtDur(activeQ.positionSec || 0)}` : ''}</div>
          </div>` : ''}

        ${most.length ? `<div class="r1-m-sec-head"><span class="r1-m-sec-title">${esc(L(s, 'Top played', '常听排行'))}</span><button type="button" class="r1-m-more-link" data-act="r1-goto-lib-tab" data-tab="leaderboard">${esc(L(s, 'All', '全部'))}</button></div>
          <div style="margin:0 -8px">${most.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, playing: s.playing, index: i, listIds: most.map((x) => x.id).join(','), subtitle: `${L(s, `Played ${t.playCount}×`, `播放 ${t.playCount} 次`)} · ${t.artist}`, ctx: 'home' })).join('')}</div>` : ''}

        <div class="r1-m-sec-head"><span class="r1-m-sec-title">${esc(L(s, 'Online & links', '在线与链接'))}</span></div>
        <div class="r1-m-queue-card" data-act="navigate" data-route="quark-finder" style="margin-bottom:8px">
          <div class="row gap12">${icon('globe', { style: 'm3', px: 22, color: 'var(--accent)' })}<div class="grow" style="min-width:0"><div class="b13" style="font-weight:600">${esc(L(s, 'Quark link finder & local decoder', '夸克链接找歌与本地解码'))}</div><div class="muted" style="font-size:11.5px;margin-top:3px;line-height:1.4">${esc(L(s, 'Third-party gequbao page loads network only inside that page. Paste-link decode is offline.', '仅进入该页会加载第三方歌曲宝网页；粘贴链接解码不联网。'))}</div></div>${icon('chevronRight', { px: 18, color: 'var(--muted)' })}</div>
        </div>
        <div style="height:14px"></div>
      </div>
    </div>`;
  }

  // ---- R1 Library with capsules: first 4 visible (Songs / Albums / Artists / Favorites) ----
  const R1_LIB_CAPS = [
    { id: 'songs', zh: '歌曲', en: 'Songs' },
    { id: 'albums', zh: '专辑', en: 'Albums' },
    { id: 'artists', zh: '艺术家', en: 'Artists' },
    { id: 'favorites', zh: '我喜欢', en: 'Favorites' },
    { id: 'playlists', zh: '歌单', en: 'Playlists' },
    { id: 'folders', zh: '文件夹', en: 'Folders' },
    { id: 'recent', zh: '最近添加', en: 'Recent' },
    { id: 'leaderboard', zh: '排行榜', en: 'Top played' },
    { id: 'history', zh: '历史', en: 'History' },
    { id: 'bookmarks', zh: '书签', en: 'Bookmarks' },
  ];

  function libraryR1Html(s, tab) {
    const vis = Store.visibleTracks();
    let innerHtml = '', countText = '', listIds = [];

    if (tab === 'songs') {
      const list = Store.sortedTracks(vis, false);
      listIds = list.map((t) => t.id);
      countText = D.songsLabel(list.length, s.lang);
      innerHtml = list.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, selected: s.selected.includes(t.id), selectionMode: s.selectionMode, playing: s.playing, index: i, listIds: listIds.join(','), ctx: 'library', swipe: true })).join('');
    } else if (tab === 'favorites') {
      const favs = Store.sortedTracks(vis.filter((t) => t.favorite), true);
      listIds = favs.map((t) => t.id);
      countText = D.songsLabel(favs.length, s.lang);
      innerHtml = favs.length ? favs.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, selected: s.selected.includes(t.id), selectionMode: s.selectionMode, playing: s.playing, index: i, listIds: listIds.join(','), ctx: 'favorites', swipe: true })).join('') : U.emptyState({ android: true, title: L(s, 'No favorites yet', '还没有喜欢的歌曲'), body: L(s, 'Tap the heart beside a song to save it here.', '点击歌曲旁的心形即可收藏到这里。') });
    } else if (tab === 'recent') {
      const list = vis.slice().sort((a, b) => b.dateAdded - a.dateAdded);
      listIds = list.map((t) => t.id); countText = D.songsLabel(list.length, s.lang);
      innerHtml = list.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, selected: s.selected.includes(t.id), selectionMode: s.selectionMode, playing: s.playing, index: i, listIds: listIds.join(','), ctx: 'recent', swipe: true })).join('');
    } else if (tab === 'leaderboard') {
      const list = vis.filter((t) => t.playCount > 0).sort((a, b) => b.playCount - a.playCount);
      listIds = list.map((t) => t.id); countText = D.songsLabel(list.length, s.lang);
      innerHtml = list.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, selected: s.selected.includes(t.id), selectionMode: s.selectionMode, playing: s.playing, index: i, listIds: listIds.join(','), subtitle: `${L(s, `${t.playCount} plays`, `播放 ${t.playCount} 次`)} · ${t.artist}`, ctx: 'leaderboard', swipe: true })).join('');
    } else if (tab === 'history') {
      const list = s.historyKeys.map((id) => Store.track(id)).filter(Boolean);
      listIds = list.map((t) => t.id); countText = L(s, `${list.length} plays`, `${list.length} 条记录`);
      innerHtml = list.length ? list.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, selected: s.selected.includes(t.id), selectionMode: s.selectionMode, index: i, listIds: listIds.join(','), ctx: 'history', swipe: true })).join('') : U.emptyState({ android: true, title: L(s, 'No playback history', '还没有播放历史') });
    } else if (tab === 'albums') {
      const albums = Store.getAlbums();
      countText = D.albumsLabel(albums.length, s.lang);
      const grid = (s.albumLayoutAndroid || 'grid') === 'grid';
      innerHtml = `<div class="m3-album-grid" style="padding-top:2px">${albums.map((a) => `<div class="m3-album-card" data-act="open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">${U.coverHtml({ androidAlbumId: a.albumId, title: a.name }, { size: 120, radius: 16, mode: 'android', style: 'width:100%;height:auto;aspect-ratio:1/1;border-radius:16px' })}<div class="m3-album-name">${esc(a.name)}</div><div class="m3-album-sub">${esc(a.artist)}</div></div>`).join('')}</div>`;
    } else if (tab === 'artists') {
      const artists = Store.getArtists();
      countText = L(s, `${artists.length} artists`, `${artists.length} 位艺术家`);
      innerHtml = artists.map((a) => `<div class="m3-folder-row" data-act="open-artist" data-name="${esc(a.name)}" style="border-radius:14px;padding:9px 10px">
        <div style="width:46px;height:46px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;font-size:17px;font-weight:700;flex:none">${esc(Array.from(a.name)[0])}</div>
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14.5px;font-weight:600">${esc(a.name)}</div><div class="muted" style="font-size:12px;margin-top:2px">${esc(L(s, `${a.albumCount} albums · ${a.songs.length} songs`, `${a.albumCount} 张专辑 · ${a.songs.length} 首`))}</div></div>
        ${icon('chevronRight', { px: 18, color: 'var(--muted)' })}
      </div>`).join('');
    } else if (tab === 'playlists') {
      countText = L(s, `${s.playlists.length} playlists`, `${s.playlists.length} 个歌单`);
      innerHtml = `<div class="row gap8" style="padding:2px 0 10px">
        <button type="button" class="r1-m-btn-pill tonal" style="height:36px;padding:0 14px;font-size:13px" data-act="open-new-playlist">${icon('add', { px: 17 })}<span>${esc(L(s, 'New playlist', '新建歌单'))}</span></button>
        <button type="button" class="r1-m-btn-pill tonal" style="height:36px;padding:0 14px;font-size:13px" data-act="import-m3u-demo">${icon('upload', { px: 16 })}<span>M3U</span></button>
      </div>` + (s.playlists.map((p) => `<div class="m3-pl-row" style="padding:8px 10px;border-radius:14px;background:var(--surface);margin-bottom:8px" data-act="open-playlist-detail" data-id="${p.id}">
        ${U.coverHtml(p.songs[0] ? Store.track(p.songs[0]) : { androidAlbumId: p.id }, { size: 50, radius: 12, mode: 'android' })}
        <div class="grow" style="min-width:0;margin-left:4px"><div class="ellip" style="font-size:14.5px;font-weight:600">${esc(p.name)}</div><div class="muted" style="font-size:12px;margin-top:2px">${esc(D.tracksLabel(p.songs.length, s.lang))}</div></div>
        ${icon('chevronRight', { px: 18, color: 'var(--muted)' })}
      </div>`).join('') || U.emptyState({ android: true, title: L(s, 'No playlists yet', '还没有歌单') }));
    } else if (tab === 'folders') {
      innerHtml = foldersBodyR1(s);
      countText = '';
    } else if (tab === 'bookmarks') {
      const entries = [];
      vis.forEach((t) => (t.bookmarks || []).forEach((b) => entries.push({ t, b })));
      countText = L(s, `${entries.length} bookmarks`, `${entries.length} 个书签`);
      innerHtml = entries.map(({ t, b }) => `<div class="m3-pl-row" style="background:var(--surface);border-radius:14px;margin-bottom:8px;padding:10px 12px" data-act="bookmark-seek-song" data-key="${esc(t.id)}" data-pos="${b.position}">
        <span style="color:var(--accent)">${icon('bookmark', { px: 22 })}</span>
        <div class="grow" style="min-width:0;margin-left:4px"><div class="ellip" style="font-size:14px;font-weight:500">${esc(b.note || L(s, `Bookmark ${fmtDur(b.position)}`, `书签 ${fmtDur(b.position)}`))}</div><div class="muted ellip" style="font-size:12px">${esc(t.title)}</div></div>
        <span class="mono accent b12">${fmtDur(b.position)}</span>
      </div>`).join('') || U.emptyState({ android: true, title: L(s, 'No bookmarks yet', '还没有书签') });
    }

    const showListControls = !['albums', 'artists', 'playlists', 'folders', 'bookmarks'].includes(tab);

    return `<div class="r1-m-body">
      <div class="r1-m-topbar">
        <div class="grow"><div class="r1-m-title-xl">${esc(L(s, 'Library', '曲库'))}</div></div>
        ${mBtn({ icon: 'search', act: 'r1-tab', data: { val: 'search' }, title: L(s, 'Search', '搜索') })}
        ${mBtn({ icon: 'settings', act: 'navigate', data: { route: 'settings' }, title: L(s, 'Settings', '设置') })}
      </div>
      <div class="r1-m-caps-row no-scrollbar" data-caps-bar="1">
        ${R1_LIB_CAPS.map((c) => `<button type="button" class="r1-m-cap ${tab === c.id ? 'selected' : ''}" data-act="r1-lib-cap" data-val="${c.id}" aria-selected="${tab === c.id}">${esc(L(s, c.en, c.zh))}</button>`).join('')}
      </div>
      ${showListControls ? `<div class="r1-m-toolbar-row">
        <span class="r1-m-count-txt">${esc(countText)}${s.selectionMode ? ` · ${esc(L(s, `Long-press or tap to select (${s.selected.length})`, `已选 ${s.selected.length} 首`))}` : ''}</span>
        <div class="row gap4">
          ${tab !== 'recent' && tab !== 'leaderboard' && tab !== 'history' ? `<button type="button" class="r1-m-icon-btn" style="width:38px;height:38px" data-act="open-sort-menu-r1" title="${esc(L(s, 'Sort', '排序'))}" aria-label="${esc(L(s, 'Sort', '排序'))}">${icon('sort', { style: 'm3', px: 20 })}</button>` : ''}
          ${listIds.length ? `<button type="button" class="r1-m-icon-btn" style="width:38px;height:38px;${s.selectionMode ? 'color:var(--accent);background:var(--accent-soft)' : ''}" data-act="toggle-selection-mode" title="${esc(L(s, 'Multi-select', '多选'))}" aria-label="${esc(L(s, 'Select songs', '多选歌曲'))}">${icon('checklist', { px: 20 })}</button>` : ''}
        </div>
      </div>` : ''}
      <div class="r1-m-scroll" data-scroll-id="r1-lib-scroll" style="padding:0 6px 16px">
        ${innerHtml}
      </div>
    </div>`;
  }

  function foldersBodyR1(s) {
    const tree = Store.getFolderTree();
    const fp = s.folderPath || '';
    const node = tree.nodes.get(fp) || tree.root;
    const children = node.children || [];
    const direct = fp ? Store.sortedTracks((node.direct || []).map((id) => Store.track(id)).filter(Boolean)) : [];
    const allHere = fp ? Store.tracksInFolder(fp) : Store.visibleTracks();
    return `<div style="padding:0 8px">
      <div class="row gap6 wrap b12" style="margin-bottom:10px">
        <span class="r1-m-nq-badge" data-act="r1-folder-go" data-path="" style="cursor:pointer">${esc(L(s, 'All folders', '全部目录'))}</span>
        ${fp ? fp.split('/').map((segName, i) => `<span class="muted">/</span><button type="button" class="btn btn-text btn-sm" style="padding:0 4px;height:22px;font-size:12px" data-act="r1-folder-go" data-path="${esc(fp.split('/').slice(0, i + 1).join('/'))}">${esc(segName)}</button>`).join('') : ''}
      </div>
      ${allHere.length ? `<div class="row gap8" style="margin-bottom:10px"><button type="button" class="r1-m-btn-pill primary" style="height:36px;font-size:13px" data-act="play-list-ids" data-list="${allHere.map((t) => t.id).join(',')}">${icon('play', { px: 16, filled: true })}<span>${esc(L(s, 'Play all', '全部播放'))}</span></button></div>` : ''}
      ${children.map((cp) => {
        const n = tree.nodes.get(cp);
        return `<div class="m3-pl-row" style="background:var(--surface);border-radius:14px;margin-bottom:8px;padding:10px 12px" data-act="r1-folder-go" data-path="${esc(cp)}">
          <div style="width:42px;height:42px;border-radius:11px;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;flex:none">${icon('folder', { style: 'm3', px: 24 })}</div>
          <div class="grow" style="min-width:0;margin-left:6px"><div class="ellip b13" style="font-weight:600">${esc(n.name)}</div><div class="muted b11" style="margin-top:2px">${esc(D.tracksLabel(n.totalCount, s.lang))} · ${fmtDur(n.totalDur)}</div></div>
          ${icon('chevronRight', { px: 18, color: 'var(--muted)' })}
        </div>`;
      }).join('')}
      ${direct.length ? `<div class="r1-m-sec-head"><span class="r1-m-sec-title" style="font-size:15px">${esc(L(s, 'Tracks here', '此处的歌曲'))}</span></div>${direct.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, index: i, listIds: direct.map((x) => x.id).join(','), ctx: 'folder' })).join('')}` : ''}
      ${!children.length && !direct.length ? U.emptyState({ android: true, title: L(s, 'This folder is empty', '此文件夹为空') }) : ''}
    </div>`;
  }

  // ---- R1 Queues Hub (bottom tab 4): 当前队列 | 命名队列 (N/20) ----
  function queuesHubR1Html(s) {
    const seg = s.queuesHubSeg || 'named';
    const qLive = Store.liveQueueIds();
    let body = '';
    if (seg === 'live') {
      body = `<div class="r1-m-pad" style="padding-bottom:14px">
        <div class="row-between" style="margin-bottom:8px">
          <span class="muted b12">${esc(L(s, `${qLive.length} tracks in live queue`, `当前队列 ${qLive.length} 首`))}</span>
          <div class="row gap4">
            ${s.queueIds.length ? `<button type="button" class="r1-m-more-link" data-act="r1-save-live-queue">${esc(L(s, 'Save as queue', '存为队列'))}</button>` : ''}
            ${qLive.length ? `<button type="button" class="r1-m-more-link" data-act="open-queue-sheet">${esc(L(s, 'Sheet', '弹层编辑'))}</button>` : ''}
          </div>
        </div>
        ${qLive.length ? qLive.map((id, i) => {
          const t = Store.track(id); if (!t) return '';
          const cur = id === s.currentId;
          return `<div class="r1-m-queue-card" style="padding:10px 12px;${cur ? 'border-color:var(--accent);background:var(--accent-soft)' : ''}" data-act="r1-live-idx-play" data-idx="${i}" role="button">
            <div class="row gap10">
              ${U.coverHtml(t, { size: 42, radius: 10, mode: 'android' })}
              <div class="grow" style="min-width:0"><div class="ellip b13" style="font-weight:${cur ? 700 : 500};color:${cur ? 'var(--accent)' : 'var(--text)'}">${esc(t.title)}</div><div class="muted ellip" style="font-size:11.5px;margin-top:2px">${esc(t.artist)}</div></div>
              ${iconBtn({ icon: 'close', size: 32, iconSize: 15, title: L(s, 'Remove', '移除'), act: 'r1-remove-live-idx', data: { idx: i } })}
            </div>
          </div>`;
        }).join('') : U.emptyState({ android: true, title: L(s, 'The queue is empty', '队列为空'), body: L(s, 'Play a song to build a queue.', '播放一首歌来建立队列。') })}
      </div>`;
    } else {
      const conflict = s.queueConflict === 'merge' ? L(s, 'Merge', '合并') : L(s, 'Replace', '替换');
      body = `<div class="r1-m-pad" style="padding-bottom:16px">
        <div class="r1-m-hero-stats" style="margin-bottom:12px;padding:14px 16px">
          <div class="row-between"><b class="b13">${esc(L(s, `Named queues ${s.namedQueues.length}/20`, `命名队列 ${s.namedQueues.length}/20`))}</b><span class="r1-m-nq-badge">${s.namedQueues.length <= 20 ? 'MAX 20' : '20+'}</span></div>
          <div class="muted b12" style="margin-top:6px;line-height:1.5">${esc(L(s, `Same name: ${conflict}. ${s.rememberQueuePositions ? 'Positions are remembered.' : 'Starts from song 1.'}`, `同名时：${conflict}。${s.rememberQueuePositions ? '每个队列记忆续播位置。' : '每次从第一首开始。'}`))}</div>
          <div class="row gap8" style="margin-top:12px">
            <button type="button" class="r1-m-btn-pill primary" style="height:36px;font-size:13px;padding:0 16px" data-act="open-new-queue">${icon('add', { px: 17 })}<span>${esc(L(s, 'New queue', '新建队列'))}</span></button>
            <button type="button" class="r1-m-btn-pill tonal" style="height:36px;font-size:13px;padding:0 14px" data-act="open-save-queue-prompt">${esc(L(s, 'Save current', '保存当前队列'))}</button>
          </div>
        </div>
        ${!s.namedQueues.length ? U.emptyState({ android: true, title: L(s, 'No queues yet', '还没有队列'), body: L(s, 'A queue is a snapshot of what you are playing. Save one before changing direction.', '队列是当前播放内容的快照。换方向之前，先存一个。') })
          : s.namedQueues.map((q) => {
            const isCur = String(q.id) === String(s.activeQueueId);
            return `<div class="r1-m-queue-card" style="${isCur ? 'border-color:var(--accent)' : ''}" data-act="open-queue-detail-r1" data-id="${q.id}" role="button">
              <div class="row-between"><div class="row gap6 grow" style="min-width:0">${isCur ? `<span class="m3-playing-tag">PLAYING</span>` : ''}<b class="b13 ellip">${esc(q.name)}</b></div>${mBtn({ icon: 'moreVert', act: 'queue-card-more', data: { id: q.id }, title: L(s, 'More', '更多') })}</div>
              <div class="muted b12" style="margin-top:4px">${esc(D.tracksLabel(q.songs.length, s.lang))} · ${s.rememberQueuePositions ? `${L(s, 'resume', '续播')} ${fmtDur(q.positionSec || 0)}` : ''}</div>
              <div class="row gap8" style="margin-top:10px">
                <button type="button" class="r1-m-btn-pill primary" style="height:34px;font-size:12.5px;padding:0 16px" data-act="play-named-queue" data-qid="${q.id}">${icon('play', { style: 'm3', px: 16, filled: true })}<span>${esc(L(s, 'Play', '播放'))}</span></button>
                <button type="button" class="r1-m-btn-pill tonal" style="height:34px;font-size:12.5px;padding:0 14px" data-act="r1-load-pl-into-q" data-qid="${q.id}">${esc(L(s, 'Load playlist', '装载歌单'))}</button>
              </div>
            </div>`;
          }).join('')}
      </div>`;
    }

    return `<div class="r1-m-body">
      <div class="r1-m-topbar">
        <div class="grow"><div class="r1-m-title-xl">${esc(L(s, 'Queues', '队列'))}</div><div class="r1-m-sub">${esc(L(s, `${s.namedQueues.length} of 20 named queues used`, `已使用 ${s.namedQueues.length}/20 个命名队列`))}</div></div>
        ${mBtn({ icon: 'add', act: 'open-new-queue', title: L(s, 'New queue', '新建队列') })}
      </div>
      <div class="r1-queue-seg-wrap">${U.seg([{ value: 'live', label: `${L(s, 'Current queue', '当前队列')}${s.queueIds.length ? ' (' + s.queueIds.length + ')' : ''}` }, { value: 'named', label: `${L(s, 'Named', '命名队列')} (${s.namedQueues.length}/20)` }], seg, 'r1-queues-seg')}</div>
      <div class="r1-m-scroll" data-scroll-id="r1-qhub-scroll">${body}</div>
    </div>`;
  }

  // ---- Unified cover-gradient Hero details on R1 Android ----
  function detailR1M(s) {
    const r = s.route;
    let title = '', kind = '', sub = '', songs = [], coverHtml = '', actionsExtra = '', pid = '';

    if (r === 'album-detail') {
      const name = s.navParams.albumName || s.navParams.detailName || s.navParams.detailId || '夜航西飞';
      songs = s.tracks.filter((t) => t.album === name);
      title = name; kind = L(s, 'Album', '专辑');
      sub = `${songs[0] ? songs[0].artist : ''} · ${D.songsLabel(songs.length, s.lang)} · ${fmtDur(songs.reduce((a, t) => a + t.duration, 0))}`;
      coverHtml = songs[0] ? U.coverHtml(songs[0], { size: 104, radius: 18, mode: 'android', shadow: '0 14px 30px rgba(0,0,0,.32)' }) : '';
    } else if (r === 'artist-detail') {
      const name = s.navParams.artistName || s.navParams.detailName || s.navParams.detailId || '林岚';
      songs = s.tracks.filter((t) => t.artist === name);
      const albs = Store.getAlbums(songs);
      title = name; kind = L(s, 'Artist', '艺术家');
      sub = `${L(s, `${albs.length} albums`, `${albs.length} 张专辑`)} · ${D.songsLabel(songs.length, s.lang)}`;
      coverHtml = `<div style="width:96px;height:96px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;font-size:36px;font-weight:700;flex:none">${esc(Array.from(name)[0] || '♪')}</div>`;
    } else if (r === 'playlist-detail') {
      const p = Store.findPlaylist(s.navParams.detailId || 101) || s.playlists[0];
      songs = p ? p.songs.map((id) => Store.track(id)).filter(Boolean) : [];
      title = p ? p.name : ''; kind = L(s, 'Playlist', '歌单'); pid = p ? p.id : '';
      sub = `${D.songsLabel(songs.length, s.lang)} · ${fmtDur(songs.reduce((a, t) => a + t.duration, 0))}${p && p.missing.length ? ` · ${p.missing.length} ${L(s, 'missing', '失效')}` : ''}`;
      coverHtml = songs[0] ? U.coverHtml(songs[0], { size: 104, radius: 18, mode: 'android' }) : '';
      actionsExtra = `${iconBtnR1('playlistAdd', L(s, 'Add songs', '添加歌曲'), 'open-add-songs', { pid })}${iconBtnR1('swapVert', L(s, 'Reorder', '调整顺序'), 'toggle-reorder', {})}${iconBtnR1('checklist', L(s, 'Select', '多选'), 'toggle-selection-mode', {})}${iconBtnR1('moreVert', L(s, 'More', '更多'), 'playlist-overflow', { id: pid })}`;
    } else {
      const q = Store.findQueue(s.navParams.detailId || s.activeQueueId) || s.namedQueues[0];
      songs = q ? q.songs.map((id) => Store.track(id)).filter(Boolean) : [];
      title = q ? q.name : ''; kind = L(s, 'Queue', '队列'); pid = q ? q.id : '';
      sub = `${D.tracksLabel(songs.length, s.lang)} · ${String(q && q.id) === String(s.activeQueueId) ? L(s, 'Active queue', '当前队列') : L(s, 'Saved queue', '已保存队列')}`;
      coverHtml = songs[0] ? U.coverHtml(songs[0], { size: 104, radius: 18, mode: 'android' }) : '';
      actionsExtra = `${iconBtnR1('swapVert', L(s, 'Reorder', '调整顺序'), 'toggle-reorder', {})}${iconBtnR1('moreVert', L(s, 'More', '更多'), 'queue-overflow', { id: pid })}`;
    }

    const ids = songs.map((t) => t.id).join(',');
    const hStyle = R1.heroGradientStyle(s, songs[0], title);
    const hero = `<div class="r1-m-hero" style="${hStyle}">
      <div class="r1-m-hero-inner" style="--text:#F8F3EE;--muted:rgba(248,243,238,.76);color:#F8F3EE">
        <div class="r1-m-hero-top">
          ${mBtn({ icon: 'back', act: 'back', title: L(s, 'Back', '返回'), color: '#F8F3EE' })}
          <span style="font-size:11px;font-weight:700;letter-spacing:.1em;opacity:.86">${esc(kind.toUpperCase())}</span>
          <span style="width:42px;display:flex;justify-content:flex-end">${r === 'playlist-detail' ? iconBtnR1('playlistAdd', L(s, 'Add songs', '添加歌曲'), 'open-add-songs', { pid }) : ''}</span>
        </div>
        <div class="r1-m-hero-mid">
          ${coverHtml}
          <div class="grow" style="min-width:0">
            <div class="r1-m-hero-title" style="color:#F8F3EE">${esc(title)}</div>
            <div class="r1-m-hero-meta">${esc(sub)}</div>
          </div>
        </div>
        <div class="r1-m-hero-actions">
          <button type="button" class="r1-m-btn-pill primary" data-act="r1-play-detail-all" data-list="${ids}" ${songs.length ? '' : 'disabled'}>${icon('play', { style: 'm3', px: 19, filled: true })}<span>${esc(L(s, 'Play', '播放'))}</span></button>
          <button type="button" class="r1-m-btn-pill tonal" style="background:rgba(255,255,255,.14);color:#fff" data-act="shuffle-context" data-list="${ids}" ${songs.length ? '' : 'disabled'}>${icon('shuffle', { px: 18 })}<span>${esc(L(s, 'Shuffle', '随机'))}</span></button>
          <div class="row gap2" style="margin-left:auto">
            ${r === 'playlist-detail' ? `${iconBtnR1('swapVert', '排序', 'toggle-reorder', {}, 'rgba(255,255,255,.85)')}${iconBtnR1('checklist', '多选', 'toggle-selection-mode', {}, 'rgba(255,255,255,.85)')}${iconBtnR1('moreVert', '更多', 'playlist-overflow', { id: pid }, 'rgba(255,255,255,.85)')}`
              : r === 'queue-detail' ? `${iconBtnR1('swapVert', '排序', 'toggle-reorder', {}, 'rgba(255,255,255,.85)')}${iconBtnR1('moreVert', '更多', 'queue-overflow', { id: pid }, 'rgba(255,255,255,.85)')}`
                : `<button type="button" class="icon-btn" style="color:#fff;width:40px;height:40px" data-act="open-add-to-playlist" data-keys="${ids}" title="全部加入歌单">${icon('playlistAdd', { style: 'm3', px: 22 })}</button>`}
          </div>
        </div>
      </div>
    </div>`;

    const rows = songs.map((t, i) => {
      let row = U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, selected: s.selected.includes(t.id), selectionMode: s.selectionMode, reorder: s.reorderMode, index: i, totalCount: songs.length, reorderKind: r === 'queue-detail' ? 'queue-detail' : 'playlist', listIds: ids, ctx: r === 'playlist-detail' ? 'playlist' : r === 'queue-detail' ? 'queue-detail' : 'library', ctxId: String(pid), coverSize: 46, subtitle: s.reorderMode ? t.album : null });
      if (s.reorderMode) row = row.replace(/data-act="move-item-(up|down)"/g, (m) => `${m} data-pid="${pid}" data-qid="${pid}"`);
      return row;
    }).join('');

    const list = songs.length
      ? `<div class="r1-m-detail-scroll" data-scroll-id="r1-detail-scroll" style="padding:8px 6px 18px">
          <div class="r1-m-toolbar-row" style="padding:2px 10px 6px"><span class="r1-m-count-txt">${songs.length} ${esc(L(s, 'tracks', '首'))}${s.reorderMode ? ' · ' + esc(L(s, 'Reordering', '调整顺序中')) : ''}</span>${r === 'playlist-detail' && !s.reorderMode ? `<button type="button" class="r1-m-more-link" data-act="toggle-selection-mode">${esc(L(s, 'Select', '多选'))}</button>` : s.reorderMode ? `<button type="button" class="r1-m-more-link" data-act="toggle-reorder">${esc(L(s, 'Done', '完成'))}</button>` : ''}</div>
          ${rows}
        </div>`
      : `<div class="r1-m-detail-scroll">${U.emptyState({ android: true, title: L(s, 'Nothing here yet', '列表还是空的'), body: L(s, 'Use Add songs to pick tracks from your library.', '点上方「添加歌曲」，从曲库中挑选歌曲吧。') })}</div>`;

    return `<div style="display:flex;flex-direction:column;height:100%;min-height:0">
      ${hero}${list}
    </div>`;
  }

  function iconBtnR1(ico, title, act, data, color) {
    return `<button type="button" class="r1-m-icon-btn" style="width:38px;height:38px;color:${color || 'var(--text)'}" data-act="${esc(act)}"${U.dataAttrs(data || {})} title="${esc(title)}" aria-label="${esc(title)}">${icon(ico, { style: 'm3', px: 21 })}</button>`;
  }

  // ---- R1 Search (persistent bottom tab on new IA) ----
  function searchR1MHtml(s) {
    const q = s.searchQuery || '';
    const cats = [['all', '全部', 'All'], ['songs', '歌曲', 'Songs'], ['albums', '专辑', 'Albums'], ['artists', '艺术家', 'Artists'], ['folders', '文件夹', 'Folders'], ['playlists', '歌单', 'Playlists']];
    return `<div class="r1-m-body">
      <div class="r1-m-topbar">
        <div class="grow"><div class="r1-m-title-xl">${esc(L(s, 'Search', '搜索'))}</div></div>
        <button type="button" class="r1-m-icon-btn" data-act="navigate" data-route="quark-finder" title="${esc(L(s, 'Online songs (Quark links)', '在线找歌（夸克链接）'))}" aria-label="${esc(L(s, 'Online songs (Quark links)', '在线找歌（夸克链接）'))}">${icon('globe', { style: 'm3', px: 22 })}</button>
      </div>
      <div class="r1-m-pad">
        <div class="m3-search-field" style="margin:0 0 10px;background:var(--surface);border-color:var(--border)">
          ${icon('search', { style: 'm3', px: 20 })}
          <input type="text" value="${esc(q)}" placeholder="${esc(L(s, 'Songs, artists, pinyin…', '歌曲、歌手、拼音…'))}" data-act="search-input" id="r1-search-input" autocomplete="off">
          ${q ? `<button type="button" class="r1-m-icon-btn" style="width:32px;height:32px" data-act="r1-clear-search">${icon('close', { px: 17 })}</button>` : ''}
        </div>
        ${q.trim() ? `<div class="m3-search-cats no-scrollbar" style="padding:2px 0 8px">${cats.map(([id, zh, en]) => `<button type="button" class="r1-m-cap ${(s.searchGroup || 'all') === id ? 'selected' : ''}" style="height:30px;font-size:12px;padding:0 12px" data-act="r1-search-cat" data-val="${id}">${esc(L(s, en, zh))}</button>`).join('')}</div>` : ''}
      </div>
      <div class="js-search-results-slot" style="flex:1;min-height:0;display:flex;flex-direction:column">${searchResultsR1Inner(s, q)}</div>
    </div>`;
  }

  function searchResultsR1Inner(s, query) {
    const q = String(query || '').trim();
    if (!q) {
      return `<div class="r1-m-scroll" style="padding:0 16px 20px">
        <div class="r1-m-sec-head" style="padding-top:6px"><span class="r1-m-sec-title" style="font-size:15px">${esc(L(s, 'Recent searches', '最近搜索'))}</span>${s.searchHistory.length ? `<button type="button" class="r1-m-more-link" data-act="clear-search-history">${esc(L(s, 'Clear', '清空'))}</button>` : ''}</div>
        <div class="m3-search-hist" style="padding:4px 0">${s.searchHistory.map((h) => `<button type="button" class="r1-m-cap" style="height:32px;font-size:12.5px" data-act="pick-search-history-r1" data-q="${esc(h)}">${esc(h)}</button>`).join('')}</div>
        <div class="muted b12" style="line-height:1.6;margin-top:14px">${esc(L(s, 'Searches songs, albums, artists, folders and playlists on this phone. Supports pinyin initials.', '搜索范围包括本机歌曲、专辑、艺术家、文件夹和歌单，支持拼音首字母。'))}</div>
      </div>`;
    }
    const r = D.searchLibrary(s.tracks, s.playlists, q);
    if (!r || r.isEmpty) return U.emptyState({ android: true, title: L(s, 'No matches', '没有匹配项'), body: L(s, 'Check spelling, try an artist, file name or pinyin.', '检查拼写，试试歌手名、文件名或拼音。'), action: `<button type="button" class="r1-m-btn-pill tonal" data-act="r1-clear-search" style="height:36px;font-size:13px">${esc(L(s, 'Clear search', '清空搜索'))}</button>` });
    const g = s.searchGroup || 'all';
    const show = (k) => g === 'all' || g === k;
    let h = `<div class="r1-m-scroll" style="padding:0 6px 18px">`;
    if (show('songs') && r.songs.length) {
      const list = g === 'all' ? r.songs.slice(0, 10) : r.songs;
      h += `<div class="r1-m-sec-head" style="padding-left:10px"><span class="r1-m-sec-title" style="font-size:15px">${esc(L(s, 'Songs', '歌曲'))}</span>${g === 'all' ? `<button type="button" class="r1-m-more-link" data-act="r1-search-cat" data-val="songs">${esc(L(s, 'All', '全部'))}</button>` : ''}</div>` +
        list.map((t, i) => U.r1Row({ song: t, platform: 'android', current: t.id === s.currentId, index: i, listIds: list.map((x) => x.id).join(','), highlight: q, ctx: 'search', swipe: true })).join('');
    }
    if (show('albums') && r.albums.length) {
      h += `<div class="r1-m-sec-head" style="padding-left:10px"><span class="r1-m-sec-title" style="font-size:15px">${esc(L(s, 'Albums', '专辑'))}</span></div>` +
        r.albums.slice(0, g === 'all' ? 4 : 30).map((a) => `<div class="m3-pl-row" style="padding:8px 10px" data-act="open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">${U.coverHtml({ androidAlbumId: a.albumId || D.javaHash(a.name), title: a.name }, { size: 46, radius: 10, mode: 'android' })}<div class="grow" style="min-width:0;margin-left:10px"><div class="ellip b13">${U.highlightText(a.name, q)}</div><div class="muted b11">${esc(a.artist)}</div></div></div>`).join('');
    }
    if (show('artists') && r.artists.length) {
      h += `<div class="r1-m-sec-head" style="padding-left:10px"><span class="r1-m-sec-title" style="font-size:15px">${esc(L(s, 'Artists', '艺术家'))}</span></div>` +
        r.artists.slice(0, g === 'all' ? 4 : 30).map((a) => `<div class="m3-pl-row" style="padding:8px 10px" data-act="open-artist" data-name="${esc(a.name)}"><span style="width:44px;height:44px;border-radius:50%;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;font-weight:700">${esc(Array.from(a.name)[0])}</span><div class="grow" style="min-width:0;margin-left:10px"><div class="ellip b13">${U.highlightText(a.name, q)}</div></div></div>`).join('');
    }
    if (show('playlists') && r.playlists.length) {
      h += `<div class="r1-m-sec-head" style="padding-left:10px"><span class="r1-m-sec-title" style="font-size:15px">${esc(L(s, 'Playlists', '歌单'))}</span></div>` +
        r.playlists.map((p) => `<div class="m3-pl-row" style="padding:8px 10px" data-act="open-playlist-detail" data-id="${p.id}"><div class="grow b13">${U.highlightText(p.name, q)}</div></div>`).join('');
    }
    if (show('folders') && r.folders.length) {
      h += `<div class="r1-m-sec-head" style="padding-left:10px"><span class="r1-m-sec-title" style="font-size:15px">${esc(L(s, 'Folders', '文件夹'))}</span></div>` +
        r.folders.slice(0, 8).map((f) => `<div class="m3-pl-row" style="padding:8px 10px" data-act="r1-folder-from-search" data-path="${esc(f.path)}"><div class="grow b13">${U.highlightText(f.name, q)}</div><span class="muted b11">${esc(f.path)}</span></div>`).join('');
    }
    h += `</div>`;
    return h;
  }
  Store.searchRenderers['android:r1'] = (s, q) => searchResultsR1Inner(s, q);

  // ---- R1 Player page ----
  function playerR1MHtml(s) {
    const tr = Store.currentTrack();
    const lightPack = s.pack === 'genshin' || s.pack === 'soft';
    const ink = lightPack ? '#2E2A26' : '#F8F3EE';
    const muted = lightPack ? '#6B6256' : 'rgba(248,243,234,.7)';
    const W = window.innerWidth;
    const appEl = document.getElementById('app');
    const H = (appEl && appEl.clientHeight) || window.innerHeight;
    const isLandscape = W > H * 1.3 && H < 560;
    const targetCover = Math.min(W - 64, 320);
    // Reserve height for title/tags (~96) + 3-line lyrics (~90) + spectrum/seek (~62) + transport (~76) + bottom5 (~56) + topbar (~46) + status (~49) + gaps.
    const chromeReserve = 502;
    const coverSize = Math.max(H < 680 ? 106 : 132, Math.min(targetCover, H - chromeReserve));

    let bgStyle = '';
    if (s.pack !== 'classic') {
      const pb = { genshin: ['#F5EFE4', '#EAE0CD'], soft: ['#FBFAF7', '#EEEDE6'], zzz: ['#181811', '#0B0B08'], neon: ['#22123A', '#090512'], custom: ['#1B2433', '#0D131C'] }[s.pack] || ['#171A20', '#0D0F13'];
      bgStyle = `background: radial-gradient(ellipse at 50% 22%, ${rgba(pb[0], 0.2)}, transparent 60%), linear-gradient(180deg, ${pb[0]}, ${pb[1]});`;
    } else {
      const pair = U.androidArtColors(tr ? tr.androidAlbumId : 1);
      const top = mix(pair[0], '#050507', 0.55), bot = mix(pair[0], '#020203', 0.84);
      bgStyle = `background: radial-gradient(ellipse at 50% 24%, ${rgba(pair[1], .22)}, transparent 58%), linear-gradient(180deg, ${top} 0%, ${bot} 100%);`;
    }

    const topBar = `<div class="r1-m-pl-top" style="color:${ink}">
      ${mBtn({ icon: 'chevronDown', act: 'back', title: L(s, 'Collapse', '收起播放页'), color: ink })}
      <div><div class="r1-m-pl-top-title">${esc(L(s, 'Now playing', '正在播放'))}</div><div class="r1-m-pl-top-sub">${esc(tr ? `${L(s, 'LOCAL', '本地')} · ${tr.format}` : 'LOCAL')}</div></div>
      <button type="button" class="r1-m-icon-btn" data-act="player-overflow-menu" title="${esc(L(s, 'More', '更多'))}" aria-label="${esc(L(s, 'More', '更多'))}" style="color:${ink}">${icon('moreVert', { style: 'm3', px: 23 })}</button>
    </div>`;

    let upper = '', pinned = '', landHtml = '';
    if (!tr) {
      upper = `<div style="flex:1;display:flex;align-items:center;justify-content:center">${esc(L(s, 'Nothing playing', '暂无播放'))}</div>`;
    } else {
      const pair = U.androidArtColors(tr.androidAlbumId);
      const doc = Store.currentLyricsDoc();
      const idx = doc.empty ? 0 : Math.max(0, D.activeLyricIndex(doc, s.position, tr.lyricsOffsetMs || 0));
      const pvLines = U.r1Preview3Html(doc, idx, tr, s.lang);

      upper = `<div class="r1-m-pl-upper" style="padding:4px 32px 0;align-items:center">
        <div class="r1-m-pl-cover-wrap" style="width:${coverSize}px;height:${coverSize}px">
          <div class="r1-m-pl-halo" style="--halo-c:${pair[1]}"></div>
          <div class="r1-m-pl-cover" style="width:${coverSize}px;height:${coverSize}px">${U.coverHtml(tr, { size: coverSize, radius: 24, mode: 'android', noteSize: Math.round(coverSize * 0.12), sheen: true })}</div>
        </div>
        <div class="r1-m-pl-title-row" style="margin-top:${H < 680 ? 10 : 14}px">
          <div class="grow" style="min-width:0">
            <div class="r1-m-pl-title ellip" style="color:${ink}">${esc(tr.title)}</div>
            <div class="r1-m-pl-artist ellip" style="color:${muted}">${esc(`${tr.artist} · ${tr.album}`)}</div>
          </div>
          ${mBtn({ icon: 'bookmark', act: 'open-bookmark-modal', title: L(s, 'Add bookmark', '添加书签'), color: muted, px: 21 })}
        </div>
        <div class="r1-m-pl-quality">
          <span class="r1-m-qtag" style="color:${ink};background:${lightPack ? 'rgba(0,0,0,.05)' : 'rgba(255,255,255,.08)'};border-color:${lightPack ? 'rgba(0,0,0,.1)' : 'rgba(255,255,255,.12)'}">${esc(tr.format)} · ${(tr.sampleRate / 1000).toFixed(0)} kHz · ${tr.bitrate} kb/s</span>
          <span class="r1-m-qtag" style="color:${lightPack ? '#3F7A67' : 'var(--accent)'};background:var(--accent-soft)">${esc(L(s, 'LOCAL', '本地'))}</span>
          ${tr.customTags ? `<span class="r1-m-qtag" style="color:${muted}">${esc(L(s, 'Edited', '已编辑'))}</span>` : ''}
        </div>
        <div class="r1-m-pl-lyric-preview" data-act="open-lyrics-view" data-key="${esc(tr.id)}" style="color:${ink}" role="button" aria-label="${esc(L(s, 'Lyrics', '歌词'))}">
          <div class="js-lyric-preview-3" data-idx="${idx}">${pvLines}</div>
        </div>
      </div>`;

      const spec = s.visualizer ? `<div class="r1-m-pl-spec" style="margin-top:6px"><canvas class="js-spectrum-canvas"></canvas></div>` : '';
      const seek = `<div class="m3-seek-col" style="--accent:var(--accent)">
        <input type="range" class="lilt-range js-seek-range" min="0" max="1000" value="${Math.round(s.position / (tr.duration || 1) * 1000)}" style="--fill:${(s.position / (tr.duration || 1) * 100).toFixed(2)}%" aria-label="seek">
        <div class="m3-seek-times" style="color:${muted}"><span class="js-pos-text">${fmtDur(s.position)}</span><span class="js-dur-text">${fmtDur(tr.duration)}</span></div>
      </div>`;

      const tpHtml = `<div class="r1-m-pl-tp-wrap" style="color:${ink};--text:${ink}">${U.transportCentered({ mode: s.mode, lang: s.lang, playing: s.playing, favorite: tr.favorite, playSize: 68, sideSize: 48, iconSize: 32, modeLabel: true })}</div>`;

      const b5 = [
        { icon: 'sliders', label: L(s, 'Tools', '工具'), act: 'r1-open-tools-sheet', active: s.sheet?.kind === 'tools' || (s.speed !== 1 || s.sleep.active || s.stopAfter || s.eq.enabled) },
        { icon: 'lyrics', label: L(s, 'Lyrics', '歌词'), act: 'open-lyrics-view', data: { key: tr.id }, active: false },
        { icon: 'queue', label: L(s, 'Queue', '队列'), act: 'r1-open-live-queue-sheet', active: s.sheet?.kind === 'queue' },
        { icon: 'playlistAdd', label: L(s, 'Add to', '添加到'), act: 'open-add-to-playlist', data: { keys: tr.id }, active: false },
        { icon: 'lyrics', label: L(s, 'Overlay', '词'), act: 'toggle-floating-lyrics', active: s.floatingLyrics, filled: s.floatingLyrics },
      ];
      const b5Html = `<div class="r1-m-pl-bottom5" style="color:${ink}">${b5.map((b) => `<button type="button" class="r1-m-b5 ${b.active ? 'active' : ''}" data-act="${b.act}"${U.dataAttrs(b.data || {})} aria-pressed="${b.active}"><span class="b5-ic">${icon(b.icon, { style: 'm3', px: 22, filled: b.filled })}</span><span class="b5-l" style="color:${b.active ? 'var(--accent)' : ink}">${esc(b.label)}</span></button>`).join('')}</div>`;

      const ovHint = s.overlayPermHint && !s.floatingLyrics ? `<div class="m3-overlay-hint" style="margin:6px 0 0">${icon('lyrics', { px: 16, color: 'var(--accent)' })}<span class="grow">${esc(L(s, 'Allow display over other apps to show floating lyrics.', '请允许显示在其他应用上层以显示悬浮歌词。'))}</span><button type="button" class="m3-sel-text-btn" data-act="grant-overlay-permission" data-next="player-overlay">${esc(L(s, 'Allow', '去开启'))}</button></div>` : '';

      pinned = `<div class="r1-m-pl-pinned" style="padding:0 22px;color:${ink}">
        ${spec}${seek}${R1.activeStatusBadges(s, { android: true })}
        ${tpHtml}
        ${b5Html}
        ${ovHint}
        ${isLandscape ? '' : navBarInnerR1(s)}
      </div>`;

      if (isLandscape) {
        const lsCov = Math.max(88, Math.min(H - 120, 178));
        const tpLand = `<div class="r1-m-pl-tp-wrap" style="color:${ink};--text:${ink}">${U.transportCentered({ mode: s.mode, lang: s.lang, playing: s.playing, favorite: tr.favorite, playSize: 52, sideSize: 38, iconSize: 25, modeLabel: false })}</div>`;
        landHtml = `<div class="r1-m-land-body">
          <div class="r1-m-land-left">
            ${U.coverHtml(tr, { size: lsCov, radius: 18, mode: 'android', noteSize: 28, sheen: true })}
            <div class="ellip" style="font-size:14.5px;font-weight:700;margin-top:8px;max-width:100%;color:${ink}">${esc(tr.title)}</div>
            <div class="ellip" style="font-size:11.5px;max-width:100%;color:${muted}">${esc(tr.artist)}</div>
          </div>
          <div class="r1-m-land-right">
            <div class="r1-m-pl-quality" style="margin:0 0 2px"><span class="r1-m-qtag" style="color:${ink};background:rgba(255,255,255,.08)">${esc(tr.format)} · ${(tr.sampleRate / 1000).toFixed(0)} kHz</span><span class="r1-m-qtag" style="color:var(--accent);background:var(--accent-soft)">${esc(L(s, 'LOCAL', '本地'))}</span></div>
            <div class="r1-m-pl-lyric-preview" data-act="open-lyrics-view" data-key="${esc(tr.id)}" style="color:${ink};margin-top:4px;padding-top:2px;padding-bottom:2px" role="button"><div class="js-lyric-preview-3" data-idx="${idx}">${pvLines}</div></div>
            ${spec}${seek}${tpLand}${b5Html}
          </div>
        </div>
        ${navBarInnerR1(s)}`;
      }
    }

    return `<div class="r1-m-player" style="${bgStyle}color:${ink};--pl-ink:${ink};--pl-muted:${muted}">
      <div class="r1-m-pl-bg"></div>
      ${topBar}${isLandscape && landHtml ? landHtml : `${upper}${pinned}`}
    </div>`;
  }

  function navBarInnerR1(s) {
    if (s.navStyle === '3btn') {
      return `<div style="height:46px;display:flex;align-items:center;justify-content:space-around;margin:4px -22px 0;background:rgba(0,0,0,.4);width:calc(100% + 44px)">
        <button type="button" data-act="back" style="color:#fff;background:none;width:44px;height:36px;font-size:16px">◁</button>
        <button type="button" data-act="android-home-press" style="color:#fff;background:none;width:44px;height:36px;font-size:16px">○</button>
        <button type="button" data-act="android-recents-press" style="color:#fff;background:none;width:44px;height:36px;font-size:16px">□</button>
      </div>`;
    }
    return `<div style="height:22px;display:flex;align-items:center;justify-content:center"><span style="width:104px;height:4px;border-radius:4px;background:rgba(240,236,230,.85)"></span></div>`;
  }

  // ---- R1 Lyrics viewer (centered hierarchy, edge fade, offset popover, unified transport) ----
  function lyricsViewerR1M(s) {
    const tr = Store.currentTrack();
    const lightPack = s.pack === 'genshin' || s.pack === 'soft';
    const ink = lightPack ? '#2E2A26' : '#F8F3EE';
    const doc = Store.currentLyricsDoc();
    const off = tr ? (tr.lyricsOffsetMs || 0) : 0;
    const pair = U.androidArtColors(tr ? tr.androidAlbumId : 1);

    const bg = s.pack === 'classic'
      ? `background: linear-gradient(180deg, ${mix(pair[0], '#000000', .5)}, ${mix(pair[0], '#000000', .88)});`
      : ({ genshin: 'background:linear-gradient(180deg,#F6F0E5,#EAE0CD)', soft: 'background:linear-gradient(180deg,#FBFAF7,#EEEDE6)', zzz: 'background:#111109', neon: 'background:linear-gradient(180deg,#211238,#0A0512)', custom: 'background:#121A26' }[s.pack] || 'background:#111');

    let mid = '';
    if (!tr || doc.empty) {
      mid = `<div class="m3-lyrics-missing grow" style="color:${ink}"><div class="lm-title" style="color:${ink}">${esc(L(s, 'No lyrics yet', '还没有歌词'))}</div><div class="lm-body">${esc(L(s, 'Search offline sample candidates or import LRC from this phone.', '搜索本地候选歌词样例，或从本机导入 LRC / TXT 歌词。'))}</div><div class="row gap8" style="margin-top:18px;justify-content:center"><button type="button" class="r1-m-btn-pill primary" style="height:40px;font-size:13.5px" data-act="open-lyrics-search" data-key="${esc(tr ? tr.id : '')}">${esc(L(s, 'Lyrics search', '歌词搜索'))}</button><button type="button" class="r1-m-btn-pill tonal" style="height:40px;font-size:13.5px;color:${ink}" data-act="open-lyrics-edit" data-key="${esc(tr ? tr.id : '')}">${esc(L(s, 'Edit / import', '编辑或导入'))}</button></div></div>`;
    } else {
      mid = `<div class="r1-m-lv-scroll lyrics-scroll-pane" data-scroll-id="r1-lv-scroll">${U.lyricsLinesHtml(doc, s.position, off, { lang: s.lang, fontSize: Math.round(s.lyricsFontSize * 1.55), opacity: s.lyricsOpacity / 100, showTranslation: s.lyricsTranslation })}</div>`;
    }

    const bottom = tr ? `<div class="r1-m-pl-pinned" style="padding:0 22px;color:${ink};background:linear-gradient(transparent, rgba(0,0,0,.22))">
      <div class="row-between" style="margin-bottom:4px">
        <button type="button" class="btn btn-sm" data-act="toggle-lyrics-offset-popover" style="background:rgba(128,120,110,.14);color:${ink};height:28px;font-size:11.5px">${icon('sliders', { px: 13 })}<span>${esc(L(s, 'Offset', '偏移'))} <b class="mono js-offset-label">${off > 0 ? '+' : ''}${off} ms</b></span></button>
        <div class="row gap6">
          <button type="button" class="r1-m-icon-btn" style="width:34px;height:34px;color:${ink}" data-act="open-lyrics-search" data-key="${esc(tr.id)}" title="${esc(L(s, 'Lyrics search', '歌词搜索'))}">${icon('search', { px: 18 })}</button>
          <button type="button" class="r1-m-icon-btn" style="width:34px;height:34px;color:${ink}" data-act="open-lyrics-edit" data-key="${esc(tr.id)}" title="${esc(L(s, 'Edit lyrics', '编辑歌词'))}">${icon('edit', { px: 18 })}</button>
        </div>
      </div>
      <div class="m3-seek-col"><input type="range" class="lilt-range js-seek-range" min="0" max="1000" value="${Math.round(s.position / (tr.duration || 1) * 1000)}" style="--fill:${(s.position / (tr.duration || 1) * 100).toFixed(2)}%"><div class="m3-seek-times" style="color:${mutedColor(lightPack)}"><span class="js-pos-text">${fmtDur(s.position)}</span><span class="js-dur-text">${fmtDur(tr.duration)}</span></div></div>
      <div style="color:${ink};--text:${ink}">${U.transportCentered({ mode: s.mode, lang: s.lang, playing: s.playing, favorite: tr.favorite, playSize: 60, sideSize: 46, iconSize: 30, modeLabel: false })}</div>
      ${navBarInnerR1(s)}
    </div>` : '';

    return `<div class="r1-m-lv" style="${bg}color:${ink};--pl-ink:${ink}">
      <div class="r1-m-topbar with-back" style="padding-left:6px">
        ${mBtn({ icon: 'chevronDown', act: 'back', title: L(s, 'Back', '返回'), color: ink })}
        ${tr ? U.coverHtml(tr, { size: 40, radius: 10, mode: 'android' }) : ''}
        <div class="grow" style="min-width:0;margin-left:2px"><div class="b13 ellip" style="font-weight:700;color:${ink}">${esc(tr ? tr.title : L(s, 'Lyrics', '歌词'))}</div><div class="b11 ellip" style="color:${mutedColor(lightPack)};margin-top:1px">${esc(tr ? `${tr.artist} · ${L(s, 'Lyrics', '歌词')}` : '')}</div></div>
        ${mBtn({ icon: 'edit', act: 'open-lyrics-edit', data: { key: tr ? tr.id : '' }, title: L(s, 'Edit lyrics', '编辑歌词'), color: ink })}
      </div>
      ${mid}${bottom}
    </div>`;
  }
  function mutedColor(lightPack) { return lightPack ? '#6B6256' : 'rgba(248,243,234,.68)'; }

  // ---- R1 Settings & other subpages ----
  function settingsR1M(s) {
    if (s.route === 'about' && s.settingsCatR1 !== 'about') s.settingsCatR1 = 'about';
    return `<div class="r1-m-body">
      <div class="r1-m-topbar with-back" style="padding-left:6px">
        ${mBtn({ icon: 'back', act: 'back', title: L(s, 'Back', '返回') })}
        <div class="grow"><div class="r1-m-title-md" style="font-size:24px">${esc(L(s, 'Settings', '设置'))}</div></div>
      </div>
      <div class="r1-m-scroll" data-scroll-id="r1-settings-scroll" style="padding-bottom:24px">${R1.renderSettingsBodyR1(s, 'android')}</div>
    </div>`;
  }

  function wrapR1SubPage(s, title, innerHtml) {
    return `<div class="r1-m-body">
      <div class="r1-m-topbar with-back" style="padding-left:6px">
        ${mBtn({ icon: 'back', act: 'back', title: L(s, 'Back', '返回') })}
        <div class="grow"><div class="r1-m-title-md" style="font-size:23px">${esc(title)}</div></div>
      </div>
      <div style="flex:1;min-height:0;display:flex;flex-direction:column">${innerHtml}</div>
    </div>`;
  }

  function equalizerR1M(s) {
    return wrapR1SubPage(s, L(s, 'Equalizer', '均衡器'), `<div class="r1-m-scroll" style="padding:4px 16px 26px">
      ${U.eqPanel({ lang: s.lang, eq: s.eq, android: true, r1: true, eqLayout: s.eqLayoutAndroid || 'faders', showCurve: true, rawAccent: getComputedStyle(document.documentElement).getPropertyValue('--accent').trim() || '#EAA574' })}
    </div>`);
  }

  function lyricsEditorR1M(s) {
    // Wrap Baseline LyricsScreen inner form fields (exclude its AppBar) inside R1 shell with save pill.
    const key = s.navParams.key || s.currentId;
    const tr = Store.track(key);
    const raw = B.lyricsEditorHtml ? B.lyricsEditorHtml(s) : '';
    const tmp = document.createElement('div');
    tmp.innerHTML = raw;
    const scroll = tmp.querySelector('.m3-scroll');
    const saveBtn = `<button type="button" class="r1-m-btn-pill primary" style="height:36px;font-size:13px;padding:0 16px" data-act="save-lyrics-route-android">${esc(L(s, 'Save', '保存'))}</button>`;
    return `<div class="r1-m-body">
      <div class="r1-m-topbar with-back" style="padding-left:6px">
        ${mBtn({ icon: 'back', act: 'back', title: L(s, 'Back', '返回') })}
        <div class="grow"><div class="r1-m-title-md">${esc(L(s, 'Edit lyrics', '编辑歌词'))}</div><div class="r1-m-sub ellip">${esc(tr ? `${tr.title} · ${tr.artist}` : '')}</div></div>
        ${saveBtn}
      </div>
      <div class="r1-m-scroll" style="padding:0 0 22px">${scroll ? scroll.innerHTML : ''}</div>
    </div>`;
  }

  function tagEditorR1M(s) {
    const raw = B.tagEditorHtml ? B.tagEditorHtml(s) : '';
    const tmp = document.createElement('div');
    tmp.innerHTML = raw;
    const scroll = tmp.querySelector('.m3-scroll');
    const key = s.navParams.key || s.currentId;
    return `<div class="r1-m-body">
      <div class="r1-m-topbar with-back" style="padding-left:6px">
        ${mBtn({ icon: 'back', act: 'back', title: L(s, 'Back', '返回') })}
        <div class="grow"><div class="r1-m-title-md">${esc(L(s, 'Edit tags', '编辑标签'))}</div></div>
        <button type="button" class="r1-m-btn-pill primary" style="height:36px;font-size:13px" data-act="save-tags-route" data-key="${esc(key)}">${esc(L(s, 'Save', '保存'))}</button>
      </div>
      <div class="r1-m-scroll" style="padding:0 16px 24px">${scroll ? scroll.innerHTML : ''}</div>
    </div>`;
  }

  // ---- R1 Permission screens (corrected network honesty) ----
  function permissionR1Html(s, denied) {
    const L2 = (en, zh) => L(s, en, zh);
    const dialog = s.sysPermDialog ? `<div class="m3-sys-perm-scrim"><div class="m3-sys-perm-card" role="dialog" aria-modal="true">
      <div class="sp-icon">${icon('musicNote', { style: 'm3', px: 28 })}</div>
      <div class="sp-text">${esc(L2('Allow Lilt to access music and audio on this device?', '允许 Lilt 访问此设备上的音乐和音频？'))}</div>
      <button type="button" class="sp-btn" data-act="sys-perm-allow-r1">${esc(L2('Allow', '允许'))}</button>
      <button type="button" class="sp-btn secondary" data-act="sys-perm-deny-r1">${esc(L2("Don't allow", '不允许'))}</button>
    </div></div>` : '';

    return `<div class="r1-m" style="background:var(--bg)">
      ${statusBarR1(s)}
      <div class="m3-perm-screen" style="background:var(--bg)">
        <div class="m3-perm-folder">${icon('folderOpen', { px: 54 })}</div>
        <div class="m3-perm-title">${esc(L2('Your music stays here', '你的音乐留在这里'))}</div>
        <div class="m3-perm-body">${esc(L2('Lilt needs permission to read audio files on this phone. Your library, playlists and listening history stay on this device.', 'Lilt 需要读取手机上的音频文件。曲库、歌单与收听记录都保存在本机。'))}</div>
        <div class="m3-perm-privacy" style="text-align:left;background:var(--surface);border:1px solid var(--border);border-radius:16px;padding:12px 14px;margin-top:16px;line-height:1.55">
          <b style="color:var(--text)">${esc(L2('Exact network behavior (honest & local-first):', '明确的联网范围（修正版说明）：'))}</b><br>
          · ${esc(L2('Offline by default: local playback & library never upload anything.', '本地播放与曲库默认完全离线，不上传任何内容。'))}<br>
          · ${esc(L2('Online lyrics (on by default, off in Settings): sends only song title, artist, album and duration — never audio, paths or history.', '在线歌词（默认开启，可在设置关闭）：仅发送歌名、艺术家、专辑、时长——绝不上传音频、路径或历史。'))}<br>
          · ${esc(L2('Quark finder: entering “Online songs (Quark links)” opens third-party gequbao WebView immediately. Local link decoding is 100% offline.', '夸克找歌：进入「在线找歌」页会立即加载第三方歌曲宝网页；本地粘贴链接解码则完全不联网。'))}<br>
          · ${esc(L2('Updates: only when you tap Check for updates.', '更新：仅在你点击「检查更新」时联网。'))}
        </div>
        ${denied ? `<div class="m3-perm-body danger" style="font-size:13px">${esc(L2('Audio access was not granted, so Lilt cannot find or play your local songs. You can retry, or enable Music and audio in the app’s system settings.', '尚未获得音频权限，Lilt 无法查找和播放本地歌曲。你可以重试，或在系统应用设置中允许「音乐和音频」访问。'))}</div>` : ''}
        <button type="button" class="m3-perm-btn" data-act="request-audio-permission-r1">${esc(denied ? L2('Try audio access again', '重新授予音频权限') : L2('Allow audio access', '允许访问音频'))}</button>
        <button type="button" class="m3-perm-btn2" data-act="open-app-settings-r1-mock">${icon('settings', { style: 'm3', px: 17 })}<span>${esc(L2('Open app settings', '打开应用设置'))}</span></button>
      </div>
      ${navBarR1(s)}
      ${dialog}
    </div>`;
  }

  // ---- Legacy IA branch on R1 visual design (iaMode='legacy') ----
  function renderLegacyIAR1M(s) {
    // Uses Baseline's IA structure (Home sections + AppBar back + QueueButton strip + mini) with R1 tokens & rows.
    let bodyHtml = '', tab = null, allowMini = true, listIds = [];
    if (s.route === 'home') {
      const sec = s.homeSectionAndroid || 'Home';
      if (sec === 'Home') {
        // Render R1 home dashboard content but WITHOUT R1 bottom tabs (legacy home has 4 quick cards + sections).
        const rawHome = homeR1Html(s);
        const tmp = document.createElement('div'); tmp.innerHTML = rawHome;
        const sc = tmp.querySelector('.r1-m-scroll');
        bodyHtml = `<div class="r1-m-body">
          <div class="r1-m-topbar" style="padding-left:18px">
            <div class="grow"><div class="r1-m-title-xl">${esc(L(s, 'Lilt', 'Lilt 音乐'))}</div></div>
            ${mBtn({ icon: 'search', act: 'navigate', data: { route: 'search' }, title: L(s, 'Search', '搜索') })}
            ${mBtn({ icon: 'queue', act: 'navigate', data: { route: 'queues' }, title: L(s, 'Queues', '队列') })}
            ${mBtn({ icon: 'settings', act: 'navigate', data: { route: 'settings' }, title: L(s, 'Settings', '设置') })}
          </div>
          <div class="r1-m-scroll r1-m-pad">${sc ? sc.innerHTML : ''}</div>
        </div>`;
      } else {
        // Delegate section structure to Baseline section browser wrapped in R1 shell; rows rendered by Baseline inside are still Baseline M3,
        // which is exactly what "legacy IA" preview means (structure + controls legacy, theme tokens R1). Use Baseline render helper.
        const b = Store.renderers.get('android:baseline');
        // Temporarily read baseline home with R1 tokens? Cleaner: call baseline page sections and wrap AppBar R1.
        bodyHtml = legacySectionBody(s, sec);
        allowMini = true;
      }
    } else if (s.route === 'player') return playerR1MHtml(s);
    else if (s.route === 'lyrics-view') return lyricsViewerR1M(s);
    return `<div class="r1-m" data-ia="legacy" data-route="${esc(s.route)}">
      ${statusBarR1(s)}
      ${bodyHtml}
      ${s.route === 'player' || s.route === 'settings' || s.route === 'queues' ? navBarR1(s) : bottomStackR1(s, { tab: null, allowMini, legacyMode: !['player', 'settings', 'queues', 'lyrics-view', 'lyrics-edit', 'tags', 'equalizer', 'missing', 'duplicates', 'rules', 'about'].includes(s.route) })}
    </div>`;
  }

  function legacySectionBody(s, sec) {
    // Render legacy Home section body via Baseline renderer into detached DOM, then extract body (without bottom bars) and mount inside R1 shell.
    const prevRoute = s.route, prevSection = s.homeSectionAndroid;
    const baseFn = Store.renderers.get('android:baseline');
    const fakeS = Object.assign({}, s, { design: 'baseline', route: 'home', homeSectionAndroid: sec, modal: null, sheet: null, menu: null });
    const html = baseFn(fakeS);
    const tmp = document.createElement('div');
    tmp.innerHTML = html;
    const mb = tmp.querySelector('.m3-b');
    const appBar = mb ? mb.querySelector('.m3-appbar') : null;
    const children = mb ? [...mb.children].filter((el) => !el.classList.contains('m3-statusbar-wrap') && !el.classList.contains('m3-appbar') && !el.classList.contains('m3-bottom')) : [];
    const appBarInner = appBar ? `<div class="r1-m-topbar with-back" style="padding-left:6px">${mBtn({ icon: 'back', act: 'r1-legacy-home-back', title: L(s, 'Back', '返回') })}<div class="grow"><div class="r1-m-title-md" style="font-size:24px">${esc(appBar.querySelector('.m3-appbar-title')?.textContent || '')}</div></div><div class="row gap0">${appBar.querySelector('.m3-appbar-actions') ? appBar.querySelector('.m3-appbar-actions').innerHTML : ''}</div></div>` : '';
    return `<div class="r1-m-body">${appBarInner}<div style="flex:1;min-height:0;display:flex;flex-direction:column">${children.map((el) => el.outerHTML).join('')}</div></div>`;
  }

  // ---- Main renderer ----
  function renderMobileR1(s) {
    // Permission outer screens
    if (s.route === 'permission-request') return permissionR1Html(s, false);
    if (s.route === 'permission-denied') return permissionR1Html(s, true);
    if (s.perm !== 'granted') return permissionR1Html(s, s.perm === 'denied');

    if (s.exitToLauncher) {
      const l = B.launcherHtml ? B.launcherHtml(s) : '';
      return `<div style="position:relative;width:100%;height:100%;overflow:hidden">${l}<div class="m3-exit-toast"><span>Lilt 已退到后台（模拟桌面）</span><button type="button" data-act="reopen-lilt-from-launcher">重新打开</button></div></div>`;
    }

    // System surfaces & lockscreen reuse exact Baseline system renderers (Classic dark lockscreen, shade, widget, floating)
    if (s.route === 'lockscreen' || s.route === 'floating-lyrics' || s.route === 'notification' || s.route === 'widget') {
      const b = Store.renderers.get('android:baseline');
      return b(s).replace('class="m3-b', 'class="m3-b r1-sys-surface');
    }

    if (s.iaMode === 'legacy') {
      // Pure IA A/B: Baseline legacy IA structure (Home sections + QueueButton bar, no bottom tabs)
      // rendered with R1 semantic theme tokens already applied on #app/:root.
      const b = Store.renderers.get('android:baseline');
      const copy = Object.assign({}, s, { design: 'baseline' });
      if (s.route === 'library') {
        const t = s.navParams.libTab || s.libraryTabR1M || 'songs';
        copy.route = 'home';
        if (t === 'favorites') copy.homeSectionAndroid = 'Favorites';
        else if (t === 'playlists') copy.homeSectionAndroid = 'Playlists';
        else if (t === 'folders') copy.homeSectionAndroid = 'Folders';
        else { copy.homeSectionAndroid = 'Library'; copy.libraryTabAndroid = t; }
      } else if (s.route === 'queues-hub') {
        copy.route = 'queues';
      }
      return `<div data-r1-legacy-ia="1" style="height:100%">${b(copy)}</div>`;
    }

    if (s.route === 'player') return `<div class="r1-m" data-route="player">${playerR1MHtml(s)}</div>`;
    if (s.route === 'lyrics-view') return `<div class="r1-m" data-route="lyrics-view">${lyricsViewerR1M(s)}</div>`;

    // Non-bottom-tab pages (details, settings, subpages, lyrics editor, tags, quark)
    const detailRoutes = ['album-detail', 'artist-detail', 'playlist-detail', 'queue-detail'];
    if (detailRoutes.includes(s.route)) {
      return `<div class="r1-m" data-route="${esc(s.route)}">${detailR1M(s)}${bottomStackR1(s, { tab: null, allowMini: true, listIds: [] })}</div>`;
    }
    if (s.route === 'settings' || s.route === 'about') return `<div class="r1-m" data-route="${esc(s.route)}">${settingsR1M(s)}${navBarR1(s)}</div>`;
    if (s.route === 'equalizer') return `<div class="r1-m">${equalizerR1M(s)}${navBarR1(s)}</div>`;
    if (s.route === 'lyrics-edit') return `<div class="r1-m">${lyricsEditorR1M(s)}${navBarR1(s)}</div>`;
    if (s.route === 'tags') return `<div class="r1-m">${tagEditorR1M(s)}${navBarR1(s)}</div>`;

    const simpleInner = (fn, title) => fn ? wrapR1SubPage(s, title, extractScrollInner(fn(s))) : '';
    if (s.route === 'missing') return `<div class="r1-m">${wrapR1SubPage(s, L(s, 'Missing files', '失效文件'), extractScrollInner(B.missingScreenHtml(s)))}${navBarR1(s)}</div>`;
    if (s.route === 'duplicates') return `<div class="r1-m">${wrapR1SubPage(s, L(s, 'Duplicate songs', '重复歌曲'), extractScrollInner(B.duplicatesScreenHtml(s)))}${navBarR1(s)}</div>`;
    if (s.route === 'rules') return `<div class="r1-m">${wrapR1SubPage(s, L(s, 'Folder rules', '文件夹规则'), extractScrollInner(B.rulesScreenHtml(s)))}${navBarR1(s)}</div>`;
    if (s.route === 'quark-finder') {
      const inner = extractScrollInner(B.quarkFinderHtml(s));
      return `<div class="r1-m" data-route="quark-finder">${wrapR1SubPage(s, L(s, 'Online songs', '在线找歌'), inner)}${bottomStackR1(s, { tab: null, allowMini: true })}</div>`;
    }

    // Main 4 bottom-tab pages:
    // 1. Home
    if (s.route === 'home') {
      return `<div class="r1-m" data-route="home" data-ia="new">${statusBarR1(s)}${homeR1Html(s)}${bottomStackR1(s, { tab: 'home', allowMini: true })}</div>`;
    }
    // 2. Search
    if (s.route === 'search') {
      return `<div class="r1-m" data-route="search" data-ia="new">${statusBarR1(s)}${searchR1MHtml(s)}${bottomStackR1(s, { tab: 'search', allowMini: true })}</div>`;
    }
    // 3. Queue hub (canonical 'queues' or 'queues-hub')
    if (s.route === 'queues' || s.route === 'queues-hub') {
      return `<div class="r1-m" data-route="queues-hub" data-ia="new">${statusBarR1(s)}${queuesHubR1Html(s)}${bottomStackR1(s, { tab: 'queues-hub', allowMini: true })}</div>`;
    }
    // 4. Library + canonical filter routes
    const libRouteMap = { library: s.navParams.libTab || s.libraryTabR1M || 'songs', songs: 'songs', albums: 'albums', artists: 'artists', favorites: 'favorites', recent: 'recent', leaderboard: 'leaderboard', history: 'history', bookmarks: 'bookmarks', playlists: 'playlists', folders: 'folders' };
    const tab = libRouteMap[s.route] || 'songs';
    return `<div class="r1-m" data-route="library" data-libtab="${esc(tab)}" data-ia="new">${statusBarR1(s)}${libraryR1Html(s, tab)}${bottomStackR1(s, { tab: 'library', allowMini: true, listIds: visibleLibIds(s, tab) })}</div>`;
  }

  function extractScrollInner(html) {
    const tmp = document.createElement('div'); tmp.innerHTML = html;
    const sc = tmp.querySelector('.m3-scroll');
    if (sc) { sc.style.flex = '1'; sc.style.minHeight = '0'; return sc.outerHTML; }
    return `<div class="m3-scroll">${html}</div>`;
  }

  function visibleLibIds(s, tab) {
    if (!['songs', 'favorites', 'recent', 'leaderboard', 'history'].includes(tab)) return [];
    const vis = Store.visibleTracks();
    const map = {
      songs: Store.sortedTracks(vis, false),
      favorites: Store.sortedTracks(vis.filter((t) => t.favorite), true),
      recent: vis.slice().sort((a, b) => b.dateAdded - a.dateAdded),
      leaderboard: vis.filter((t) => t.playCount > 0).sort((a, b) => b.playCount - a.playCount),
      history: s.historyKeys.map((id) => Store.track(id)).filter(Boolean),
    };
    return (map[tab] || []).map((t) => t.id);
  }

  Store.registerRenderer('r1', 'android', renderMobileR1);

  // ---- R1 Android Actions ----
  const acts = {
    'r1-tab': (el, ev, s) => {
      const t = el.dataset.val || 'home';
      s.selectionMode = false; s.selected = [];
      if (t === 'home') { s.route = 'home'; Store.navigate('home', {}, { recordHistory: false }); }
      else if (t === 'library') { s.libraryTabR1M = s.libraryTabR1M || 'songs'; Store.navigate('library', { libTab: s.libraryTabR1M }, { recordHistory: false }); s.libraryTabR1M = s.navParams.libTab || s.libraryTabR1M || 'songs'; }
      else if (t === 'search') { Store.navigate('search', {}, { recordHistory: false }); }
      else if (t === 'queues-hub') { Store.navigate('queues-hub', {}, { recordHistory: false }); }
      Store.render({ full: true });
    },
    'r1-goto-lib-tab': (el, ev, s) => {
      const tab = el.dataset.tab || 'songs';
      s.libraryTabR1M = tab;
      s.route = 'library'; s.navParams = { libTab: tab };
      s.selectionMode = false; s.selected = [];
      Store.navigate('library', { libTab: tab });
      s.libraryTabR1M = tab; s.route = 'library';
      Store.render({ full: true });
    },
    'r1-lib-cap': (el, ev, s) => {
      const tab = el.dataset.val || 'songs';
      s.libraryTabR1M = tab;
      if (s.route !== 'library') { s.navStack.push({ route: s.route, params: s.navParams || {}, homeSection: s.homeSectionAndroid, libTab: s.libraryTabAndroid, folderPath: s.folderPath }); }
      s.route = 'library'; s.navParams = { libTab: tab };
      s.selected = []; s.selectionMode = false;
      Store.render({ full: true });
    },
    'r1-folder-go': (el, ev, s) => {
      s.folderPath = el.dataset.path || '';
      s.libraryTabR1M = 'folders'; s.route = 'library'; s.navParams = { libTab: 'folders' };
      Store.render({ full: true });
    },
    'r1-folder-from-search': (el, ev, s) => {
      s.folderPath = el.dataset.path || ''; s.libraryTabR1M = 'folders';
      Store.navigate('library', { libTab: 'folders' });
      s.folderPath = el.dataset.path || ''; s.libraryTabR1M = 'folders'; s.route = 'library';
      Store.render({ full: true });
    },
    'r1-play-from-list': (el, ev, s) => {
      const ids = (el.dataset.list || '').split(',').filter(Boolean);
      Store.playContext(ids, Math.max(0, ids.indexOf(el.dataset.key)), false);
    },
    'r1-play-detail-all': (el, ev, s) => {
      const ids = (el.dataset.list || '').split(',').filter(Boolean);
      Store.playContext(ids, 0, false);
    },
    'open-queue-detail-r1': (el, ev, s) => { Store.navigate('queue-detail', { detailId: Number(el.dataset.id) }); },
    'r1-queues-seg': (el, ev, s) => { s.queuesHubSeg = el.dataset.val || 'named'; Store.render({ full: true }); },
    'r1-save-live-queue': () => Store.openModal('save-queue', { name: L(Store.S, 'Queue', '队列') }),
    'r1-live-idx-play': (el, ev, s) => {
      if (ev.target.closest('button')) return;
      const idx = Number(el.dataset.idx || 0), q = Store.liveQueueIds();
      if (idx >= 0 && idx < q.length) Store.playTrack(q[idx], q, { autoPlay: true });
    },
    'r1-remove-live-idx': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); Store.removeFromLiveQueue(Number(el.dataset.idx || 0)); },
    'r1-load-pl-into-q': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); Store.openModal('load-queue-from-playlist', { queueId: Number(el.dataset.qid) }); },
    'r1-open-player': (el, ev, s) => {
      if (el._swipeSuppress) return;
      if (s.route !== 'player') s.lastNonPlayerRoute = s.route;
      Store.navigate('player', {}, { recordHistory: false });
    },
    'r1-open-tools-sheet': (el, ev, s) => { Store.openSheet('tools', {}); },
    'r1-open-live-queue-sheet': (el, ev, s) => { Store.openSheet('queue', {}); },
    'open-queue-sheet': (el, ev, s) => { Store.openSheet('queue', {}); },
    'open-sort-menu-r1': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('sort', r, { align: 'right' });
    },
    'r1-batch-fav': (el, ev, s) => {
      const list = s.selected.map((id) => Store.track(id)).filter(Boolean);
      const allFav = list.length > 0 && list.every((t) => t.favorite);
      Store.setFavoriteBatch(s.selected, !allFav);
      s.selected = []; s.selectionMode = false;
      Store.render({ full: true });
    },
    'r1-batch-queue': (el, ev, s) => {
      const sel = s.selected.slice();
      s.selected = []; s.selectionMode = false;
      Store.addToQueue(sel, false);
      Store.render({ full: true });
    },
    'r1-batch-toggle-all': (el, ev, s) => {
      const list = (el.dataset.list || '').split(',').filter(Boolean);
      const allOn = list.length > 0 && list.every((id) => s.selected.includes(id));
      s.selectionMode = !allOn;
      s.selected = allOn ? [] : list.slice();
      Store.render({ full: true });
    },
    'row-click-m3': (el, ev, s) => {
      if (ev.target.closest('button') || el._swipeSuppress) return;
      const key = el.dataset.key;
      if (s.selectionMode) {
        if (s.selected.includes(key)) s.selected = s.selected.filter((x) => x !== key); else s.selected.push(key);
        Store.render({ full: true }); return;
      }
      const list = el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : [key];
      Store.playContext(list, Number(el.dataset.pos || 0), false);
    },
    'r1-clear-search': (el, ev, s) => {
      s.searchQuery = '';
      const inp = document.getElementById('r1-search-input');
      if (inp) { inp.value = ''; inp.focus(); }
      const slot = document.querySelector('.js-search-results-slot');
      if (slot) slot.innerHTML = searchResultsR1Inner(s, '');
      Store.render({ full: true });
      const inp2 = document.getElementById('r1-search-input');
      if (inp2) inp2.focus();
    },
    'r1-search-cat': (el, ev, s) => {
      s.searchGroup = el.dataset.val || 'all';
      const slot = document.querySelector('.js-search-results-slot');
      if (slot) slot.innerHTML = searchResultsR1Inner(s, s.searchQuery || '');
      Store.render({ full: true });
      const inp = document.getElementById('r1-search-input'); if (inp) inp.focus();
    },
    'pick-search-history-r1': (el, ev, s) => {
      s.searchQuery = el.dataset.q || ''; s.searchGroup = 'all';
      Store.render({ full: true });
      const inp = document.getElementById('r1-search-input'); if (inp) inp.focus();
    },
    'sys-perm-allow-r1': (el, ev, s) => { s.sysPermDialog = false; s.perm = 'granted'; if (s.route === 'permission-request' || s.route === 'permission-denied') s.route = 'home'; Store.render({ full: true }); },
    'sys-perm-deny-r1': (el, ev, s) => { s.sysPermDialog = false; s.perm = 'denied'; s.route = 'permission-denied'; Store.render({ full: true }); },
    'request-audio-permission-r1': (el, ev, s) => { s.sysPermDialog = true; Store.render({ full: true }); },
    'open-app-settings-r1-mock': (el, ev, s) => { s.perm = 'granted'; Store.toast(L(s, 'Audio permission enabled via simulated system settings', '已在模拟系统设置中允许音频权限')); Store.render({ full: true }); },
    'r1-legacy-home-back': (el, ev, s) => { s.homeSectionAndroid = 'Home'; Store.render({ full: true }); },
  };
  Store.registerActions(acts, 'android:r1');

  // Also override generic 'navigate' for android:r1 so canonical routes like 'songs', 'favorites', 'playlists',
  // 'folders', 'about' map cleanly into R1 new IA without Baseline's homeSection rewriting.
  Store.actionRegistry['navigate'].exact['android:r1'] = (el, ev, s) => {
    const r = el.dataset.route || el.dataset.val || 'home';
    if (r === 'about') { Store.navigate('about', { settingsCatR1: 'about' }); return; }
    if (r === 'queues') { Store.navigate('queues-hub'); return; }
    if (r === 'library' || r === 'home' || r === 'search') {
      Store.navigate(r, { libTab: el.dataset.libtab }, { recordHistory: r !== s.route });
      if (r === 'library') { s.route = 'library'; s.libraryTabR1M = el.dataset.libtab || s.libraryTabR1M || 'songs'; s.navParams = { libTab: s.libraryTabR1M }; Store.render({ full: true }); }
      return;
    }
    Store.navigate(r);
  };
})();
