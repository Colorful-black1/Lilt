/* Android Baseline renderer — mirrors MainActivity routes, HomeScreen sections,
 * LibraryScreens, detail screens, PlayerScreen, Lyrics viewer/editor, settings, EQ,
 * and outer Android surfaces (permission, lockscreen, floating lyrics, notification, widget).
 * UI-only; offline/local state transitions. */
(function () {
  'use strict';
  const D = window.LiltData, U = window.LiltUI, I = window.LiltIcons, Store = window.LiltStore;
  const { esc, fmtDur, mix, rgba } = D;
  const icon = (name, o) => I.icon(name, o);

  function L(s, en, zh) { return s.lang === 'zh' ? zh : en; }

  function choicePill(label, selected, act, data = {}, extra = '') {
    return `<button type="button" class="m3-cpill ${selected ? 'selected' : ''} ${extra}" data-act="${esc(act)}"${U.dataAttrs(data)} aria-selected="${selected ? 'true' : 'false'}">${esc(label)}</button>`;
  }

  function m3IconBtn(o) {
    const sz = o.size || 48;
    return `<button type="button" class="m3-icon-btn ${o.cls || ''}" style="width:${sz}px;height:${sz}px;color:${o.color || 'var(--text)'}" data-act="${esc(o.act || '')}"${U.dataAttrs(o.data)} aria-label="${esc(o.label || '')}" title="${esc(o.label || '')}"${o.disabled ? ' disabled' : ''}>${icon(o.icon, { style: 'm3', px: o.iconSize || 24, filled: o.filled })}</button>`;
  }

  function appBar(s, title, opts = {}) {
    const hasBack = opts.onBack !== false;
    const titleHtml = opts.subtitle != null
      ? `<div class="m3-appbar-title-sm">${esc(title)}</div><div class="m3-appbar-sub">${esc(opts.subtitle)}</div>`
      : `<div class="m3-appbar-title">${esc(title)}</div>`;
    return `<div class="m3-appbar ${hasBack ? 'has-back' : ''} ${opts.transparent ? 'transparent' : ''}">
      ${hasBack ? m3IconBtn({ icon: 'back', act: opts.backAct || 'back', label: L(s, 'Back', '返回'), size: 40, iconSize: 22 }) : ''}
      <div class="m3-appbar-title-wrap">${titleHtml}</div>
      <div class="m3-appbar-actions">${opts.actions || ''}</div>
    </div>`;
  }

  function statusBar(s, lightText = false) {
    const col = lightText ? '#FFFFFF' : 'var(--text)';
    return `<div class="m3-statusbar" style="color:${col}">
      <span style="font-weight:500;letter-spacing:.02em">${esc(s.clockTime || '3:41')}</span>
      <span class="st-icons">
        <svg width="17" height="13" viewBox="0 0 20 15" fill="currentColor" aria-hidden="true"><path d="M10 12.2 7.6 9.8a3.4 3.4 0 0 1 4.8 0L10 12.2Zm0-3.6c-1.9 0-3.6.7-4.9 1.9L3.6 9a9.2 9.2 0 0 1 12.8 0l-1.5 1.5A6.8 6.8 0 0 0 10 8.6Zm0-3.5c-3 0-5.7 1.2-7.7 3.1L.8 6.6a13 13 0 0 1 18.4 0l-1.5 1.5A10.8 10.8 0 0 0 10 5.1Z"/></svg>
        <svg width="15" height="13" viewBox="0 0 18 15" fill="currentColor" aria-hidden="true"><rect x="1" y="9" width="2.5" height="5" rx=".6"/><rect x="5" y="6.5" width="2.5" height="7.5" rx=".6"/><rect x="9" y="4" width="2.5" height="10" rx=".6"/><rect x="13" y="1" width="2.5" height="13" rx=".6"/></svg>
        <span class="st-batt">86</span>
      </span>
    </div>`;
  }

  function navBar(s) {
    if (s.navStyle === '3btn') {
      return `<div class="m3-navbar">
        <button type="button" class="nav3-btn" data-act="back" aria-label="返回"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M15 5 6 12l9 7Z"/></svg></button>
        <button type="button" class="nav3-btn" data-act="android-home-press" aria-label="主屏幕"><svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="8"/></svg></button>
        <button type="button" class="nav3-btn" data-act="android-recents-press" aria-label="最近任务"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="5" y="5" width="14" height="14" rx="1.5"/></svg></button>
      </div>`;
    }
    return `<div class="m3-navbar"><span class="gesture-pill"></span></div>`;
  }

  // Android fallback cover colors (Components.kt fallbackCoverColors)
  function androidCoverColors(song) {
    const pair = U.androidArtColors(song ? (song.androidAlbumId || song.id) : 0);
    const base = mix(pair[0], '#050507', 0.52);
    const deep = mix(pair[0], '#020203', 0.78);
    const tint = mix(pair[1], '#FFFFFF', 0.16);
    const glow = mix(pair[1], pair[0], 0.26);
    return { base, deep, tint, glow, pair };
  }

  function immersiveBackdropStyle(s, dim = 1) {
    const tr = Store.currentTrack();
    if (s.pack !== 'classic') {
      // Named packs use signature backdrop (ThemeBackground/ImmersiveBackdrop).
      const packBg = { genshin: ['#F7F1E6', '#ECE2CF'], soft: ['#FBFAF7', '#F0EFE8'], zzz: ['#171710', '#0A0A07'], neon: ['#1B1030', '#05030C'], custom: ['#1C172B', '#120E1C'] }[s.pack];
      if (packBg) return `background: linear-gradient(170deg, ${packBg[0]}, ${packBg[1]});`;
    }
    const c = androidCoverColors(tr);
    // Darken for dim factor
    const bgTop = mix(c.base, '#000000', dim < 1 ? 0.15 + (1 - dim) * 0.2 : 0.18);
    const bgBot = mix(c.deep, '#000000', 0.12);
    return `background: radial-gradient(ellipse at 50% 28%, ${rgba(c.tint, 0.14 * dim)}, transparent 55%), linear-gradient(180deg, ${bgTop} 0%, ${bgBot} 100%);`;
  }

  // ---- Bottom PlayerQueueBar (QueueButton + MiniPlayer) ----
  function playerQueueBarHtml(s) {
    const tr = Store.currentTrack();
    if (!tr) return '';
    const fav = !!tr.favorite;
    const m = D.modeMeta(s.mode, s.lang);
    const modeCol = s.mode === 'sequential' ? 'var(--muted)' : 'var(--accent)';
    const modeBtn = `<button type="button" class="m3-icon-btn" style="width:40px;height:40px" data-act="cycle-mode" aria-label="${esc(m.label)}" title="${esc(m.label)}">${icon(m.icon, { style: 'm3', px: 22, color: modeCol })}</button>`;
    const playBtn = `<button type="button" class="m3-icon-btn" style="width:40px;height:40px" data-act="toggle-play" aria-label="${esc(L(s, 'Play or pause', '播放或暂停'))}" title="${esc(L(s, 'Play or pause', '播放或暂停'))}">${icon(s.playing ? 'pause' : 'play', { style: 'm3', px: 25, color: 'var(--accent)' })}</button>`;
    const heartBtn = `<button type="button" class="m3-icon-btn m3-fav-btn ${fav ? 'is-fav' : ''}" style="width:40px;height:40px;color:${fav ? D.FAV_RED : 'var(--muted)'}" data-act="toggle-favorite" data-key="${esc(tr.id)}" aria-label="${esc(fav ? L(s, 'Remove favorite', '取消收藏') : L(s, 'Favorite', '收藏'))}">${U.heartSvg(fav, 22)}</button>`;

    const stripInfo = (song, labelPrefix) => `<div class="mini-strip-text">${labelPrefix ? `<div style="font-size:10px;color:var(--accent);line-height:12px">${esc(labelPrefix)}</div>` : ''}<div class="mini-strip-title">${esc(song.title)}</div><div class="mini-strip-artist">${esc(song.artist)}</div></div>`;

    const qIds = Store.liveQueueIds();
    const qi = qIds.indexOf(s.currentId);
    const nextT = qIds.length ? Store.track(qIds[(qi + 1) % qIds.length]) : null;
    const prevT = qi > 0 ? Store.track(qIds[qi - 1]) : (s.previousAlways || s.position > 10 || s.mode !== 'sequential' ? tr : null);
    const prevLabel = prevT && prevT.id === tr.id ? L(s, 'Restart', '从头播放') : L(s, 'Previous', '上一首');

    return `<div class="m3-bottom">
      ${s.queueIds.length > 0 ? `<div class="m3-queue-btn" data-act="open-queue-sheet" role="button" aria-label="${esc(L(s, 'Playback queue', '播放队列'))}">
        ${icon('queue', { style: 'm3', px: 19, color: 'var(--accent)' })}
        <span class="qb-label">${esc(L(s, 'Playback queue', '播放队列'))}</span>
        <span class="qb-count">${s.queueIds.length === 1 ? L(s, '1 track', '1 首') : L(s, `${s.queueIds.length} tracks`, `${s.queueIds.length} 首`)}</span>
      </div>` : ''}
      <div class="m3-mini" data-mini-root="1">
        <div class="m3-mini-prog"><div class="m3-mini-prog-fill js-progress-fill" style="width:${((s.position / (tr.duration || 1)) * 100).toFixed(2)}%"></div></div>
        <div class="m3-mini-row">
          <div class="m3-mini-swipe js-mini-swipe" data-act="open-player" role="button" aria-label="${esc(tr.title)}" title="${esc(L(s, '左右滑动切歌，点击打开播放页', '左右滑动切歌，点击打开播放页'))}">
            <div class="mini-strip js-mini-cur-strip">${U.coverHtml(tr, { size: 44, radius: 10, mode: 'android' })}${stripInfo(tr, '')}</div>
            ${prevT ? `<div class="mini-strip mini-strip-abs js-mini-neighbor-prev" style="transform:translateX(-100%);opacity:0">${U.coverHtml(prevT, { size: 44, radius: 10, mode: 'android' })}${stripInfo(prevT, prevLabel)}</div>` : ''}
            ${nextT ? `<div class="mini-strip mini-strip-abs js-mini-neighbor-next" style="transform:translateX(100%);opacity:0">${U.coverHtml(nextT, { size: 44, radius: 10, mode: 'android' })}${stripInfo(nextT, L(s, 'Next', '下一首'))}</div>` : ''}
          </div>
          <div class="m3-mini-ctrls">${modeBtn}${playBtn}${heartBtn}</div>
        </div>
      </div>
      ${navBar(s)}
    </div>`;
  }

  function fabCol(s, listIds) {
    return `<div class="m3-fab-col">
      <button type="button" class="m3-fab-mini" data-act="locate-current" aria-label="${esc(L(s, 'Locate current song', '定位当前歌曲'))}" title="${esc(L(s, 'Locate current song', '定位当前歌曲'))}">${icon('locate', { px: 19 })}</button>
      <button type="button" class="m3-fab-mini" data-act="scroll-top" aria-label="${esc(L(s, 'Back to top', '回到顶部'))}" title="${esc(L(s, 'Back to top', '回到顶部'))}">${icon('top', { px: 18 })}</button>
    </div>`;
  }

  function selBarM3(s, listIds) {
    const n = s.selected.length;
    const selTracks = s.selected.map((id) => Store.track(id)).filter(Boolean);
    const allFav = selTracks.length > 0 && selTracks.every((t) => t.favorite);
    return `<div class="m3-sel-bar">
      ${m3IconBtn({ icon: 'close', act: 'cancel-selection', label: L(s, 'Cancel selection', '取消多选'), size: 44, iconSize: 22 })}
      <span class="m3-sel-count">${n ? L(s, `${n} selected`, `已选择 ${n} 首`) : L(s, 'Selection', '多选歌曲')}</span>
      ${m3IconBtn({ icon: 'heart', filled: allFav, act: 'm3-batch-fav', label: L(s, 'Favorite', '收藏'), size: 44, iconSize: 22, color: allFav ? D.FAV_RED : 'var(--text)' })}
      ${m3IconBtn({ icon: 'queue', act: 'sel-add-queue', label: L(s, 'Add to queue', '加入队列'), size: 44, iconSize: 22, data: {} })}
      ${m3IconBtn({ icon: 'playlistAdd', act: 'open-add-to-playlist-sel', label: L(s, 'Add to playlist', '加入歌单'), size: 44, iconSize: 22 })}
      <button type="button" class="m3-sel-text-btn" data-act="select-all" data-list="${esc(listIds.join(','))}">${esc(n >= listIds.length && n > 0 ? L(s, 'None', '全不选') : L(s, 'All', '全选'))}</button>
    </div>`;
  }

  // ---- Song list section (Songs / Favorites / Recent / MostPlayed) ----
  function songListSection(s, opts) {
    const narrow = window.innerWidth < 400;
    const favSort = !!opts.favorites;
    const list = Store.sortedTracks(opts.tracks || [], favSort, opts.explicitSort || null);
    const listIds = list.map((t) => t.id);
    const sort = Store.activeSort(favSort);
    const countText = opts.countLabel || D.songsLabel(list.length, s.lang);
    const canSort = opts.sortable !== false && opts.emptyStatic !== true;

    if (!list.length && !opts.showControlsWhenEmpty) {
      return U.emptyState({
        android: true, title: opts.emptyTitle || L(s, 'No songs yet', '还没有歌曲'),
        body: opts.emptyBody || L(s, 'Scan your device, then songs appear here.', '扫描设备后，歌曲会显示在这里。'),
        action: opts.emptyActionHtml || `<button type="button" class="m3-cpill selected" data-act="m3-go-library">${esc(L(s, 'Browse songs', '去曲库找歌'))}</button>`,
      });
    }

    let bar = '';
    if (s.selectionMode) bar = selBarM3(s, listIds);
    else {
      bar = `<div class="m3-count-bar">
        <span class="m3-count-label">${esc(countText)}</span>
        ${canSort ? m3IconBtn({ icon: 'sort', act: 'open-sort-menu', label: L(s, 'Sort', '排序'), iconSize: 22 }) : ''}
        ${opts.selectable !== false ? m3IconBtn({ icon: 'checklist', act: 'toggle-selection-mode', label: L(s, 'Select songs', '多选歌曲'), iconSize: 22 }) : ''}
      </div>`;
    }

    const rows = list.map((t, i) => U.songRowM3({
      song: t, current: t.id === s.currentId, selected: s.selected.includes(t.id),
      selectionMode: s.selectionMode, narrow, index: i, listIds: listIds.join(','),
      lang: s.lang, ctx: opts.ctx || 'library', ctxId: opts.ctxId || '',
      subtitle: opts.subtitleFn ? opts.subtitleFn(t) : null,
      onRemoveSupported: opts.onRemoveSupported,
    })).join('');

    return `<div class="m3-scroll" data-scroll-id="${esc(opts.scrollId || 'songlist')}" style="position:relative">
      <div style="position:sticky;top:0;z-index:15;background:var(--bg)">${bar}</div>
      ${rows}
      <div style="height:18px"></div>
      ${fabCol(s, listIds)}
    </div>`;
  }

  function sortMenuButtonHtml(s) { return ''; }

  // ---- LibraryBrowser (Songs, Albums, Artists, Favorites, Recent, MostPlayed, History, Bookmarks) ----
  const LIB_CHIPS = [
    { id: 'songs', zh: '歌曲', en: 'Songs' },
    { id: 'albums', zh: '专辑', en: 'Albums' },
    { id: 'artists', zh: '艺术家', en: 'Artists' },
    { id: 'recent', zh: '最近添加', en: 'Recent' },
    { id: 'leaderboard', zh: '排行榜', en: 'Leaderboard' },
    { id: 'history', zh: '历史', en: 'History' },
    { id: 'bookmarks', zh: '书签', en: 'Bookmarks' },
  ];

  function libraryBrowserHtml(s, opts = {}) {
    const fixed = opts.fixedSection || null;
    const tab = fixed || s.libraryTabAndroid || 'songs';
    const showChips = !opts.hideChips && !fixed;
    const vis = Store.visibleTracks();

    let inner = '';
    if (tab === 'songs') {
      inner = songListSection(s, { tracks: vis, ctx: 'library', countLabel: D.songsLabel(vis.length, s.lang), scrollId: 'lib-songs' });
    } else if (tab === 'favorites') {
      const favs = vis.filter((t) => t.favorite);
      inner = songListSection(s, {
        tracks: favs, favorites: true, ctx: 'favorites', countLabel: D.songsLabel(favs.length, s.lang), scrollId: 'lib-fav',
        emptyTitle: L(s, 'No favorites yet', '还没有喜欢的歌曲'),
        emptyBody: L(s, 'Tap the heart beside a song to save it here.', '点击歌曲旁的心形即可收藏到这里。'),
        showControlsWhenEmpty: false,
        emptyActionHtml: `<button type="button" class="m3-cpill selected" data-act="m3-go-library">${esc(L(s, 'Browse songs', '去曲库找歌'))}</button>`,
      });
    } else if (tab === 'recent') {
      const rec = vis.slice().sort((a, b) => b.dateAdded - a.dateAdded);
      inner = songListSection(s, {
        tracks: rec, sortable: false, ctx: 'recent', countLabel: s.lang === 'zh' ? `${rec.length} 首最近添加` : `${rec.length} recent songs`, scrollId: 'lib-recent',
        emptyTitle: L(s, 'No recent additions', '还没有最近添加'),
        emptyBody: L(s, 'Newly scanned songs are listed here first.', '新扫描到的歌曲会排在这里。'),
      });
    } else if (tab === 'leaderboard') {
      const most = vis.filter((t) => t.playCount > 0).sort((a, b) => b.playCount - a.playCount || b.lastPlayed - a.lastPlayed);
      inner = songListSection(s, {
        tracks: most, sortable: false, ctx: 'leaderboard', countLabel: s.lang === 'zh' ? `${most.length} 首播放过的歌曲` : `${most.length} played songs`, scrollId: 'lib-board',
        subtitleFn: (t) => `${s.lang === 'zh' ? `播放 ${t.playCount} 次` : (t.playCount === 1 ? '1 play' : `${t.playCount} plays`)} · ${t.artist}`,
        emptyTitle: L(s, 'No play counts yet', '还没有播放次数'),
        emptyBody: L(s, 'A play is counted after 30% of a track.', '播放到 30% 后会计入一次播放。'),
      });
    } else if (tab === 'history') {
      const hList = s.historyKeys.map((id) => Store.track(id)).filter(Boolean);
      inner = songListSection(s, {
        tracks: hList, sortable: false, ctx: 'history', countLabel: s.lang === 'zh' ? `${hList.length} 条记录` : `${hList.length} plays`, scrollId: 'lib-hist',
        showControlsWhenEmpty: false,
        emptyTitle: L(s, 'No playback history', '还没有播放历史'),
        emptyBody: L(s, 'Songs you play are listed here, newest first.', '播放过的歌曲会按时间倒序显示。'),
        subtitleFn: (t) => `${t.artist} · ${D.whenLabel(t.lastPlayed, s.lang)}`,
      });
      if (!s.selectionMode && hList.length) {
        // History clear button next to count
        inner = inner.replace(`</div>\n      <div`, `<button type="button" class="m3-sel-text-btn" data-act="clear-history-prompt" style="margin-left:8px">${esc(L(s, 'Clear', '清空'))}</button></div>\n      <div`);
      }
    } else if (tab === 'albums') {
      inner = albumListSection(s, vis);
    } else if (tab === 'artists') {
      inner = artistListSection(s, vis);
    } else if (tab === 'bookmarks') {
      inner = bookmarksSection(s, vis);
    }

    return `<div style="display:flex;flex-direction:column;height:100%;min-height:0">
      ${showChips ? `<div class="m3-chip-row">${LIB_CHIPS.map((c) => choicePill(L(s, c.en, c.zh), tab === c.id, 'm3-lib-chip', { val: c.id })).join('')}</div>` : ''}
      <div style="flex:1;min-height:0;position:relative">${inner}</div>
    </div>`;
  }

  function albumListSection(s, vis) {
    const albums = Store.getAlbums(vis);
    const isGrid = s.folderLayoutAndroid !== 'list'; // reuse folderLayoutAndroid? Use albumLayoutAndroid!
    const grid = (s.albumLayoutAndroid || 'grid') === 'grid';
    const toggle = m3IconBtn({ icon: grid ? 'list' : 'grid', act: 'toggle-album-layout', label: grid ? L(s, 'List layout', '列表布局') : L(s, 'Grid layout', '网格布局'), iconSize: 22 });
    if (!albums.length) return U.emptyState({ android: true, title: L(s, 'No albums yet', '还没有专辑'), body: L(s, 'Albums are grouped from the tags in your files.', '专辑会根据文件标签自动分组。') });
    const bar = `<div class="m3-count-bar"><span class="m3-count-label">${esc(D.albumsLabel(albums.length, s.lang))}</span>${toggle}</div>`;
    if (grid) {
      return `<div class="m3-scroll" data-scroll-id="lib-albums">
        <div style="position:sticky;top:0;background:var(--bg);z-index:10">${bar}</div>
        <div class="m3-album-grid">${albums.map((a) => `
          <div class="m3-album-card" data-act="open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}" role="button" tabindex="0">
            ${U.coverHtml({ androidAlbumId: a.albumId, title: a.name }, { size: 120, radius: 14, mode: 'android', cls: 'album-full', style: 'width:100%;height:auto;aspect-ratio:1/1' })}
            <div class="m3-album-name">${esc(a.name)}</div>
            <div class="m3-album-sub">${esc(a.artist)} · ${esc(D.tracksLabel(a.songs.length, s.lang))}</div>
          </div>`).join('')}</div>
        <div style="height:20px"></div>
      </div>`;
    }
    return `<div class="m3-scroll" data-scroll-id="lib-albums-list">
      ${bar}
      ${albums.map((a) => `<div class="m3-folder-row" data-act="open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">
        ${U.coverHtml({ androidAlbumId: a.albumId, title: a.name }, { size: 52, radius: 10, mode: 'android' })}
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:15px;font-weight:500">${esc(a.name)}</div><div class="ellip muted" style="font-size:12.5px;margin-top:2px">${esc(a.artist)} · ${esc(D.tracksLabel(a.songs.length, s.lang))}</div></div>
        ${m3IconBtn({ icon: 'play', filled: true, act: 'play-album', data: { name: a.name, artist: a.artist }, label: L(s, 'Play album', '播放专辑'), size: 44, iconSize: 22, color: 'var(--accent)' })}
      </div>`).join('')}
    </div>`;
  }

  function artistListSection(s, vis) {
    const artists = Store.getArtists(vis);
    if (!artists.length) return U.emptyState({ android: true, title: L(s, 'No artists yet', '还没有艺术家'), body: L(s, 'Artist names come from the tags in your files.', '艺术家名称来自文件标签。') });
    const listIds = vis.map((t) => t.id);
    return `<div class="m3-scroll" data-scroll-id="lib-artists">
      <div class="m3-count-bar"><span class="m3-count-label">${esc(s.lang === 'zh' ? `${artists.length} 位艺术家` : `${artists.length} artists`)}</span></div>
      ${artists.map((a) => `<div class="m3-folder-row" data-act="open-artist" data-name="${esc(a.name)}">
        <div style="width:52px;height:52px;border-radius:50%;background:var(--surface-hi);color:var(--accent);display:flex;align-items:center;justify-content:center;font-size:19px;font-weight:600;flex:none">${esc(Array.from(a.name)[0] || '♪')}</div>
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:15px;font-weight:500">${esc(a.name)}</div><div class="muted" style="font-size:12.5px;margin-top:2px">${esc(s.lang === 'zh' ? `${a.albumCount} 张专辑 · ${a.songs.length} 首` : `${a.albumCount} albums · ${a.songs.length} songs`)}</div></div>
        ${m3IconBtn({ icon: 'play', filled: true, act: 'play-artist', data: { name: a.name }, label: L(s, 'Play artist', '播放艺术家'), size: 44, iconSize: 22, color: 'var(--accent)' })}
      </div>`).join('')}
      <div style="height:20px"></div>
    </div>`;
  }

  function bookmarksSection(s, vis) {
    const entries = [];
    vis.forEach((t) => { (t.bookmarks || []).forEach((b, bi) => entries.push({ t, b, bi })); });
    entries.sort((a, b) => b.b.created - a.b.created);
    if (!entries.length) return U.emptyState({ android: true, title: L(s, 'No bookmarks yet', '还没有书签'), body: L(s, 'Open the player and add a bookmark to remember a moment in a song.', '打开播放页，添加书签即可记住歌曲中的位置。') });
    return `<div class="m3-scroll" data-scroll-id="lib-bookmarks">
      <div class="m3-count-bar"><span class="m3-count-label">${esc(s.lang === 'zh' ? `${entries.length} 个书签` : `${entries.length} bookmarks`)}</span></div>
      ${entries.map(({ t, b, bi }) => `<div class="m3-srow" data-act="bookmark-seek-song" data-key="${esc(t.id)}" data-pos="${b.position}">
        <div class="m3-srow-main" style="cursor:pointer">
          <div style="width:46px;height:46px;border-radius:10px;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;flex:none">${icon('bookmark', { style: 'm3', px: 24 })}</div>
          <div class="m3-srow-text">
            <div class="m3-srow-title ellip">${esc(b.note || L(s, `Bookmark at ${fmtDur(b.position)}`, `书签 ${fmtDur(b.position)}`))}</div>
            <div class="m3-srow-sub ellip">${esc(t.title)} · ${fmtDur(b.position)}</div>
          </div>
          <div class="m3-srow-tail">${m3IconBtn({ icon: 'trash', act: 'delete-bookmark', data: { key: t.id, idx: bi }, label: L(s, 'Delete bookmark', '删除书签'), size: 40, iconSize: 20, color: 'var(--muted)' })}</div>
        </div>
      </div>`).join('')}
    </div>`;
  }

  // ---- Home dashboard / Playlist / Folder sections ----
  function listenStats() {
    const r = D.listenStatsForDays(Store.S.listenDays || {});
    return { all: r.total, week: r.week, today: r.today };
  }
  function fmtStatDur(sec, unit, lang) {
    const useMinutes = unit === 'minutes';
    if (!useMinutes) return D.fmtTotal(sec, lang);
    const m = Math.floor(Math.max(0, sec) / 60);
    return lang === 'zh' ? `${m} 分钟` : `${m} min`;
  }

  function homeDashboardHtml(s) {
    const vis = Store.visibleTracks();
    const favCount = s.tracks.filter((t) => t.favorite).length;
    const stats = listenStats();
    const unit = s.statsUnit || 'auto';
    const unitLbl = unit === 'auto' ? L(s, 'Auto', '自动') : unit === 'hours' ? L(s, 'Hours', '小时') : L(s, 'Minutes', '分钟');

    const historyTracks = s.historyKeys.map((id) => Store.track(id)).filter(Boolean).slice(0, 8);
    const mostPlayed = vis.filter((t) => t.playCount > 0).sort((a, b) => b.playCount - a.playCount || b.lastPlayed - a.lastPlayed).slice(0, 3);
    const recentAdded = vis.slice().sort((a, b) => b.dateAdded - a.dateAdded || D.cmpText(a.title, b.title)).slice(0, 5);
    const tree = Store.getFolderTree(vis);
    const folderCount = tree.root.children.length;

    const quickCard = (icoName, color, num, label, act, data) => `<button type="button" class="m3-quick-card" data-act="${act}"${U.dataAttrs(data || {})}>
      <span class="q-ico" style="color:${color}">${icon(icoName, { style: 'm3', px: 25, filled: icoName === 'heart' })}</span>
      <span class="q-num">${num}</span><span class="q-label">${esc(label)}</span>
    </button>`;

    const heading = (zh, en, target) => `<div class="m3-home-heading"><span class="h-title">${esc(L(s, en, zh))}</span><button type="button" data-act="m3-open-library-tab" data-tab="${target}">${esc(L(s, 'All', '全部'))}</button></div>`;

    return `<div class="m3-scroll" data-scroll-id="home-dash">
      <div class="m3-home-hero-wrap">
        <div class="m3-listen-card">
          <div class="m3-listen-top">
            <span>${esc(L(s, 'All time', '累计听歌'))}</span>
            <button type="button" class="m3-listen-unit" data-act="cycle-stats-unit">${esc(unitLbl)}</button>
          </div>
          <div class="m3-listen-big">${esc(fmtStatDur(stats.all, unit, s.lang))}</div>
          <div class="m3-listen-bottom">
            <div class="m3-listen-cell"><div class="k">${esc(L(s, 'Today', '今日'))}</div><div class="v">${esc(fmtStatDur(stats.today, unit, s.lang))}</div></div>
            <div class="m3-listen-cell"><div class="k">${esc(L(s, 'This week', '本周'))}</div><div class="v">${esc(fmtStatDur(stats.week, unit, s.lang))}</div></div>
            <button type="button" class="m3-listen-rank" data-act="m3-open-library-tab" data-tab="leaderboard">${esc(L(s, 'Leaderboard', '排行榜'))} →</button>
          </div>
        </div>
        <div class="m3-quick-grid">
          ${quickCard('heart', D.FAV_RED, favCount, L(s, 'Favorites', '我喜欢'), 'm3-quick-section', { sec: 'Favorites' })}
          ${quickCard('playlists', 'var(--accent)', vis.length, L(s, 'Library', '曲库'), 'm3-quick-section', { sec: 'Library' })}
          ${quickCard('queue', 'var(--accent)', s.playlists.length, L(s, 'Playlists', '歌单'), 'm3-quick-section', { sec: 'Playlists' })}
          ${quickCard('folder', 'var(--accent)', folderCount, L(s, 'Folders', '文件夹'), 'm3-quick-section', { sec: 'Folders' })}
        </div>
      </div>
      ${historyTracks.length ? `${heading('最近播放', 'Recently played', 'history')}
        <div class="m3-recent-row">${historyTracks.map((t) => `<div class="m3-recent-card" data-act="play-recent-item" data-key="${esc(t.id)}" data-list="${historyTracks.map((x) => x.id).join(',')}">
          ${U.coverHtml(t, { size: 118, radius: 16, mode: 'android', style: 'width:100%;height:auto;aspect-ratio:1/1' })}
          <div class="m3-recent-title" style="color:${t.id === s.currentId ? 'var(--accent)' : 'var(--text)'}">${esc(t.title)}</div>
          <div class="m3-recent-artist">${esc(t.artist)}</div>
        </div>`).join('')}</div>` : ''}
      ${mostPlayed.length ? `${heading('排行榜', 'Leaderboard', 'leaderboard')}
        ${mostPlayed.map((t, i) => U.songRowM3({ song: t, current: t.id === s.currentId, index: i, listIds: mostPlayed.map((x) => x.id).join(','), lang: s.lang, narrow: window.innerWidth < 400, subtitle: s.lang === 'zh' ? `播放 ${t.playCount} 次 · ${t.artist}` : `${t.playCount} plays · ${t.artist}`, ctx: 'home' })).join('')}` : ''}
      ${recentAdded.length ? `${heading('最近添加', 'Recently added', 'recent')}
        ${recentAdded.map((t, i) => U.songRowM3({ song: t, current: t.id === s.currentId, index: i, listIds: recentAdded.map((x) => x.id).join(','), lang: s.lang, narrow: window.innerWidth < 400, ctx: 'home' })).join('')}` : ''}
      <div style="height:22px"></div>
    </div>`;
  }

  function playlistBrowserHtml(s) {
    return `<div class="m3-scroll" data-scroll-id="pl-browser">
      <div style="display:flex;gap:8px;padding:10px 16px">
        <button type="button" class="m3-add-chip" data-act="open-new-playlist">${icon('add', { px: 17 })}<span>${esc(L(s, 'New playlist', '新建歌单'))}</span></button>
        <button type="button" class="m3-add-chip" data-act="import-m3u-demo">${icon('upload', { px: 16 })}<span>${esc(L(s, 'Import M3U', '导入 M3U'))}</span></button>
      </div>
      ${!s.playlists.length ? U.emptyState({ android: true, title: L(s, 'No playlists yet', '还没有歌单'), body: L(s, 'Make a list for a mood, a trip or a set of favourites.', '按心情、旅程或收藏创建自己的歌单。') })
        : s.playlists.map((p) => {
          const coverS = p.songs.length ? Store.track(p.songs[0]) : { androidAlbumId: p.id, title: p.name };
          return `<div class="m3-pl-row" data-act="open-playlist-detail" data-id="${p.id}">
            ${U.coverHtml(coverS || { androidAlbumId: p.id }, { size: 56, radius: 12, mode: 'android' })}
            <div class="grow" style="min-width:0">
              <div class="ellip" style="font-size:16px;font-weight:500;color:var(--text)">${esc(p.name)}</div>
              <div class="muted" style="font-size:13px;margin-top:2px">${esc(D.tracksLabel(p.songs.length, s.lang))}</div>
            </div>
            ${m3IconBtn({ icon: 'chevronRight', label: L(s, 'Open', '打开'), size: 40, iconSize: 20, color: 'var(--muted)', act: 'open-playlist-detail', data: { id: p.id } })}
          </div>`;
        }).join('')}
      <div style="height:20px"></div>
    </div>`;
  }

  function folderBrowserHtml(s) {
    const vis = Store.visibleTracks();
    const tree = Store.getFolderTree(vis);
    const curPath = s.folderPath || '';
    const curNode = tree.nodes.get(curPath) || tree.root;
    const childPaths = curNode.children || [];
    const directSongs = Store.sortedTracks((curNode.direct || []).map((id) => Store.track(id)).filter(Boolean));
    // All songs recursively under current folder for Play all
    const allHere = curPath ? Store.tracksInFolder(curPath) : vis;
    const crumbParts = curPath ? curPath.split('/') : [];

    const crumb = `<div class="m3-crumb-bar">
      <div class="grow no-scrollbar" style="display:flex;align-items:center;overflow-x:auto;white-space:nowrap">
        <span class="m3-crumb-root" data-act="folder-crumb" data-path="">${esc(L(s, 'Library', '曲库'))}</span>
        ${crumbParts.map((part, i) => {
          const p = crumbParts.slice(0, i + 1).join('/');
          return `<span class="muted" style="margin:0 3px">/</span><span class="m3-crumb-seg" data-act="folder-crumb" data-path="${esc(p)}">${esc(part)}</span>`;
        }).join('')}
      </div>
      ${m3IconBtn({ icon: 'refresh', act: 'rescan-demo', label: L(s, 'Rescan', '重新扫描'), size: 40, iconSize: 22 })}
    </div>`;

    return `<div style="position:relative;flex:1;min-height:0">
      <div class="m3-scroll" data-scroll-id="folder-browser">
        ${crumb}
        ${allHere.length ? `<div style="display:flex;gap:8px;padding:4px 16px 6px">
          <button type="button" class="m3-m3-btn-pill primary" data-act="play-list-ids" data-list="${allHere.map((t) => t.id).join(',')}">${icon('play', { style: 'm3', px: 20, filled: true })}<span>${esc(L(s, 'Play all', '全部播放'))}</span></button>
          <button type="button" class="m3-m3-btn-pill surface" data-act="shuffle-list-ids" data-list="${allHere.map((t) => t.id).join(',')}">${icon('shuffle', { px: 18 })}<span>${esc(L(s, 'Shuffle', '随机'))}</span></button>
        </div>` : ''}
        ${childPaths.length ? `<div class="m3-section-title"><span>${esc(L(s, 'Folders', '文件夹'))}</span></div>
          ${childPaths.map((cp, idx) => {
            const n = tree.nodes.get(cp);
            const songs = Store.tracksInFolder(cp);
            const seedCol = D.ART_PALETTES[Math.abs(D.javaHash(cp)) % 5][0];
            return `<div class="m3-folder-row" data-act="folder-crumb" data-path="${esc(cp)}">
              <div class="m3-folder-ico-box" style="background:linear-gradient(135deg, ${seedCol}, ${D.ART_PALETTES[Math.abs(D.javaHash(cp)) % 5][1]})">${icon('folder', { style: 'm3', px: 26 })}</div>
              <div class="grow" style="min-width:0"><div class="ellip" style="font-size:15px;font-weight:500">${esc(n.name)}</div><div class="muted" style="font-size:12.5px;margin-top:2px">${esc(D.tracksLabel(n.totalCount, s.lang))} · ${esc(fmtDur(n.totalDur))}</div></div>
              ${m3IconBtn({ icon: 'play', filled: true, act: 'play-folder', data: { path: cp }, label: L(s, 'Play', '播放'), size: 44, iconSize: 22, color: 'var(--accent)' })}
            </div>`;
          }).join('')}` : ''}
        ${directSongs.length ? `<div class="m3-section-title"><span>${esc(L(s, 'Tracks here', '此处的歌曲'))}</span>${m3IconBtn({ icon: 'sort', act: 'open-sort-menu', label: L(s, 'Sort', '排序'), size: 40, iconSize: 20 })}</div>
          ${directSongs.map((t, i) => U.songRowM3({ song: t, current: t.id === s.currentId, index: i, listIds: directSongs.map((x) => x.id).join(','), lang: s.lang, narrow: window.innerWidth < 400, ctx: 'folder' })).join('')}` : ''}
        ${!childPaths.length && !directSongs.length ? U.emptyState({ android: true, title: L(s, 'This folder is empty', '此文件夹为空'), body: L(s, 'Try the parent folder or rescan.', '返回上级文件夹或重新扫描。') }) : ''}
        <div style="height:22px"></div>
      </div>
      ${fabCol(s, directSongs.map((t) => t.id))}
    </div>`;
  }

  function homeScreenHtml(s) {
    const sec = s.homeSectionAndroid || 'Home';
    const titleMap = { Home: L(s, 'Lilt', 'Lilt 音乐'), Library: L(s, 'Library', '曲库'), Favorites: L(s, 'Favorites', '我喜欢'), Playlists: L(s, 'Playlists', '歌单'), Folders: L(s, 'Folders', '文件夹') };
    const actions = `${m3IconBtn({ icon: 'search', act: 'navigate', data: { route: 'search' }, label: L(s, 'Search', '搜索') })}${m3IconBtn({ icon: 'queue', act: 'navigate', data: { route: 'queues' }, label: L(s, 'Queues', '队列') })}${m3IconBtn({ icon: 'settings', act: 'navigate', data: { route: 'settings' }, label: L(s, 'Settings', '设置') })}`;

    let body = '';
    const vis = Store.visibleTracks();
    if (!vis.length && (sec === 'Home' || sec === 'Library' || sec === 'Folders') && s.tracks.length > 0) {
      body = emptyLibraryGuideHtml(s, true);
    } else if (!s.tracks.length && sec !== 'Playlists') {
      body = emptyLibraryGuideHtml(s, false);
    } else if (sec === 'Home') body = homeDashboardHtml(s);
    else if (sec === 'Library') body = libraryBrowserHtml(s);
    else if (sec === 'Favorites') body = libraryBrowserHtml(s, { fixedSection: 'favorites', hideChips: true });
    else if (sec === 'Playlists') body = playlistBrowserHtml(s);
    else if (sec === 'Folders') body = folderBrowserHtml(s);

    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, titleMap[sec], { onBack: sec !== 'Home', actions })}
      ${body}
    </div>` + playerQueueBarHtml(s) + '';
  }

  function emptyLibraryGuideHtml(s, hiddenByRules) {
    const scanning = s.scanState === 'scanning';
    const found = s.tracks.length || 47;
    const title = scanning ? L(s, 'Finding your music', '正在查找你的音乐') : hiddenByRules ? L(s, 'Your music is hidden by folder rules', '音乐被文件夹规则隐藏了') : L(s, 'Add your first songs', '添加你的第一首音乐');
    const body = scanning
      ? L(s, 'Reading the device’s audio library. Songs appear as they are found; you can keep browsing.', '正在读取设备音频库，发现的歌曲会陆续显示，你可以继续浏览其他页面。')
      : hiddenByRules
        ? L(s, `The scan found ${found} songs, but your include and exclude rules hide them. Check folder rules to make your music visible.`, `扫描发现了 ${found} 首歌曲，但被包含与排除规则隐藏。请检查文件夹规则，让音乐重新显示。`)
        : L(s, "Copy audio files into this phone's Music folder, then scan again. If music is already on the phone, check the include and exclude rules. Everything stays on this device.", '将音频文件复制到手机的 Music 文件夹，再重新扫描。如果手机上已有音乐，请检查包含与排除规则。所有内容保留在本机。');
    return `<div class="m3-scroll" style="display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:24px 26px">
      <div style="width:76px;height:76px;border-radius:50%;background:var(--surface);color:var(--accent);display:flex;align-items:center;justify-content:center">${icon('musicNote', { style: 'm3', px: 34 })}</div>
      <div style="font-size:22px;font-weight:700;color:var(--text);margin-top:22px">${esc(title)}</div>
      <div class="muted" style="font-size:14px;line-height:1.55;margin-top:10px;max-width:330px">${esc(body)}</div>
      ${scanning ? `<div style="width:100%;max-width:280px;margin-top:20px;height:4px;border-radius:4px;background:var(--surface-hi);overflow:hidden"><div style="width:55%;height:100%;background:var(--accent)"></div></div><div class="muted" style="font-size:12px;margin-top:8px">${esc(L(s, 'You can play the songs already found.', '已发现的歌曲可以先播放。'))}</div>` : ''}
      <button type="button" class="m3-perm-btn" style="margin-top:24px" data-act="rescan-demo">${esc(L(s, 'Scan device', '扫描设备'))}</button>
      <button type="button" class="m3-sel-text-btn" style="margin-top:8px" data-act="navigate" data-route="rules">${esc(L(s, 'Check folder rules', '检查文件夹规则'))}</button>
    </div>`;
  }

  // ---- Detail pages: Playlist, QueueDetail, Album, Artist ----
  function roundAction(label, iconName, primary, act, data, enabled = true, s) {
    return `<button type="button" class="m3-round-action ${primary ? 'primary' : 'surface'}" data-act="${act}"${U.dataAttrs(data)} ${!enabled ? 'disabled' : ''}>${icon(iconName, { px: 18, style: 'm3', filled: iconName === 'play' })}<span>${esc(label)}</span></button>`;
  }

  function playlistDetailHtml(s) {
    const p = Store.findPlaylist(s.navParams.detailId || s.navParams.id || 101) || s.playlists[0];
    if (!p) return appBar(s, L(s, 'Playlist', '歌单')) + U.emptyState({ android: true, title: L(s, 'Playlist not found', '找不到歌单') });
    const songs = p.songs.map((id) => Store.track(id)).filter(Boolean);
    const totalDur = songs.reduce((a, t) => a + t.duration, 0);
    const listIds = songs.map((t) => t.id).join(',');
    const actions = s.selectionMode ? '' : s.reorderMode
      ? `<button type="button" class="m3-sel-text-btn" data-act="toggle-reorder">${esc(L(s, 'Done', '完成'))}</button>`
      : `${m3IconBtn({ icon: 'playlistAdd', act: 'open-add-songs', data: { pid: p.id }, label: L(s, 'Add songs', '添加歌曲') })}${m3IconBtn({ icon: 'swapVert', act: 'toggle-reorder', label: L(s, 'Reorder', '调整顺序') })}${m3IconBtn({ icon: 'checklist', act: 'toggle-selection-mode', label: L(s, 'Select songs', '多选歌曲') })}${m3IconBtn({ icon: 'moreVert', act: 'playlist-overflow', data: { id: p.id }, label: L(s, 'More', '更多') })}`;

    let body = `<div style="display:flex;flex-direction:column;height:100%;min-height:0">
      ${appBar(s, L(s, 'Playlist', '歌单'), { actions })}
      <div class="m3-detail-head">
        ${U.coverHtml(songs[0] || { androidAlbumId: p.id }, { size: 86, radius: 16, mode: 'android' })}
        <div class="grow" style="min-width:0">
          <div class="m3-detail-title" style="display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden">${esc(p.name)}</div>
          <div class="m3-detail-sub">${esc(D.songsLabel(songs.length, s.lang))} · ${fmtDur(totalDur)}${p.missing.length ? ` · <span class="danger">${p.missing.length} ${esc(L(s, 'missing', '首失效'))}</span>` : ''}</div>
          <div style="display:flex;gap:8px;margin-top:10px;flex-wrap:wrap">
            ${roundAction(L(s, 'Play', '播放'), 'play', true, 'play-list-ids', { list: listIds }, songs.length > 0, s)}
            ${roundAction(L(s, 'Shuffle', '随机'), 'shuffle', false, 'shuffle-list-ids', { list: listIds }, songs.length > 0, s)}
          </div>
        </div>
      </div>
      ${s.reorderMode ? `<div class="muted" style="padding:4px 18px;font-size:12px">${esc(L(s, 'Use the arrows to change the order. Changes save immediately.', '使用箭头调整顺序，修改会立即保存。'))}</div>` : ''}`;

    if (!songs.length) {
      body += U.emptyState({ android: true, title: L(s, 'Nothing here yet', '列表还是空的'), body: L(s, 'Use Add songs to pick tracks from your library.', '点上方「添加歌曲」，从曲库中挑选歌曲吧。'), action: `<button type="button" class="m3-perm-btn" style="margin-top:0;padding:10px 18px" data-act="open-add-songs" data-pid="${p.id}">${esc(L(s, 'Add songs', '添加歌曲'))}</button>` });
    } else {
      body += `<div class="m3-scroll" data-scroll-id="pl-detail-list">` + songs.map((t, i) => {
        let row = U.songRowM3({
          song: t, current: t.id === s.currentId, selected: s.selected.includes(t.id),
          selectionMode: s.selectionMode, narrow: window.innerWidth < 400,
          reorder: s.reorderMode, index: i, totalCount: songs.length, reorderKind: 'playlist',
          listIds, lang: s.lang, ctx: 'playlist', ctxId: String(p.id),
          showQuickQueue: !s.reorderMode,
        });
        // Pass pid into move buttons by patching data-kind
        if (s.reorderMode) row = row.replace(/data-kind="playlist"/g, `data-kind="playlist" data-pid="${p.id}"`).replace(/data-act="move-item/g, `data-act="move-item`).replace(/data-act="move-item-up"/g, `data-act="move-item-up" data-pid="${p.id}"`).replace(/data-act="move-item-down"/g, `data-act="move-item-down" data-pid="${p.id}"`);
        // Add explicit Remove menu item support via ctx=playlist
        return row;
      }).join('') + `<div style="height:24px"></div></div>`;
    }
    body += `</div>`;
    return body + playerQueueBarHtml(s);
  }

  function queueDetailHtml(s) {
    const q = Store.findQueue(s.navParams.detailId || s.navParams.id || s.activeQueueId) || s.namedQueues[0];
    if (!q) return appBar(s, L(s, 'Queue', '队列')) + U.emptyState({ android: true, title: L(s, 'Queue not found', '找不到队列') });
    const songs = q.songs.map((id) => Store.track(id)).filter(Boolean);
    const listIds = songs.map((t) => t.id).join(',');
    const actions = s.reorderMode
      ? `<button type="button" class="m3-sel-text-btn" data-act="toggle-reorder">${esc(L(s, 'Done', '完成'))}</button>`
      : `${m3IconBtn({ icon: 'swapVert', act: 'toggle-reorder', label: L(s, 'Reorder', '调整顺序'), data: {} })}${m3IconBtn({ icon: 'moreVert', act: 'queue-overflow', data: { id: q.id }, label: L(s, 'More', '更多') })}`;

    let inner = `<div style="display:flex;flex-direction:column;height:100%;min-height:0">
      ${appBar(s, L(s, 'Queue', '队列'), { actions })}
      <div class="m3-detail-head">
        ${U.coverHtml(songs[0] || { androidAlbumId: q.id }, { size: 86, radius: 16, mode: 'android' })}
        <div class="grow" style="min-width:0">
          <div class="m3-detail-title" style="display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden">${esc(q.name)}</div>
          <div class="m3-detail-sub">${esc(D.tracksLabel(songs.length, s.lang))} · ${String(q.id) === String(s.activeQueueId) ? L(s, 'Current queue', '当前队列') : L(s, 'Saved for later', '稍后播放')}</div>
          <div style="display:flex;gap:8px;margin-top:10px">
            ${roundAction(L(s, 'Play', '播放'), 'play', true, 'play-named-queue', { qid: q.id }, songs.length > 0, s)}
            ${roundAction(L(s, 'Shuffle', '随机'), 'shuffle', false, 'shuffle-named-queue', { qid: q.id }, songs.length > 0, s)}
          </div>
        </div>
      </div>
      ${s.reorderMode ? `<div class="muted" style="padding:4px 18px;font-size:12px">${esc(L(s, 'Use the arrows to change the order. Changes save immediately.', '使用箭头调整顺序，修改会立即保存。'))}</div>` : ''}
      ${!songs.length ? U.emptyState({ android: true, title: L(s, 'This queue is empty', '这个队列是空的'), body: L(s, 'Tap the queue icon on any song row to add it.', '在任意歌曲行点队列图标即可加入。') })
        : `<div class="m3-scroll" data-scroll-id="qd-list">${songs.map((t, i) => {
          let r = U.songRowM3({ song: t, current: t.id === s.currentId, narrow: window.innerWidth < 400, reorder: s.reorderMode, index: i, totalCount: songs.length, reorderKind: 'queue-detail', listIds, lang: s.lang, ctx: 'queue-detail', ctxId: String(q.id) });
          if (s.reorderMode) r = r.replace(/data-kind="queue-detail"/g, `data-kind="queue-detail" data-qid="${q.id}"`);
          return r;
        }).join('')}<div style="height:24px"></div></div>`}
    </div>`;
    return inner + playerQueueBarHtml(s);
  }

  function albumDetailHtml(s) {
    const name = s.navParams.albumName || s.navParams.detailName || s.navParams.name || '夜航西飞';
    const artist = s.navParams.artist || '';
    const songs = s.tracks.filter((t) => t.album === name && (!artist || t.artist === artist || true));
    if (!songs.length) return appBar(s, L(s, 'Album', '专辑')) + U.emptyState({ android: true, title: L(s, 'Album not found', '找不到专辑'), body: L(s, 'The library changed or the file is hidden by a folder rule.', '曲库已变化，或文件被文件夹规则隐藏了。') });
    const listIds = songs.map((t) => t.id).join(',');
    const dur = songs.reduce((a, t) => a + t.duration, 0);
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Album', '专辑'), { actions: `${m3IconBtn({ icon: 'playlistAdd', act: 'open-add-to-playlist', data: { keys: listIds }, label: L(s, 'Add to playlist', '加入歌单') })}` })}
      <div class="m3-detail-head">
        ${U.coverHtml(songs[0], { size: 108, radius: 16, mode: 'android' })}
        <div class="grow" style="min-width:0">
          <div class="m3-detail-title">${esc(name)}</div>
          <div class="m3-detail-sub" data-act="open-artist" data-name="${esc(songs[0].artist)}" style="color:var(--accent);cursor:pointer">${esc(songs[0].artist)}</div>
          <div class="m3-detail-sub">${esc(D.songsLabel(songs.length, s.lang))} · ${fmtDur(dur)}${songs[0].year ? ` · ${songs[0].year}` : ''}</div>
          <div style="display:flex;gap:8px;margin-top:10px;flex-wrap:wrap">
            ${roundAction(L(s, 'Play all', '全部播放'), 'play', true, 'play-list-ids', { list: listIds }, true, s)}
            ${roundAction(L(s, 'Shuffle', '随机'), 'shuffle', false, 'shuffle-list-ids', { list: listIds }, true, s)}
          </div>
        </div>
      </div>
      <div class="m3-scroll" data-scroll-id="album-detail-list">
        ${songs.map((t, i) => U.songRowM3({ song: t, current: t.id === s.currentId, index: i, listIds, lang: s.lang, narrow: window.innerWidth < 400, ctx: 'album' })).join('')}
        <div style="height:20px"></div>
      </div>
    </div>` + playerQueueBarHtml(s);
  }

  function artistDetailHtml(s) {
    const name = s.navParams.artistName || s.navParams.name || '林岚';
    const songs = s.tracks.filter((t) => t.artist === name);
    if (!songs.length) return appBar(s, L(s, 'Artist', '艺术家')) + U.emptyState({ android: true, title: L(s, 'Artist not found', '找不到艺术家'), body: L(s, 'The library changed or the file is hidden by a folder rule.', '曲库已变化，或文件被文件夹规则隐藏了。') });
    const albums = Store.getAlbums(songs);
    const listIds = songs.map((t) => t.id).join(',');
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Artist', '艺术家'), { actions: `${m3IconBtn({ icon: 'playlistAdd', act: 'open-add-to-playlist', data: { keys: listIds }, label: L(s, 'Add to playlist', '加入歌单') })}` })}
      <div class="m3-detail-head">
        <div style="width:96px;height:96px;border-radius:50%;background:var(--surface-hi);color:var(--accent);display:flex;align-items:center;justify-content:center;font-size:36px;font-weight:600;flex:none">${esc(Array.from(name)[0])}</div>
        <div class="grow" style="min-width:0">
          <div class="m3-detail-title" style="font-size:24px">${esc(name)}</div>
          <div class="m3-detail-sub">${esc(s.lang === 'zh' ? `${albums.length} 张专辑 · ${songs.length} 首歌曲` : `${albums.length} albums · ${songs.length} songs`)}</div>
          <div style="display:flex;gap:8px;margin-top:10px">
            ${roundAction(L(s, 'Play all', '全部播放'), 'play', true, 'play-list-ids', { list: listIds }, true, s)}
            ${roundAction(L(s, 'Shuffle', '随机'), 'shuffle', false, 'shuffle-list-ids', { list: listIds }, true, s)}
          </div>
        </div>
      </div>
      <div class="m3-scroll" data-scroll-id="artist-detail-list">
        <div class="m3-section-title"><span>${esc(L(s, 'Albums', '专辑'))}</span></div>
        <div style="display:flex;gap:12px;overflow-x:auto;padding:4px 18px 8px" class="no-scrollbar">
          ${albums.map((a) => `<div class="m3-album-card" style="width:112px;flex:none" data-act="open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">
            ${U.coverHtml({ androidAlbumId: a.albumId, title: a.name }, { size: 112, radius: 12, mode: 'android' })}
            <div class="m3-album-name" style="font-size:13px">${esc(a.name)}</div><div class="m3-album-sub">${esc(D.tracksLabel(a.songs.length, s.lang))}</div>
          </div>`).join('')}
        </div>
        <div class="m3-section-title"><span>${esc(L(s, 'Songs', '歌曲'))}</span></div>
        ${songs.map((t, i) => U.songRowM3({ song: t, current: t.id === s.currentId, index: i, listIds, lang: s.lang, narrow: window.innerWidth < 400, ctx: 'artist' })).join('')}
        <div style="height:20px"></div>
      </div>
    </div>` + playerQueueBarHtml(s);
  }

  function queuesScreenHtml(s) {
    const actions = `${m3IconBtn({ icon: 'upload', act: 'import-m3u-demo', label: L(s, 'Import M3U', '导入 M3U') })}${m3IconBtn({ icon: 'add', act: 'open-new-queue', label: L(s, 'New queue', '新建队列') })}`;
    const conflictTxt = s.queueConflict === 'merge' ? L(s, 'Merge', '合并') : L(s, 'Replace', '替换');
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Queues', '队列'), { actions })}
      <div class="m3-scroll" data-scroll-id="queues-screen">
        <div class="m3-queue-info-card">
          <div style="color:var(--text);font-weight:600">${esc(L(s, `Up to 20 named queues. Same name: ${conflictTxt.toLowerCase()}.`, `最多 20 个命名队列。同名时：${conflictTxt}`))}</div>
          <div style="margin-top:4px">${s.rememberQueuePositions
            ? esc(L(s, 'Queue positions are remembered. The play button resumes where you stopped; tap a queue to see its songs.', '队列位置已记忆。播放按钮会从上次停止处继续；点击队列可查看歌曲。'))
            : esc(L(s, 'Queue positions are not remembered. Every queue starts from its first song.', '未记忆队列位置。每个队列都会从第一首开始。'))}</div>
        </div>
        <div style="padding:0 16px 6px">
          <button type="button" class="m3-cpill outlined" data-act="open-save-queue-prompt">${icon('playlistAdd', { px: 16 })}<span style="margin-left:4px">${esc(L(s, 'Save current playback as a queue', '把当前播放存为队列'))}</span></button>
        </div>
        ${!s.namedQueues.length ? U.emptyState({ android: true, title: L(s, 'No queues yet', '还没有队列'), body: L(s, 'A queue is a snapshot of what you are playing. Save one before changing direction.', '队列是当前播放内容的快照。换方向之前，先存一个。') })
          : s.namedQueues.map((q) => {
            const isCur = String(q.id) === String(s.activeQueueId);
            const first = q.songs[0] ? Store.track(q.songs[0]) : null;
            return `<div class="m3-queue-card ${isCur ? 'active-q' : ''}" data-act="open-queue-detail" data-id="${q.id}">
              ${U.coverHtml(first || { androidAlbumId: q.id }, { size: 54, radius: 12, mode: 'android' })}
              <div class="grow" style="min-width:0">
                <div class="row gap6">${isCur ? `<span class="m3-playing-tag">${esc(L(s, 'PLAYING', '正在播放'))}</span>` : ''}<span class="ellip" style="font-size:15px;font-weight:600">${esc(q.name)}</span></div>
                <div class="muted" style="font-size:12.5px;margin-top:3px">${esc(D.tracksLabel(q.songs.length, s.lang))}${s.rememberQueuePositions ? ` · ${esc(L(s, 'resume', '续播'))} ${fmtDur(q.positionSec || 0)}` : ''}</div>
              </div>
              <button type="button" class="m3-cpill selected" style="padding:7px 12px" data-act="play-named-queue" data-qid="${q.id}" title="${esc(L(s, 'Play', '播放'))}">${icon('play', { style: 'm3', px: 16, filled: true })}<span style="margin-left:3px">${esc(L(s, 'Play', '播放'))}</span></button>
              ${m3IconBtn({ icon: 'moreVert', act: 'queue-card-more', data: { id: q.id }, label: L(s, 'More', '更多'), size: 40, iconSize: 20 })}
            </div>`;
          }).join('')}
        <div style="height:22px"></div>
      </div>
    </div>`;
  }

  // ---- SearchScreen ----
  function searchHtml(s) {
    const q = s.searchQuery || '';
    const actions = m3IconBtn({ icon: 'globe', act: 'navigate', data: { route: 'quark-finder' }, label: L(s, 'Online songs (Quark links)', '在线找歌（夸克链接）') });
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Search', '搜索'), { actions })}
      <div class="m3-search-field">
        ${icon('search', { style: 'm3', px: 20 })}
        <input type="text" value="${esc(q)}" placeholder="${esc(L(s, 'Songs, albums, artists, folders', '歌曲、专辑、艺术家、文件夹'))}" data-act="search-input" id="android-search-input" aria-label="${esc(L(s, 'Search', '搜索'))}" autocomplete="off" enterkeyhint="search">
        ${q ? m3IconBtn({ icon: 'close', act: 'clear-search-input', label: L(s, 'Clear', '清空'), size: 36, iconSize: 19 }) : ''}
      </div>
      <div class="js-search-results-slot" style="flex:1;min-height:0;display:flex;flex-direction:column">
        ${searchResultsInner(s, q)}
      </div>
    </div>` + playerQueueBarHtml(s);
  }

  function searchResultsInner(s, query) {
    const q = String(query || '').trim();
    if (!q) {
      const hist = s.searchHistory || [];
      return `<div class="m3-scroll" data-scroll-id="search-hist" style="padding-bottom:20px">
        <div class="m3-section-title" style="margin-top:6px"><span>${esc(L(s, 'Recent searches', '最近搜索'))}</span>${hist.length ? `<button type="button" class="m3-sel-text-btn" data-act="clear-search-history" style="padding:2px 6px;font-size:12px">${esc(L(s, 'Clear', '清空'))}</button>` : ''}</div>
        ${hist.length ? `<div class="m3-search-hist">${hist.map((h) => `<button type="button" class="m3-cpill" data-act="pick-search-history" data-q="${esc(h)}">${icon('history', { px: 14 })}<span style="margin-left:4px">${esc(h)}</span></button>`).join('')}</div>`
          : `<div class="muted" style="padding:14px 18px;font-size:13px;line-height:1.6">${esc(L(s, 'Type to search', '输入以搜索'))} · ${esc(L(s, 'Results cover songs, albums, artists, folders and playlists on this phone.', '搜索范围包括本机的歌曲、专辑、艺术家、文件夹和歌单。'))}</div>`}
        <div class="m3-set-card" style="margin:14px 16px 0;padding:12px 14px">
          <div class="muted" style="font-size:12.5px;line-height:1.6">${esc(L(s, 'Results cover songs, albums, artists, folders and playlists on this phone.', '搜索范围包括本机的歌曲、专辑、艺术家、文件夹和歌单。'))}</div>
        </div>
      </div>`;
    }
    const r = D.searchLibrary(s.tracks, s.playlists, q);
    if (!r || r.isEmpty) {
      return U.emptyState({
        android: true, icon: 'search', title: L(s, 'No matches', '没有匹配项'),
        body: L(s, 'Check spelling, try an artist, file name or pinyin, or return to the library to browse folders.', '检查拼写，试试歌手名、文件名或拼音，也可以返回曲库浏览文件夹。'),
        action: `<div class="row gap8"><button type="button" class="m3-cpill selected" data-act="clear-search-input">${esc(L(s, 'Clear search', '清空搜索'))}</button><button type="button" class="m3-cpill" data-act="m3-go-library">${esc(L(s, 'Return to library', '返回曲库'))}</button></div>`,
      });
    }
    const groups = [
      { id: 'all', label: L(s, 'All', '全部'), count: r.total },
      { id: 'songs', label: L(s, 'Songs', '歌曲'), count: r.songs.length },
      { id: 'albums', label: L(s, 'Albums', '专辑'), count: r.albums.length },
      { id: 'artists', label: L(s, 'Artists', '艺术家'), count: r.artists.length },
      { id: 'folders', label: L(s, 'Folders', '文件夹'), count: r.folders.length },
      { id: 'playlists', label: L(s, 'Playlists', '歌单'), count: r.playlists.length },
    ];
    const g = s.searchGroup || 'all';
    let html = `<div class="m3-search-cats">${groups.map((it) => choicePill(`${it.label} (${it.count})`, g === it.id, 'search-group-chip', { val: it.id })).join('')}</div><div class="m3-scroll" data-scroll-id="search-res">`;
    const show = (id) => g === 'all' || g === id;
    if (show('songs') && r.songs.length) {
      const list = g === 'all' ? r.songs.slice(0, 8) : r.songs;
      const ids = list.map((t) => t.id).join(',');
      html += `<div class="m3-group-heading"><span>${esc(L(s, 'Songs', '歌曲'))} <span class="muted" style="font-size:12px;font-weight:400">${r.songs.length}</span></span>${g === 'all' && r.songs.length > 8 ? `<button type="button" data-act="search-group-chip" data-val="songs">${esc(L(s, 'View all', '查看全部'))}</button>` : ''}</div>`;
      html += list.map((t, i) => U.songRowM3({ song: t, current: t.id === s.currentId, index: i, listIds: ids, lang: s.lang, narrow: window.innerWidth < 400, highlight: q, ctx: 'search' })).join('');
    }
    if (show('albums') && r.albums.length) {
      html += `<div class="m3-group-heading"><span>${esc(L(s, 'Albums', '专辑'))} <span class="muted" style="font-size:12px;font-weight:400">${r.albums.length}</span></span></div>`;
      html += r.albums.slice(0, g === 'all' ? 4 : 50).map((a) => `<div class="m3-folder-row" data-act="open-album" data-name="${esc(a.name)}" data-artist="${esc(a.artist)}">
        ${U.coverHtml({ androidAlbumId: a.albumId || D.javaHash(a.name), title: a.name }, { size: 48, radius: 10, mode: 'android' })}
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14.5px;font-weight:500">${U.highlightText(a.name, q)}</div><div class="muted ellip" style="font-size:12px;margin-top:2px">${esc(a.artist)} · ${esc(D.tracksLabel(a.count || a.songs.length, s.lang))}</div></div>
      </div>`).join('');
    }
    if (show('artists') && r.artists.length) {
      html += `<div class="m3-group-heading"><span>${esc(L(s, 'Artists', '艺术家'))} <span class="muted" style="font-size:12px;font-weight:400">${r.artists.length}</span></span></div>`;
      html += r.artists.slice(0, g === 'all' ? 4 : 50).map((a) => `<div class="m3-folder-row" data-act="open-artist" data-name="${esc(a.name)}">
        <div style="width:48px;height:48px;border-radius:50%;background:var(--surface-hi);color:var(--accent);display:flex;align-items:center;justify-content:center;font-weight:600;flex:none">${esc(Array.from(a.name)[0])}</div>
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14.5px;font-weight:500">${U.highlightText(a.name, q)}</div><div class="muted" style="font-size:12px">${esc(L(s, `${a.albumCount} albums`, `${a.albumCount} 张专辑`))}</div></div>
      </div>`).join('');
    }
    if (show('folders') && r.folders.length) {
      html += `<div class="m3-group-heading"><span>${esc(L(s, 'Folders', '文件夹'))} <span class="muted" style="font-size:12px;font-weight:400">${r.folders.length}</span></span></div>`;
      html += r.folders.slice(0, g === 'all' ? 4 : 50).map((f) => `<div class="m3-folder-row" data-act="open-folder-from-search" data-path="${esc(f.path)}">
        <div style="width:44px;height:44px;border-radius:10px;background:var(--accent-soft);color:var(--accent);display:flex;align-items:center;justify-content:center;flex:none">${icon('folder', { style: 'm3', px: 24 })}</div>
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14.5px;font-weight:500">${U.highlightText(f.name, q)}</div><div class="muted ellip" style="font-size:12px">${esc(f.path)} · ${esc(D.tracksLabel(f.count, s.lang))}</div></div>
      </div>`).join('');
    }
    if (show('playlists') && r.playlists.length) {
      html += `<div class="m3-group-heading"><span>${esc(L(s, 'Playlists', '歌单'))} <span class="muted" style="font-size:12px;font-weight:400">${r.playlists.length}</span></span></div>`;
      html += r.playlists.slice(0, g === 'all' ? 4 : 50).map((p) => `<div class="m3-pl-row" data-act="open-playlist-detail" data-id="${p.id}">
        ${icon('playlists', { style: 'm3', px: 32, color: 'var(--accent)' })}
        <div class="grow" style="min-width:0;margin-left:10px"><div class="ellip" style="font-size:14.5px;font-weight:500">${U.highlightText(p.name, q)}</div><div class="muted" style="font-size:12px">${esc(D.tracksLabel(p.songs.length, s.lang))}</div></div>
      </div>`).join('');
    }
    html += `<div style="height:24px"></div></div>`;
    return html;
  }

  // ---- PlayerScreen (Baseline) ----
  function seekBarM3(s, dur, pos) {
    const pct = dur > 0 ? Math.min(100, (pos / dur) * 100) : 0;
    return `<div class="m3-seek-col">
      <input type="range" class="lilt-range js-seek-range" min="0" max="1000" value="${Math.round(pct * 10)}" step="1" style="--fill:${pct.toFixed(2)}%;--range-color:var(--accent)" aria-label="${esc(L(s, 'Playback position', '播放进度'))}">
      <div class="m3-seek-times"><span class="js-pos-text">${fmtDur(pos)}</span><span class="js-dur-text">${fmtDur(dur)}</span></div>
    </div>`;
  }

  function compactLyricsHtml(s, tr) {
    const h = Math.round(54 + s.lyricsFontSize * 2.1);
    const doc = Store.currentLyricsDoc();
    const fontSize = s.lyricsFontSize;
    const op = s.lyricsOpacity / 100;
    let inner = '';
    if (doc.empty) {
      inner = `<div class="m3-cl-inner" style="opacity:${op}">
        <div class="m3-cl-active" style="font-weight:500;font-size:15px">${tr.fetchStatus === 'fetching' || s._lyricsLooking ? esc(L(s, 'Looking up lyrics…', '正在获取歌词…')) : esc(L(s, 'Tap for lyrics', '点击查看歌词'))}</div>
      </div>`;
    } else {
      const idx = Math.max(0, D.activeLyricIndex(doc, s.position, tr.lyricsOffsetMs || 0));
      const cur = doc.lines[idx] ? D.splitTranslation(doc.lines[idx]).main : '';
      const next = doc.lines[idx + 1] ? D.splitTranslation(doc.lines[idx + 1]).main : '';
      inner = `<div class="m3-compact-lyrics-inner" style="opacity:${op}">
        <div class="m3-cl-note">♪</div>
        <div class="m3-cl-active" style="font-size:calc(${fontSize + 2}px * var(--font-scale))">${esc(cur || '·')}</div>
        ${next ? `<div class="m3-cl-next" style="font-size:calc(${fontSize - 1}px * var(--font-scale))">${esc(next)}</div>` : `<div class="m3-cl-next" style="visibility:hidden">·</div>`}
      </div>`;
    }
    return `<div class="m3-compact-lyrics" style="height:${h}px;min-height:${h}px" data-act="open-lyrics-view" data-key="${esc(tr.id)}">
      ${inner}<span class="m3-cl-chev">${icon('chevronRight', { style: 'm3', px: 22 })}</span>
    </div>`;
  }

  function playerScreenHtml(s) {
    const tr = Store.currentTrack();
    const c = androidCoverColors(tr);
    const actions = `${m3IconBtn({ icon: 'playlistAdd', act: 'open-save-queue-prompt', label: L(s, 'Save queue', '存为队列'), data: {} })}${m3IconBtn({ icon: 'moreVert', act: 'player-overflow-menu', label: L(s, 'More', '更多') })}`;
    const topBar = appBar(s, L(s, 'Now playing', '正在播放'), {
      subtitle: [L(s, 'LOCAL', '本地'), tr ? tr.album : ''].filter(Boolean).join(' · '),
      transparent: true, actions,
    });

    const lightPack = s.pack === 'genshin' || s.pack === 'soft';
    const fgCol = lightPack ? '#3C3630' : '#F8F3EA';
    const mutedCol = lightPack ? '#6A6054' : '#B5AFA4';

    const appEl = document.getElementById('app');
    const appH = (appEl && appEl.clientHeight) || window.innerHeight;
    const W_app = window.innerWidth;
    const isLandscape = W_app > appH * 1.3 && appH < 560;
    const coverSizeBase = Math.min(window.innerWidth * 0.64, 258);
    const belowCover = 12 + 56 + 32 + Math.round(54 + s.lyricsFontSize * 2.1) + 16;
    const upperMaxH = appH - 49 - 56 - 246;
    const coverSize = isLandscape
      ? Math.max(92, Math.min(appH - 118, 200))
      : Math.max(appH < 680 ? 120 : 136, Math.min(coverSizeBase, upperMaxH - belowCover + 80));

    let upper = '', landLeftHtml = '', landTopRightHtml = '';
    if (!tr) {
      upper = `<div style="flex:1;display:flex;align-items:center;justify-content:center;color:${mutedCol};font-size:18px">${esc(L(s, 'Nothing playing', '暂无播放'))}</div>`;
    } else {
      const cover = `<div class="m3-art-stage" style="width:${coverSize}px;height:${coverSize}px">
        <div class="m3-art-aura" style="--art-tint:${c.tint}"></div>
        <div class="m3-cover-stage" style="width:${coverSize}px;height:${coverSize}px;border-radius:22px">${U.coverHtml(tr, { size: coverSize, radius: 22, mode: 'android', noteSize: 28, sheen: true })}</div>
      </div>`;
      const titleRow = `<div class="m3-title-block">
        <div class="grow" style="min-width:0">
          <div class="m3-player-title" style="color:${fgCol}">${esc(tr.title || L(s, 'Nothing playing', '暂无播放'))}</div>
          <div class="m3-player-artist" style="color:${mutedCol}">${esc([tr.artist, tr.album].filter(Boolean).join(' · '))}</div>
        </div>
        <button type="button" class="m3-icon-btn m3-fav-btn ${tr.favorite ? 'is-fav' : ''}" style="width:48px;height:48px;color:${tr.favorite ? D.FAV_RED : mutedCol}" data-act="toggle-favorite" data-key="${esc(tr.id)}" aria-label="${esc(L(s, 'Favorite', '收藏'))}">${U.heartSvg(tr.favorite, 24)}</button>
      </div>`;
      const badges = `<div class="m3-badge-row">
        <span class="m3-player-badge">${esc(L(s, 'LOCAL', '本地'))}</span>
        ${tr.year && Number(tr.year) > 0 ? `<span class="m3-player-badge">${esc(String(tr.year))}</span>` : ''}
        <span class="m3-player-badge">${esc(fmtDur(s.duration || tr.duration))}</span>
      </div>`;
      upper = `${cover}${titleRow}${badges}${compactLyricsHtml(s, tr)}`;
      landLeftHtml = `<div style="width:${coverSize}px;max-width:100%">${cover}</div>${titleRow}`;
      landTopRightHtml = `${badges}${compactLyricsHtml(s, tr)}`;
    }

    // Pinned bottom controls
    let pinned = '';
    if (tr) {
      const spec = s.visualizer ? `<div class="m3-spectrum-wrap"><canvas class="js-spectrum-canvas" aria-hidden="true"></canvas></div>` : '';
      const m = D.modeMeta(s.mode, s.lang);
      const modeActive = s.mode !== 'sequential';
      const modeV = `<button type="button" class="m3-mode-vbtn ${modeActive ? 'active' : ''}" data-act="cycle-mode" aria-label="${esc(m.label)}" title="${esc(m.label)}">${icon(m.icon, { style: 'm3', px: 22 })}<span class="mv-label">${esc(m.short)}</span></button>`;

      const q5 = [
        { label: L(s, 'Sleep', '定时'), ico: 'timer', act: 'open-sleep-modal', active: s.sleep.active },
        { label: L(s, 'Speed', '速度'), ico: 'speed', act: 'open-speed-modal', active: s.speed !== 1 },
        { label: L(s, 'Add to', '添加到'), ico: 'playlistAdd', act: 'open-add-to-playlist', active: false, keys: tr.id },
        { label: L(s, 'Queue', '队列'), ico: 'queue', act: 'open-queue-sheet', active: s.sheet?.kind === 'queue' },
        { label: L(s, 'Overlay', '词'), ico: 'lyrics', act: 'toggle-floating-lyrics', active: s.floatingLyrics },
      ];
      const q5Html = `<div class="m3-quick5">${q5.map((q) => `<button type="button" class="m3-q5-item ${q.active ? 'active' : ''}" data-act="${q.act}"${q.keys ? ` data-keys="${esc(q.keys)}"` : ''}><span style="display:flex">${icon(q.ico, { style: 'm3', px: 24 })}</span><span class="q5-label">${esc(q.label)}</span></button>`).join('')}</div>`;

      const nonDefault = [];
      if (s.speed !== 1) nonDefault.push(`<button type="button" class="m3-bm-chip" data-act="open-speed-modal" style="color:var(--accent);background:transparent;padding:3px 8px">${esc(L(s, `Speed ${s.speed.toFixed(2)}×`, `速度 ${s.speed.toFixed(2)}×`))}</button>`);
      if (s.abA != null) nonDefault.push(`<button type="button" class="m3-bm-chip" data-act="ab-loop-toggle" style="color:var(--accent);background:transparent;padding:3px 8px">A-B ${fmtDur(s.abA)}${s.abB != null ? ` – ${fmtDur(s.abB)}` : ` · ${esc(L(s, 'set B', '设置 B'))}`}</button>`);
      if (s.stopAfterNotice) nonDefault.push(`<span class="m3-bm-chip" style="color:var(--accent);background:transparent;padding:3px 8px">${esc(L(s, 'Stopped after this song', '本曲结束后已停止'))}</span>`);
      if (s.sleep.active) {
        const txt = s.sleep.mode === 'tracks' ? L(s, `Sleep timer · ${s.sleep.tracksLeft} songs left`, `睡眠定时 · 还剩 ${s.sleep.tracksLeft} 首`) : s.sleep.waitEnd ? L(s, 'Sleep timer · after this track', '睡眠定时 · 当前曲目结束后停止') : L(s, `Sleep timer · ${fmtDur(s.sleep.remainingSec)} left`, `睡眠定时 · 还剩 ${fmtDur(s.sleep.remainingSec)}`);
        nonDefault.push(`<button type="button" class="m3-bm-chip" data-act="open-sleep-modal" style="color:var(--accent);background:transparent;padding:3px 8px">${esc(txt)}</button>`);
      }

      const ovBanner = (s.overlayPermHint && !s.floatingLyrics) ? `<div class="m3-overlay-hint">${icon('lyrics', { style: 'm3', px: 18, color: 'var(--accent)' })}<span class="grow">${esc(L(s, 'Allow display over other apps to show floating lyrics.', '请允许显示在其他应用上层以显示悬浮歌词。'))}</span><button type="button" class="m3-sel-text-btn" data-act="grant-overlay-permission" data-next="player-overlay">${esc(L(s, 'Allow', '去开启'))}</button></div>` : '';

      const bms = tr.bookmarks || [];
      const bmRow = bms.length ? `<div class="m3-bm-chips no-scrollbar">${bms.map((b) => `<button type="button" class="m3-bm-chip" data-act="jump-bookmark" data-pos="${b.position}">${esc(b.note || fmtDur(b.position))}</button>`).join('')}</div>` : `<div style="height:${appH < 700 ? 4 : 14}px"></div>`;

      const pinnedInner = `
        ${spec}
        ${seekBarM3(s, tr.duration, s.position)}
        <div class="m3-b-transport">
          <div class="m3-b-tp-slot"></div>
          <div class="m3-b-tp-center">
            ${m3IconBtn({ icon: 'prev', act: 'prev-track', label: L(s, 'Previous', '上一首'), size: 48, iconSize: 30, color: fgCol })}
            <button type="button" class="m3-b-play-btn" style="width:70px;height:70px;margin:0 4px" data-act="toggle-play" aria-label="${esc(L(s, 'Play or pause', '播放或暂停'))}">${icon(s.playing ? 'pause' : 'play', { style: 'm3', filled: true, px: 36 })}</button>
            ${m3IconBtn({ icon: 'next', act: 'next-track', label: L(s, 'Next', '下一首'), size: 48, iconSize: 30, color: fgCol })}
          </div>
          <div class="m3-b-tp-slot right">${modeV}</div>
        </div>
        ${nonDefault.length ? `<div class="row wrap" style="justify-content:center;gap:4px;margin-top:2px;font-size:12px">${nonDefault.join('')}</div>` : ''}
        ${q5Html}
        ${ovBanner}
        ${bmRow}`;
      pinned = `<div class="m3-player-pinned" style="color:${fgCol}">${pinnedInner}</div>`;
      if (isLandscape) {
        upper = `<div class="m3-land-player"><div class="m3-land-left">${landLeftHtml}</div><div class="m3-land-right">${landTopRightHtml}<div class="m3-player-pinned" style="color:${fgCol}">${pinnedInner}</div></div></div>`;
        pinned = '';
      }
    }

    const backdrop = `<div class="m3-imm-bg" style="${immersiveBackdropStyle(s, 1)};color:${fgCol}"></div>`;
    return `<div class="m3-immersive" style="background:transparent;color:${fgCol};--muted:${mutedCol}">
      ${backdrop}
      <div class="m3-imm-top">${topBar}</div>
      ${isLandscape ? upper : `<div class="m3-player-scroll-upper no-scrollbar">${upper}</div>`}
      ${pinned}
      ${navBarHtmlInner(s)}
    </div>`;
  }

  function navBarHtmlInner(s) {
    if (s.navStyle === '3btn') {
      return `<div style="height:46px;display:flex;align-items:center;justify-content:space-around;padding:0 48px;margin:0 -22px;background:rgba(0,0,0,.35);width:calc(100% + 44px)">
        <button type="button" class="nav3-btn" data-act="back" style="color:#eee;background:none;border:none;width:44px;height:36px">◁</button>
        <button type="button" class="nav3-btn" data-act="android-home-press" style="color:#eee;background:none;border:none;width:44px;height:36px">○</button>
        <button type="button" class="nav3-btn" data-act="android-recents-press" style="color:#eee;background:none;border:none;width:44px;height:36px">□</button>
      </div>`;
    }
    return `<div style="height:22px;display:flex;align-items:center;justify-content:center"><span style="width:104px;height:4px;border-radius:4px;background:rgba(240,236,230,.85)"></span></div>`;
  }

  // ---- LyricsPlayerScreen (viewer) ----
  function lyricsViewerHtml(s) {
    const tr = Store.currentTrack();
    const c = androidCoverColors(tr);
    const doc = Store.currentLyricsDoc();
    const fetchSt = tr ? (tr.fetchStatus || 'idle') : 'idle';
    const srcChip = tr ? (tr.lyricsProvider ? ({ netease: '网易云', qq: 'QQ音乐', lrclib: 'LRCLIB' })[tr.lyricsProvider] || tr.lyricsProvider : (tr.lyricsSource === 'user' ? L(s, 'Edited', '已编辑') : L(s, 'Local', '本地'))) : '';
    const showVersions = s.onlineLyrics && !doc.empty;

    const backBtn = m3IconBtn({ icon: 'back', act: 'back', label: L(s, 'Back', '返回'), size: 40, iconSize: 22 });
    const hdr = `<div class="m3-lv-header">
      ${backBtn}
      ${tr ? U.coverHtml(tr, { size: 42, radius: 12, mode: 'android' }) : ''}
      <div class="m3-lv-header-info">
        <div class="m3-lv-title ellip">${esc(tr ? tr.title : L(s, 'Lyrics', '歌词'))}</div>
        <div class="m3-lv-subrow">
          <span class="m3-lv-sub">${esc(tr ? [tr.artist, tr.album].filter(Boolean).join(' · ') : '')}</span>
          ${srcChip ? `<span class="m3-lv-chip">${esc(srcChip)}</span>` : ''}
        </div>
      </div>
      ${showVersions ? m3IconBtn({ icon: 'queue', act: 'open-lyrics-search', data: { key: tr.id }, label: L(s, 'Lyrics versions', '歌词版本'), size: 40, iconSize: 22 }) : ''}
      ${!doc.empty && tr ? m3IconBtn({ icon: 'edit', act: 'open-lyrics-edit', data: { key: tr.id }, label: L(s, 'Edit lyrics', '编辑歌词'), size: 40, iconSize: 20 }) : ''}
    </div>`;

    let mid = '';
    if (doc.empty) {
      const st = fetchSt;
      let bodyTxt = '', bodyCol = 'var(--muted)';
      if (st === 'not_found') bodyTxt = L(s, 'No verified lyrics match was found for this track.', '没有找到可靠的歌词匹配。');
      else if (st === 'instrumental') bodyTxt = L(s, 'This track is listed as instrumental.', '这首歌被标记为纯音乐。');
      else if (st === 'ambiguous') bodyTxt = L(s, `Found ${tr.fetchCandidateCount || 0} lyrics versions.`, `找到 ${tr.fetchCandidateCount || 0} 个歌词版本。`);
      else if (st === 'error') { bodyTxt = L(s, `Could not fetch lyrics: ${tr.fetchError || ''}`, `获取歌词失败：${tr.fetchError || ''}`); bodyCol = 'var(--danger)'; }
      else bodyTxt = s.onlineLyrics ? L(s, 'Search online, or add lyrics from this phone.', '可以联网搜索，也可以手动添加本地歌词。') : L(s, 'Online lyrics are off in Settings. You can still add lyrics from this phone.', '在线歌词已关闭，可在设置中开启；也可以手动添加本地歌词。');

      let btns = '';
      if (st === 'ambiguous') {
        btns = `<div class="row gap10" style="justify-content:center"><button type="button" class="m3-perm-btn" style="margin-top:0;padding:10px 20px" data-act="open-lyrics-search" data-key="${esc(tr.id)}">${esc(L(s, 'Choose version', '选择版本'))}</button><button type="button" class="m3-cpill outlined" data-act="lyrics-retry-fetch" data-key="${esc(tr.id)}">${esc(L(s, 'Search again', '重新搜索'))}</button></div><button type="button" class="m3-sel-text-btn" style="margin-top:8px" data-act="open-lyrics-edit" data-key="${esc(tr.id)}">${esc(L(s, 'Edit or import lyrics', '编辑或导入歌词'))}</button>`;
      } else {
        btns = `<button type="button" class="m3-perm-btn" style="margin-top:0;padding:10px 22px" data-act="open-lyrics-edit" data-key="${esc(tr.id)}">${esc(L(s, 'Edit or import lyrics', '编辑或导入歌词'))}</button>`;
        if (s.onlineLyrics && st !== 'fetching') {
          btns += `<button type="button" class="m3-sel-text-btn" style="margin-top:8px" data-act="lyrics-retry-fetch" data-key="${esc(tr.id)}">${esc(st === 'idle' ? L(s, 'Search online', '搜索在线歌词') : L(s, 'Search again', '重新搜索'))}</button>`;
        }
      }
      mid = `<div class="m3-lyrics-missing grow"><div class="lm-title">${esc(L(s, 'No lyrics yet', '还没有歌词'))}</div><div class="lm-body" style="color:${bodyCol}">${esc(bodyTxt)}</div><div style="margin-top:18px">${btns}</div></div>`;
    } else {
      mid = `<div class="m3-lv-body" data-scroll-id="lyrics-view-scroll">${U.lyricsLinesHtml(doc, s.position, tr.lyricsOffsetMs || 0, { lang: s.lang, fontSize: Math.round(s.lyricsFontSize * 1.45), opacity: s.lyricsOpacity / 100, showTranslation: s.lyricsTranslation })}</div>`;
    }

    const offsetBar = doc.timed && !doc.empty ? `<div class="m3-lv-offset-bar">
      <span>${esc(L(s, 'Offset', '偏移'))} <b class="mono accent js-offset-label">${(tr.lyricsOffsetMs || 0) > 0 ? '+' : ''}${tr.lyricsOffsetMs || 0} ms</b></span>
      <span class="chips">${[-500, -100, 100, 500].map((v) => `<button type="button" data-act="lyrics-offset-step" data-val="${v}" data-key="${esc(tr.id)}">${v > 0 ? '+' : ''}${v}</button>`).join('')}<button type="button" data-act="lyrics-offset-reset" data-key="${esc(tr.id)}">${esc(L(s, 'Reset', '重置'))}</button></span>
    </div>` : '';

    const bottom = tr ? `<div class="m3-lv-bottom">
      ${offsetBar}
      ${seekBarM3(s, tr.duration, s.position)}
      <div class="m3-b-transport" style="margin-top:4px">
        <div class="m3-b-tp-slot">${U.heartSvg ? `<button type="button" class="m3-icon-btn m3-fav-btn" style="width:44px;height:44px;color:${tr.favorite ? D.FAV_RED : 'var(--muted)'}" data-act="toggle-favorite" data-key="${esc(tr.id)}">${U.heartSvg(tr.favorite, 23)}</button>` : ''}</div>
        <div class="m3-b-tp-center">
          ${m3IconBtn({ icon: 'prev', act: 'prev-track', label: L(s, 'Previous', '上一首'), size: 48, iconSize: 30 })}
          <button type="button" class="m3-b-play-btn" style="width:60px;height:60px;margin:0 4px" data-act="toggle-play" aria-label="${esc(L(s, 'Play or pause', '播放或暂停'))}">${icon(s.playing ? 'pause' : 'play', { style: 'm3', filled: true, px: 32 })}</button>
          ${m3IconBtn({ icon: 'next', act: 'next-track', label: L(s, 'Next', '下一首'), size: 48, iconSize: 30 })}
        </div>
        <div class="m3-b-tp-slot right">${U.modeButton(s.mode, s.lang, 'cycle-mode', { size: 40, iconSize: 22 }).replace('class="icon-btn', 'class="icon-btn m3-icon-btn')}</div>
      </div>
      <div style="height:8px"></div>
      ${navBarHtmlInner(s)}
    </div>` : '';

    return `<div class="m3-immersive" style="color:var(--text)">
      <div class="m3-imm-bg" style="${immersiveBackdropStyle(s, 0.72)}"></div>
      ${hdr}${mid}${bottom}
    </div>`;
  }

  // ---- LyricsScreen (editor route lyrics/{id}) ----
  function lyricsEditorHtml(s) {
    const key = s.navParams.key || s.currentId;
    const tr = Store.track(key) || Store.currentTrack();
    const text = tr ? (tr.lyricsDraft != null ? tr.lyricsDraft : (tr.lyrics || '')) : '';
    const doc = D.parseLyrics(text);
    const offsetMs = tr ? (tr.lyricsOffsetDraft != null ? tr.lyricsOffsetDraft : (tr.lyricsOffsetMs || 0)) : 0;
    const actions = `${m3IconBtn({ icon: 'save', act: 'save-lyrics-route-android', data: { key: tr ? tr.id : '' }, label: L(s, 'Save lyrics', '保存歌词') })}${text ? m3IconBtn({ icon: 'trash', act: 'clear-lyrics-prompt', data: { key: tr ? tr.id : '' }, label: L(s, 'Clear lyrics', '清空歌词') }) : ''}`;

    const prev3 = doc.timed ? doc.lines.slice(0, 3).map((l) => {
      const adj = Math.max(0, l.time - offsetMs / 1000);
      const mm = Math.floor(adj / 60), ss = (adj % 60).toFixed(2).padStart(5, '0');
      return `<div class="row gap8" style="margin-top:4px;font-size:12.5px"><span class="mono accent">[${String(mm).padStart(2, '0')}:${ss}]</span><span class="ellip">${esc(l.text)}</span></div>`;
    }).join('') : '';

    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Lyrics', '歌词'), { actions })}
      <div class="m3-scroll" style="padding:0 16px 26px" data-scroll-id="lyrics-editor-scroll">
        <div style="font-size:21px;font-weight:600;color:var(--text)">${esc(tr ? tr.title : L(s, 'Unknown song', '未知歌曲'))}</div>
        <div class="muted" style="font-size:13px;margin-top:2px">${esc(tr ? [tr.artist, tr.album].filter(Boolean).join(' · ') : '')}</div>
        <div class="row gap8" style="margin:10px 0 6px">
          <label class="m3-sel-text-btn" style="display:inline-flex;align-items:center;gap:6px;cursor:pointer;padding-left:2px">
            ${icon('fileText', { px: 18 })}<span>${esc(L(s, 'Import .lrc or .txt', '导入 .lrc 或 .txt'))}</span>
            <input type="file" accept=".lrc,.txt,text/plain" class="sr-only" data-act="file-import-lrc" data-key="${esc(tr ? tr.id : '')}">
          </label>
          <span class="muted js-lrc-stats" style="font-size:13px">${text.trim() ? (doc.timed ? esc(`${doc.lines.length} ${L(s, 'timed lines', '行带时间')}`) : esc(L(s, 'Plain text', '纯文本'))) : ''}</span>
        </div>
        <textarea class="m3-lrc-editor-area" style="min-height:330px;height:330px" id="lyrics-editor-textarea" placeholder="${esc(L(s, 'Paste lyrics here.\n\n[00:12.50]First line\n[00:18.20]Second line', '在此粘贴歌词。\n\n[00:12.50]第一行\n[00:18.20]第二行'))}" data-act="lyrics-draft-input" spellcheck="false">${esc(text)}</textarea>

        <div class="m3-set-card" style="margin:12px 0 0">
          <div style="font-size:15px;font-weight:600;margin-bottom:4px">${esc(L(s, 'Timing and preview', '时间校准与预览'))}</div>
          <div class="muted" style="font-size:13px;line-height:1.5">${esc(L(s, 'Positive offsets delay the lyrics; negative values make them earlier. Each song keeps its own value.', '正值让歌词延后，负值让歌词提前。每首歌单独保存。'))}</div>
          ${U.lyricsOffsetControls ? U.lyricsOffsetControls(s, tr, offsetMs) : offsetControlsHtml(s, tr, offsetMs, true)}
          ${prev3 ? `<div style="font-size:12.5px;font-weight:600;color:var(--accent);margin-top:10px">${esc(L(s, 'Adjusted timestamps', '调整后时间'))}</div>${prev3}` : ''}
          <div style="margin-top:10px;font-size:12px;font-weight:600;color:var(--muted)">${esc(L(s, 'Display preview', '显示预览'))}</div>
          <div style="margin-top:4px;line-height:1.5;font-size:15px;color:var(--accent)">${esc(L(s, 'Glass horizon, open wide', '玻璃地平线，向远处展开'))}</div>
          <div style="line-height:1.5;font-size:14px;color:var(--text)">${esc(L(s, 'A steady pulse beneath the floor', '地板下稳定的脉搏'))}</div>
        </div>

        <div class="m3-set-card" style="margin:12px 0 0">
          <div style="font-size:15px;font-weight:600;margin-bottom:6px">${esc(L(s, 'How lyrics work', '歌词说明'))}</div>
          <div class="muted" style="font-size:13px;line-height:1.6">${esc(L(s, 'Lyrics are stored on this phone and survive a rescan. LRC timestamps highlight the current line; plain text is shown as written. Timed lines use [mm:ss.xx].', '歌词保存在本机，重新扫描不会丢失。LRC 时间标签会高亮当前行；纯文本按原样显示。时间格式为 [分:秒.厘秒]。'))}</div>
        </div>
      </div>
    </div>`;
  }

  function offsetControlsHtml(s, tr, offsetMs, isDraft = false) {
    return `<div style="margin-top:8px">
      <div class="row-between">
        <span class="muted" style="font-size:12px">${esc(L(s, 'Offset', '偏移'))} <b class="mono accent js-offset-label" style="margin-left:4px">${offsetMs > 0 ? '+' : ''}${offsetMs} ms</b></span>
        <button type="button" class="m3-sel-text-btn" data-act="${isDraft ? 'lyrics-offset-draft-reset' : 'lyrics-offset-reset'}" data-key="${esc(tr ? tr.id : '')}" style="padding:2px 6px;font-size:12px">${esc(L(s, 'Reset', '重置'))}</button>
      </div>
      ${U.rangeHtml({ value: offsetMs, min: -1000, max: 1000, step: 50, act: isDraft ? 'lrc-offset-draft' : 'lrc-offset-slider', data: { key: tr ? tr.id : '' }, label: 'offset' })}
      <div class="row gap6 wrap" style="justify-content:center;margin-top:2px">
        ${[-500, -100, 100, 500].map((v) => `<button type="button" class="m3-cpill" style="padding:5px 11px;font-size:12px" data-act="${isDraft ? 'lyrics-offset-draft-step' : 'lyrics-offset-step'}" data-val="${v}" data-key="${esc(tr ? tr.id : '')}">${v > 0 ? '+' : ''}${v}</button>`).join('')}
      </div>
    </div>`;
  }

  // ---- TagEditorScreen ----
  function tagEditorHtml(s) {
    const key = s.navParams.key || (s.navParams.keys && s.navParams.keys[0]) || s.currentId;
    const tr = Store.track(key);
    if (!tr) return `<div class="m3-body">${appBar(s, L(s, 'Edit tags', '编辑标签'))}${U.emptyState({ android: true, title: L(s, 'Song not found', '找不到歌曲'), body: L(s, 'The library changed. Rescan and try again.', '曲库已变化，请重新扫描后再试。') })}</div>`;
    const fld = (id, label, val, type = 'text') => `<div class="m3-out-field"><label for="${id}">${esc(label)}</label><input id="${id}" type="${type}" value="${esc(val)}" inputmode="${type === 'number' ? 'numeric' : 'text'}"></div>`;
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Edit tags', '编辑标签'), { actions: m3IconBtn({ icon: 'save', act: 'save-tags-route', data: { key: tr.id }, label: L(s, 'Save', '保存') }) })}
      <div class="m3-scroll" style="padding:4px 18px 28px" data-scroll-id="tag-editor-scroll">
        <div class="row gap12" style="margin-bottom:12px">
          ${U.coverHtml(tr, { size: 58, radius: 12, mode: 'android' })}
          <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14px;font-weight:600">${esc(tr.displayName)}</div><div class="muted ellip" style="font-size:12px;margin-top:3px">${esc(tr.folder)}</div></div>
        </div>
        ${tr.customTags ? `<div class="row-between" style="background:var(--accent-soft);border-radius:12px;padding:8px 12px;margin-bottom:8px"><span class="accent" style="font-size:12.5px;font-weight:600">${esc(L(s, 'Custom tags active', '已使用自定义标签'))}</span><button type="button" class="m3-sel-text-btn" style="padding:4px 8px;font-size:12px" data-act="reset-tags-prompt" data-key="${esc(tr.id)}">${esc(L(s, 'Reset to scanned tags', '恢复扫描标签'))}</button></div>` : ''}
        ${fld('tag-field-title', L(s, 'Title', '标题'), tr.title)}
        ${fld('tag-field-artist', L(s, 'Artist', '艺术家'), tr.artist)}
        ${fld('tag-field-album', L(s, 'Album', '专辑'), tr.album)}
        ${fld('tag-field-year', L(s, 'Year', '年份'), tr.year || '', 'number')}
        ${fld('tag-field-track', L(s, 'Track', '音轨号'), tr.track || '', 'number')}
        <div class="muted" style="font-size:12.5px;line-height:1.55;margin-top:12px">${esc(L(s, 'Tags are stored in Lilt and survive a rescan. The audio file is not modified.', '标签保存在 Lilt 中，重新扫描不会丢失；不会修改音频文件。'))}</div>
      </div>
    </div>`;
  }

  // ---- Missing / Duplicates / Rules / Equalizer / About / Settings ----
  function missingScreenHtml(s) {
    const list = s.missingEntries;
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Missing files', '失效文件'))}
      <div class="m3-scroll" style="padding:4px 0 24px" data-scroll-id="missing-scroll">
        <div class="muted" style="font-size:13px;line-height:1.6;padding:4px 18px 10px">${esc(L(s, 'These tracks disappeared from the phone. Their playlist, queue and saved song data are still here; choose a replacement file from the library to reconnect them.', '这些歌曲已从手机中消失，但歌单、队列和保存的歌曲数据仍然保留。从曲库中选择替代文件即可重新关联。'))}</div>
        ${!list.length ? U.emptyState({ android: true, title: L(s, 'Nothing is missing', '没有失效文件'), body: L(s, 'Every playlist and saved song resolves to a file in the library.', '所有歌单和保存的歌曲都能在曲库中找到文件。') })
          : list.map((m) => `<div class="m3-set-card" style="margin:8px 16px">
            <div style="font-size:15px;font-weight:600;color:var(--text)">${esc(m.title)}</div>
            <div class="muted" style="font-size:12.5px;margin-top:2px">${esc(m.artist)} · ${esc(m.album)}</div>
            <div class="mono faint ellip" style="font-size:11px;margin-top:6px">${esc(m.path || m.key)}</div>
            <div class="row wrap gap6" style="margin-top:8px">
              <span class="tag neutral">${esc(L(s, 'Playlists', '歌单'))}</span>
              ${m.favorite ? `<span class="tag neutral">${esc(L(s, 'Favourite', '收藏'))}</span>` : ''}
              <span class="tag neutral">${m.playCount || 0} ${esc(L(s, 'plays', '次播放'))}</span>
              ${m.hasLyrics ? `<span class="tag neutral">${esc(L(s, 'Lyrics', '歌词'))}</span>` : ''}
              ${m.bookmarks ? `<span class="tag neutral">${m.bookmarks} ${esc(L(s, 'bookmarks', '个书签'))}</span>` : ''}
            </div>
            <div style="margin-top:10px;text-align:right"><button type="button" class="m3-cpill selected" style="padding:7px 14px" data-act="open-relink-missing" data-mid="${esc(m.id)}">${esc(L(s, 'Relink…', '重新关联…'))}</button></div>
          </div>`).join('')}
      </div>
    </div>`;
  }

  function duplicatesScreenHtml(s) {
    const groups = Store.groupsDuplicates ? Store.groupsDuplicates() : computeDuplicateGroups();
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Duplicate songs', '重复歌曲'))}
      <div class="m3-scroll" style="padding:4px 0 24px" data-scroll-id="dup-scroll">
        <div class="muted" style="font-size:13px;line-height:1.6;padding:4px 18px 10px">${esc(L(s, 'Groups share a normalised title and artist with a similar length. The best copy is marked Keep. Tap a copy to play it; files are never changed.', '分组依据是规范化后的标题、艺术家与相近时长。最佳副本标记为“保留”。点击副本即可播放；不会修改文件。'))}</div>
        ${!groups.length ? U.emptyState({ android: true, title: L(s, 'No duplicates', '没有重复歌曲'), body: L(s, 'Every song has a distinct normalised title/artist or length.', '每首歌的规范化标题、艺术家或时长都不相同。') })
          : `<div style="padding:0 16px;font-size:13px;font-weight:600;color:var(--accent)">${esc(s.lang === 'zh' ? `${groups.length} 组 · ${groups.reduce((a, g) => a + g.length, 0)} 个文件` : `${groups.length} groups · ${groups.reduce((a, g) => a + g.length, 0)} files`)}</div>
            ${groups.map((g, gi) => `<div class="m3-set-card" style="margin:10px 16px">
              <div class="row-between"><div style="font-size:14px;font-weight:600">${esc(g[0].title)}</div><span class="muted" style="font-size:12px">${g.length} ${esc(L(s, 'copies', '个副本'))}</span></div>
              <div class="muted" style="font-size:12px;margin-top:2px">${esc([g[0].artist, g[0].album].filter(Boolean).join(' · '))}</div>
              ${g.map((t, i) => `<div class="m3-alert-list-item" style="padding:9px 0;border-top:1px solid var(--border);margin-top:6px" data-act="play-track-context" data-key="${esc(t.id)}" data-list="${g.map((x) => x.id).join(',')}" data-pos="${i}">
                ${i === 0 ? `<span class="tag">KEEP</span>` : `<span style="width:38px"></span>`}
                <div class="grow" style="min-width:0"><div class="ellip" style="font-size:13.5px">${esc(t.title)}</div><div class="mono faint ellip" style="font-size:10.5px;margin-top:2px">${esc(t.format)} · ${fmtDur(t.duration)} · ${(t.size / 1048576).toFixed(2)} MB · ${esc(t.pcPath)}</div></div>
                ${icon('play', { style: 'm3', px: 20, color: 'var(--accent)' })}
              </div>`).join('')}
            </div>`).join('')}`}
      </div>
    </div>`;
  }

  function computeDuplicateGroups() {
    const groups = [];
    for (const d of (window.LILT_FIXTURE.duplicates || [])) {
      const list = (d.trackIds || []).map((id) => Store.track(id)).filter(Boolean);
      if (list.length > 1) groups.push(list.sort((a, b) => (b.format === 'FLAC') - (a.format === 'FLAC') || b.size - a.size));
    }
    return groups;
  }
  Store.groupsDuplicates = computeDuplicateGroups;

  function rulesScreenHtml(s) {
    const tree = Store.getFolderTree(s.tracks);
    const folders = Object.values(tree.nodes).filter((n) => n.path);
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Folder rules', '文件夹规则'))}
      <div class="m3-scroll" style="padding:8px 16px 24px" data-scroll-id="rules-scroll">
        <div class="m3-set-card" style="margin-bottom:10px">
          <div class="m3-set-switch-row" style="padding:2px 0">
            <div class="s-label">${esc(L(s, 'Only included folders', '仅显示包含的文件夹'))}<div class="muted" style="font-size:12px;font-weight:400;margin-top:2px">${esc(L(s, 'Changes apply to the library immediately.', '修改会立即应用到曲库。'))}</div></div>
            ${U.switchHtml(s.includeOnly, 'set-setting-flag', { flag: 'includeOnly' }, 'only included')}
          </div>
        </div>
        ${!folders.length ? U.emptyState({ android: true, title: L(s, 'No folders to rule', '没有可设置的文件夹'), body: L(s, 'Scan your device first.', '请先扫描设备。') })
          : folders.map((f) => {
            const ex = s.excluded.includes(f.path), inc = s.included.includes(f.path);
            return `<div class="m3-set-card" style="margin-bottom:8px;padding:12px 14px">
              <div class="row gap10">
                ${icon('folder', { style: 'm3', px: 22, color: 'var(--accent)' })}
                <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14px;font-weight:500">${esc(f.name)}</div><div class="muted ellip" style="font-size:11.5px;margin-top:2px">${esc(f.path)} · ${esc(D.tracksLabel(f.totalCount, s.lang))}</div></div>
              </div>
              <div class="row gap8" style="margin-top:10px;justify-content:flex-end">
                <button type="button" class="m3-cpill ${ex ? 'selected' : ''}" style="${ex ? 'background:var(--danger);color:#fff' : ''}" data-act="toggle-folder-rule" data-path="${esc(f.path)}" data-kind="exclude">${esc(L(s, 'Exclude', '排除'))}</button>
                <button type="button" class="m3-cpill ${inc ? 'selected' : ''}" data-act="toggle-folder-rule" data-path="${esc(f.path)}" data-kind="include">${esc(L(s, 'Include', '包含'))}</button>
              </div>
            </div>`;
          }).join('')}
      </div>
    </div>`;
  }

  function equalizerScreenHtml(s) {
    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Equalizer', '均衡器'))}
      <div class="m3-scroll" style="padding:4px 16px 28px" data-scroll-id="eq-scroll">
        <div style="font-size:20px;font-weight:600;margin:4px 0 4px">${esc(L(s, 'Ten-band equalizer', '十段均衡器'))}</div>
        <div class="muted" style="font-size:13px;margin-bottom:12px">${esc(L(s, 'Changes apply to the current output immediately.', '修改会立即应用到当前输出。'))}</div>
        ${U.eqPanel({ lang: s.lang, eq: s.eq, android: true, r1: false, showCurve: false, rawAccent: 'var(--accent)' })}
      </div>
    </div>`;
  }

  function aboutScreenHtml(s) {
    const st = s.updateState || 'idle';
    let statusHtml = '';
    if (st === 'checking') statusHtml = `<div class="row gap8" style="margin-top:10px;font-size:13px;color:var(--muted)"><span class="spin" style="display:inline-block;width:14px;height:14px;border:2px solid var(--accent);border-top-color:transparent;border-radius:50%"></span><span>${esc(L(s, 'Checking GitHub Releases…', '正在检查 GitHub Releases…'))}</span></div>`;
    else if (st === 'latest') statusHtml = `<div class="accent" style="font-size:13px;margin-top:10px">${esc(L(s, 'You are up to date (latest v0.2.6).', '已是最新版本（最新 v0.2.6）。'))}</div>`;
    else if (st === 'error') statusHtml = `<div class="danger" style="font-size:13px;margin-top:10px">${esc(L(s, 'Update check failed: offline prototype (no network requests sent)', '检查更新失败：离线原型（未发起网络请求）'))}</div>`;

    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'About', '关于'))}
      <div class="m3-scroll" style="padding:10px 22px 32px" data-scroll-id="about-scroll">
        <div style="font-size:38px;font-weight:600;color:var(--accent)">Lilt</div>
        <div style="font-size:13px;color:var(--muted);margin-top:2px">0.2.6 · Android</div>
        <div style="margin-top:26px;font-size:20px;font-weight:600">${esc(L(s, 'Software update', '软件更新'))}</div>
        <div class="muted" style="font-size:13px;margin-top:4px">${esc(L(s, 'Current version', '当前版本'))}: 0.2.6</div>
        ${statusHtml}
        <div class="row gap8" style="margin-top:14px">
          <button type="button" class="m3-perm-btn" style="margin-top:0;padding:10px 20px" data-act="check-updates-demo">${esc(L(s, 'Check for updates', '检查更新'))}</button>
          <span class="muted" style="font-size:11px;align-self:center">${esc(L(s, '(simulated offline)', '（本地模拟，不联网）'))}</span>
        </div>
        <div class="m3-set-card" style="margin:22px 0 0">
          <div class="m3-set-card-title">${esc(L(s, 'Privacy & local data', '隐私与本地数据'))}</div>
          <div class="muted" style="font-size:13px;line-height:1.65">${esc(L(s, 'Playlists, queues, favourites, listening history and custom tags stay on this phone. Online lyrics send only song metadata when enabled; Quark finder and update checks use the network only when opened.', '歌单、队列、收藏、听歌历史和自定义标签只保存在本机。开启在线歌词时仅发送歌曲元数据；夸克找歌与检查更新在你主动使用相关功能时联网。'))}</div>
        </div>
      </div>
    </div>`;
  }

  const R1_CAT_LABELS = {};

  function settingsHtml(s) {
    const cat = s.settingsCategoryAndroid || 'Home';
    if (cat === 'Home') {
      const cats = [
        { id: 'General', icon: 'sliders', zh: '通用', en: 'General' },
        { id: 'Library', icon: 'folder', zh: '曲库', en: 'Library' },
        { id: 'Playback', icon: 'play', zh: '播放', en: 'Playback' },
        { id: 'Lyrics', icon: 'lyrics', zh: '歌词', en: 'Lyrics' },
        { id: 'Data', icon: 'backup', zh: '数据', en: 'Data' },
      ];
      const rows = cats.map((c) => `<button type="button" class="m3-set-cat-row" data-act="settings-cat" data-val="${c.id}">
        <span class="m3-set-cat-ico">${icon(c.icon, { style: 'm3' })}</span>
        <span class="m3-set-cat-title">${esc(L(s, c.en, c.zh))}</span>
        ${icon('chevronRight', { style: 'm3', px: 22, color: 'var(--muted)' })}
      </button>`).join('');
      const aboutRow = `<button type="button" class="m3-set-cat-row" data-act="navigate" data-route="about">
        <span class="m3-set-cat-ico">${icon('info', { style: 'm3' })}</span>
        <span class="m3-set-cat-title">${esc(L(s, 'About', '关于'))}</span>
        ${icon('chevronRight', { style: 'm3', px: 22, color: 'var(--muted)' })}
      </button>`;
      return `<div class="m3-body" style="background:var(--bg)">
        ${appBar(s, L(s, 'Settings', '设置'))}
        <div class="m3-scroll"><div class="m3-settings-list">${rows}${aboutRow}<div style="height:24px"></div></div></div>
      </div>`;
    }

    const title = ({ General: L(s, 'General', '通用'), Library: L(s, 'Library', '曲库'), Playback: L(s, 'Playback', '播放'), Lyrics: L(s, 'Lyrics', '歌词'), Data: L(s, 'Data', '数据') })[cat] || L(s, 'Settings', '设置');
    const sw = (label, flag, val) => `<div class="m3-set-switch-row"><span class="s-label">${esc(label)}</span>${U.switchHtml(val != null ? val : s[flag], 'set-setting-flag', { flag }, label)}</div>`;
    const link = (label, act, data, sub) => `<div class="m3-set-link-row" data-act="${act}"${U.dataAttrs(data || {})}><div class="l-title">${esc(label)}${sub ? `<div class="muted" style="font-size:12px;margin-top:2px">${esc(sub)}</div>` : ''}</div>${icon('chevronRight', { style: 'm3', px: 22, color: 'var(--muted)' })}</div>`;
    const cpills = (items, current, act, scroll = false) => `<div class="m3-cpills ${scroll ? 'scroll' : ''}" style="margin:4px 0 6px">${items.map(([v, l]) => choicePill(l, String(current) === String(v), act, { val: v })).join('')}</div>`;

    let html = '';
    if (cat === 'General') {
      html += `<div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Appearance', '外观'))}</div>
        <div class="m3-set-label" style="margin-top:2px">${esc(L(s, 'Theme pack', '主题皮肤'))}</div>
        <div style="display:grid;grid-template-columns:repeat(3,1fr);gap:6px;margin:8px 0">${D.THEME_PACKS.map((p) => `<button type="button" class="m3-cpill ${s.pack === p.id ? 'selected' : ''}" style="padding:7px 5px;font-size:11.5px;text-align:center;justify-content:center" data-act="set-pack" data-val="${p.id}">${esc(L(s, p.en, p.zh))}</button>`).join('')}</div>`;
      if (s.pack === 'classic') {
        html += `<div class="m3-set-label">${esc(L(s, 'Theme', '主题'))}</div>
          ${cpills([['black', L(s, 'Black', '纯黑')], ['dark', L(s, 'Dark', '深色')], ['light', L(s, 'Light', '浅色')], ['system', L(s, 'System', '跟随系统')]], s.theme, 'set-theme-mode', true)}
          <div class="m3-set-label">${esc(L(s, 'Accent', '强调色'))}</div>
          <div class="row gap12 wrap" style="padding:10px 0">${D.ANDROID_ACCENTS.map((a) => `<button type="button" class="m3-color-dot" style="background:${a.color};${s.accent === a.id ? 'box-shadow:0 0 0 2px var(--surface),0 0 0 3.5px var(--text)' : ''}" data-act="set-accent" data-val="${a.id}" aria-label="${a.label}" title="${a.label}">${s.accent === a.id ? icon('check', { px: 18 }) : ''}</button>`).join('')}</div>`;
      } else if (s.pack === 'custom') {
        html += `<div class="row gap8 wrap" style="margin:8px 0">
          <label class="m3-perm-btn" style="margin-top:0;padding:9px 16px;font-size:13px;cursor:pointer">${esc(L(s, 'Choose wallpaper', '选择壁纸'))}<input type="file" accept="image/*" class="sr-only" data-act="file-wallpaper"></label>
          ${s.customWallpaper ? `<button type="button" class="m3-sel-text-btn" data-act="clear-wallpaper">${esc(L(s, 'Clear', '清除'))}</button><span class="muted ellip" style="font-size:11.5px;max-width:120px">${esc(s.customWallpaperName || 'wallpaper.png')}</span>` : ''}
        </div>`;
      }
      html += `</div>`;
      html += `<div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Language', '语言'))}</div>
        ${cpills([['en', 'English'], ['zh', '中文']], s.lang, 'set-lang')}
      </div>`;
    } else if (cat === 'Library') {
      const scanSub = s.scanState === 'scanning' ? L(s, `Scanning… ${s.scanSeen} found`, `正在扫描… 已找到 ${s.scanSeen} 首`) : L(s, `${s.tracks.length} songs in the library · ${Store.visibleTracks().length} visible`, `曲库中有 ${s.tracks.length} 首歌 · 当前显示 ${Store.visibleTracks().length} 首`);
      html += `<div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Library', '曲库'))}</div>
        ${sw(L(s, 'Include-only folders', '仅包含指定文件夹'), 'includeOnly')}
        ${link(L(s, 'Folder rules', '文件夹规则'), 'navigate', { route: 'rules' })}
        ${link(L(s, 'Missing files', '失效文件'), 'navigate', { route: 'missing' })}
        ${link(L(s, 'Duplicate songs', '重复歌曲'), 'navigate', { route: 'duplicates' })}
        <div class="row" style="padding:12px 0 4px;gap:10px">
          <div class="grow"><div style="font-size:15px;font-weight:500">${esc(L(s, 'Device scan', '设备扫描'))}</div><div class="muted" style="font-size:13px;margin-top:2px">${esc(scanSub)}</div></div>
          <button type="button" class="m3-sel-text-btn row gap6" data-act="rescan-demo">${icon('refresh', { px: 16 })}<span>${esc(L(s, 'Rescan', '重新扫描'))}</span></button>
        </div>
      </div>`;
    } else if (cat === 'Playback') {
      const fadeSlider = (label, key, val) => `<div style="margin-top:10px">
        <div class="row-between"><span style="font-size:15px">${esc(label)}</span><span class="muted js-setting-val-${key}" style="font-size:13px">${val <= 0 ? L(s, 'Off', '关闭') : (val / 1000).toFixed(1) + ' s'}</span></div>
        ${U.rangeHtml({ value: val, min: 0, max: 4000, step: 250, act: 'fade-slider', data: { key }, label })}</div>`;
      const lyricsSlider = (label, key, val, min, max, step, unit) => `<div style="margin-top:8px">
        <div class="row-between"><span style="font-size:15px">${esc(label)}</span><span class="muted js-setting-val-${key}" style="font-size:13px">${unit === '%' ? Math.round(val) + ' %' : Number(val).toFixed(1) + ' ' + unit}</span></div>
        ${U.rangeHtml({ value: val, min, max, step, act: 'lyrics-setting-slider', data: { key }, label })}</div>`;

      html += `<div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Audio', '音频'))}</div>
        ${link(L(s, 'Equalizer', '均衡器'), 'navigate', { route: 'equalizer' })}
        <div class="m3-set-label">${esc(L(s, 'Previous button', '上一首按钮'))}</div>
        ${cpills([['0', L(s, 'Restart after 10s', '10 秒后重播')], ['1', L(s, 'Always previous', '总是上一首')]], s.previousAlways ? '1' : '0', 'set-prev-always', true)}
        <div class="m3-set-label">${esc(L(s, 'Play counts after', '计入播放的阈值'))}</div>
        ${cpills([[10, '10%'], [30, '30%'], [50, '50%'], [90, '90%']], s.minPlayPercent, 'set-min-play-pct', true)}
        ${fadeSlider(L(s, 'Fade in on play', '播放淡入'), 'fadeInMs', s.fadeInMs || 0)}
        ${fadeSlider(L(s, 'Fade out on pause', '暂停淡出'), 'fadeOutMs', s.fadeOutMs || 0)}
        ${sw(L(s, 'Audio visualizer', '音频可视化'), 'visualizer')}
      </div>
      <div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Lock screen', '锁屏'))}</div>
        ${sw(L(s, 'Show the player on the lock screen', '锁屏显示播放界面'), 'lockScreenPlayer')}
        ${!s.overlayPerm && s.lockScreenPlayer ? `<div class="row gap8" style="padding:4px 0"><span class="muted grow" style="font-size:12px">${esc(L(s, 'Overlay permission is not granted yet, so automatic display may be blocked.', '尚未授予悬浮窗权限，自动弹出可能被系统拦截。'))}</span><button type="button" class="m3-sel-text-btn" data-act="grant-overlay-permission">${esc(L(s, 'Grant', '去授权'))}</button></div>` : ''}
        <button type="button" class="m3-sel-text-btn" style="margin-top:8px;padding-left:0" data-act="toggle-lockscreen-preview-perm">${esc(L(s, 'Preview lock screen', '预览锁屏界面'))}</button>
      </div>
      <div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Queues', '队列'))}</div>
        ${sw(L(s, 'Remember queue positions', '记住队列位置'), 'rememberQueuePositions')}
        <div class="m3-set-label">${esc(L(s, 'Same-name queue', '同名队列'))}</div>
        ${cpills([['replace', L(s, 'Replace', '替换')], ['merge', L(s, 'Merge', '合并')]], s.queueConflict, 'set-queue-conflict')}
      </div>`;
      s._lyricsSliderHelper = lyricsSlider;
    } else if (cat === 'Lyrics') {
      const ls = (label, key, val, min, max, step, fmt) => `<div style="margin-top:8px">
        <div class="row-between"><span style="font-size:15px">${esc(label)}</span><span class="muted js-setting-val-${key}" style="font-size:13px">${esc(fmt(val))}</span></div>
        ${U.rangeHtml({ value: val, min, max, step, act: 'lyrics-setting-slider', data: { key }, label })}</div>`;
      const colorRow = (label, target, col, customFlag) => `<div class="m3-color-swatch-row">
        <span style="font-size:15px">${esc(label)}</span>
        <div class="row gap8">
          ${customFlag ? `<button type="button" class="m3-sel-text-btn" style="font-size:12px;padding:4px" data-act="reset-float-color" data-which="${target}">${esc(L(s, 'Default', '默认'))}</button>` : ''}
          <button type="button" data-act="open-color-picker" data-target="${target}" style="width:34px;height:34px;border-radius:50%;background:${esc(col)};border:2px solid rgba(255,255,255,.25)" aria-label="${esc(label)}"></button>
        </div>
      </div>`;

      html += `<div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Lyrics', '歌词'))}</div>
        ${ls(L(s, 'Font size', '字号'), 'lyricsFontSize', s.lyricsFontSize, 12, 24, 0.5, (v) => `${Number(v).toFixed(1)} sp`)}
        ${ls(L(s, 'Opacity', '透明度'), 'lyricsOpacity', s.lyricsOpacity, 35, 100, 5, (v) => `${Math.round(v)} %`)}
        <div class="js-lyrics-setting-preview-main" style="font-size:${s.lyricsFontSize + 2}px;font-weight:600;color:var(--accent);opacity:${s.lyricsOpacity / 100};margin-top:8px;line-height:1.45">${esc(L(s, 'Glass horizon, open wide', '玻璃地平线，向远处展开'))}</div>
        <div class="js-lyrics-setting-preview-sub" style="font-size:${s.lyricsFontSize}px;color:var(--muted);opacity:${s.lyricsOpacity / 100};line-height:1.45">${esc(L(s, 'A steady pulse beneath the floor', '地板下稳定的脉搏'))}</div>
        <div style="text-align:right;margin-top:6px"><button type="button" class="m3-sel-text-btn" data-act="lyrics-setting-reset">${esc(L(s, 'Restore defaults', '恢复默认'))}</button></div>
      </div>
      <div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Online lyrics', '在线歌词'))}</div>
        ${sw(L(s, 'Fetch lyrics while playing', '播放时获取歌词'), 'onlineLyrics')}
        <div class="muted" style="font-size:13px;font-weight:600;margin-top:8px">${esc(L(s, 'Preferred source', '首选歌词源'))}</div>
        <div class="m3-cpills scroll" style="margin-top:8px">${[['auto', L(s, 'Automatic', '自动')], ['netease', L(s, 'NetEase', '网易云')], ['qq', L(s, 'QQ Music', 'QQ音乐')], ['lrclib', 'LRCLIB']].map(([v, l]) => `<button type="button" class="chip ${s.lyricsProvider === v ? 'selected' : ''}" style="border-radius:8px;border:1px solid var(--border);height:32px;padding:0 12px;background:${s.lyricsProvider === v ? 'var(--accent-soft)' : 'var(--surface-hi)'};color:${s.lyricsProvider === v ? 'var(--accent)' : 'var(--text)'}" data-act="set-lyrics-provider" data-val="${v}">${esc(l)}</button>`).join('')}</div>
        ${sw(L(s, 'Convert to Simplified Chinese', '转换为简体中文'), 'lyricsSimplified')}
        ${sw(L(s, 'Show translation', '显示翻译'), 'lyricsTranslation')}
        <div class="row gap10" style="margin-top:8px;align-items:center"><button type="button" class="m3-sel-text-btn" style="padding-left:0" data-act="clear-lyrics-cache">${esc(L(s, 'Clear cache', '清理缓存'))}</button>${s.lyricsCacheCount === 0 ? `<span class="accent" style="font-size:12px">${esc(L(s, 'Cleared', '已清理'))}</span>` : ''}</div>
      </div>
      <div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Floating lyrics', '悬浮歌词'))}</div>
        ${sw(L(s, 'Show over other apps', '在其他应用上层显示'), 'floatingLyrics')}
        ${s.floatingLyrics && !s.overlayPerm ? `<div class="row gap8"><span class="muted grow" style="font-size:12px">${esc(L(s, 'Overlay permission is not granted yet.', '尚未授予悬浮窗权限。'))}</span><button type="button" class="m3-sel-text-btn" data-act="grant-overlay-permission">${esc(L(s, 'Grant', '去授权'))}</button></div>` : ''}
        ${sw(L(s, 'Lock position and controls', '锁定位置与控件'), 'floatingLyricsLocked')}
        ${ls(L(s, 'Floating size', '悬浮歌词字号'), 'floatingFontSize', s.floatingFontSize, 18, 44, 0.5, (v) => `${Number(v).toFixed(1)} sp`)}
        ${ls(L(s, 'Floating width', '悬浮歌词宽度'), 'floatingWidthDp', s.floatingWidthDp, 200, 360, 10, (v) => `${Math.round(v)} dp`)}
        ${colorRow(L(s, 'Played color', '已播放颜色'), 'played', s.floatingPlayedColor, s.floatingPlayedCustom)}
        ${colorRow(L(s, 'Unplayed color', '未播放颜色'), 'unplayed', s.floatingUnplayedColor, s.floatingUnplayedCustom)}
        <div class="m3-color-preview-bar">
          <div style="color:${esc(s.floatingPlayedColor)};font-weight:700">晚风穿过空荡的站台</div>
          <div style="color:${esc(s.floatingUnplayedColor)};margin-top:4px">我把旧车票折成一只小船</div>
        </div>
        <div style="margin-top:10px">${link(L(s, 'Add home screen widget', '添加主屏小部件'), 'open-widget-scene')}</div>
      </div>`;
    } else if (cat === 'Data') {
      if (s.removedSongs.length) {
        html += `<div class="m3-set-card">
          <div class="m3-set-card-title">${esc(L(s, 'Removed songs', '已移除的歌曲'))}</div>
          <div class="row"><span class="muted grow" style="font-size:13px">${s.removedSongs.length} ${esc(L(s, 'removed', '首已移除'))}</span><button type="button" class="m3-sel-text-btn" data-act="restore-removed-songs">${esc(L(s, 'Restore', '恢复'))}</button></div>
        </div>`;
      }
      html += `<div class="m3-set-card">
        <div class="m3-set-card-title">${esc(L(s, 'Backup & restore', '备份与恢复'))}</div>
        ${link(L(s, 'Export backup', '导出备份'), 'export-backup-toast')}
        ${link(L(s, 'Restore backup', '恢复备份'), 'restore-backup-prompt')}
      </div>`;
    }

    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, title)}
      <div class="m3-scroll" data-scroll-id="settings-cat-scroll"><div style="padding:12px 18px 28px">${html}<div style="height:8px"></div></div></div>
    </div>`;
  }

  // ---- QuarkFinderScreen (offline-honest prototype) ----
  function quarkFinderHtml(s) {
    const actions = m3IconBtn({ icon: 'openExternal', act: 'quark-search-browser-demo', label: L(s, 'Open gequbao in browser', '在浏览器打开歌曲宝') });
    const collapsed = !!s.quarkWebCollapsed;
    const kw = s.quarkKeyword || s.quarkQuery || '';
    const suggestions = kw.trim() ? s.tracks.filter((t) => (t.title + t.artist).toLowerCase().includes(kw.trim().toLowerCase()) || /晚风|车站/.test(kw)).slice(0, 4) : [];

    return `<div class="m3-body" style="background:var(--bg)">
      ${appBar(s, L(s, 'Online songs', '在线找歌'), { actions })}
      <div class="m3-scroll" style="padding:0 16px 26px" data-scroll-id="quark-scroll">
        <div class="m3-out-field" style="margin-top:4px">
          <div class="row" style="border:1px solid var(--border-strong);border-radius:26px;padding:0 12px;background:var(--surface);height:50px">
            ${icon('search', { style: 'm3', px: 20, color: 'var(--muted)' })}
            <input type="text" style="flex:1;background:transparent;border:none;outline:none;margin-left:8px;color:var(--text);font-size:14px" value="${esc(kw)}" placeholder="${esc(L(s, 'Song name or artist', '歌名或歌手'))}" data-act="quark-finder-kw" id="quark-finder-kw-input">
            ${kw ? m3IconBtn({ icon: 'close', act: 'quark-clear-kw', label: L(s, 'Clear', '清空'), size: 34, iconSize: 18 }) : ''}
            <button type="button" class="m3-sel-text-btn" data-act="quark-mock-search">${esc(L(s, 'Search', '搜索'))}</button>
          </div>
        </div>

        <div class="row-between" style="margin-top:8px;padding:4px 2px">
          <span class="accent" style="font-size:12px">${esc(s.quarkBrowserUrl ? L(s, 'Search URL ready (not opened)', '搜索链接已生成（未打开）') : collapsed ? L(s, 'Web panel hidden', '网页面板已收起') : L(s, 'Offline demo WebView · not connected', '离线示意网页 · 未发起网络连接'))}</span>
          <button type="button" class="m3-sel-text-btn" style="font-size:12px;padding:4px 6px" data-act="toggle-quark-web">${esc(collapsed ? L(s, 'Show web', '展开网页') : L(s, 'Hide web', '收起网页'))}</button>
        </div>

        ${!collapsed ? `<div style="border:1px solid var(--border);border-radius:16px;background:var(--surface);overflow:hidden;margin-bottom:10px;height:188px;display:flex;flex-direction:column">
          <div style="height:34px;background:var(--surface-hi);display:flex;align-items:center;justify-content:space-between;padding:0 10px;font-size:11px;color:var(--muted)">
            <span class="mono ellip">gequbao.com</span>
            <button type="button" class="m3-sel-text-btn" style="font-size:11px;padding:2px 6px" data-act="quark-web-reload">${icon('refresh', { px: 13 })}<span style="margin-left:3px">${esc(L(s, 'Reload', '刷新'))}</span></button>
          </div>
          <div style="flex:1;padding:16px;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;gap:8px;color:var(--muted);font-size:12px">
            ${icon('globe', { style: 'm3', px: 28, color: 'var(--accent)' })}
            <div style="color:var(--text);font-weight:600">${esc(L(s, 'WebView preview placeholder (offline prototype)', 'WebView 预览占位（离线原型，不加载真实网页）'))}</div>
            <div>${esc(L(s, 'Complete security verification below, then links appear automatically', '请在下方完成网页安全验证，通过后会自动继续'))}</div>
          </div>
        </div>` : ''}

        <div class="m3-set-card" style="margin-bottom:12px">
          <div class="m3-set-card-title">${esc(L(s, 'Decode pasted link', '粘贴链接本地解码'))}</div>
          <div class="muted" style="font-size:12px;line-height:1.5;margin-bottom:8px">${esc(L(s, 'Paste download or Quark link — parsed 100% locally on device.', '粘贴下载链接或夸克链接——完全在本机本地解析，不联网。'))}</div>
          <input type="text" class="m3-tf mono" style="font-size:12px" value="${esc(s.quarkInput || '')}" placeholder="${esc(L(s, 'https://www.gequbao.com/dp/… or https://pan.quark.cn/s/…', 'https://www.gequbao.com/dp/… 或 https://pan.quark.cn/s/…'))}" data-act="quark-input-live">
          <div class="row gap8" style="margin-top:6px">
            <button type="button" class="m3-cpill selected" data-act="quark-fill-sample">${esc(L(s, 'Fill sample /dp/ link', '填入示例 /dp/ 链接'))}</button>
          </div>
          <div id="quark-parse-result">${Store.renderQuarkResultHtml(s.quarkInput || '', s.lang)}</div>
        </div>

        <div style="font-size:14px;font-weight:600;color:var(--text);margin:10px 2px 6px">${esc(L(s, 'Song matches (tap for Quark link)', '歌曲匹配（点击获取夸克链接）'))}</div>
        ${kw.trim() ? (suggestions.length ? suggestions.map((t, i) => `<div class="m3-folder-row" style="padding-left:6px;padding-right:6px" data-act="quark-pick-suggestion" data-key="${esc(t.id)}">
          ${U.coverHtml(t, { size: 42, radius: 8, mode: 'android' })}
          <div class="grow" style="min-width:0"><div class="ellip" style="font-size:14px;font-weight:500">${esc(t.title)}</div><div class="muted ellip" style="font-size:12px">${esc(t.artist)} · ${esc(t.album)}</div></div>
          <span class="tag neutral">${esc(L(s, 'Quark share', '夸克网盘分享'))}</span>
        </div>`).join('') : `<div class="muted" style="font-size:12.5px;padding:10px 2px">${esc(L(s, 'No matching suggestions', '没有找到匹配的歌曲'))}</div>`)
          : `<div class="muted" style="font-size:12.5px;line-height:1.6;padding:4px 2px">${esc(L(s, 'Enter a song name above to find its Quark share link, or paste a download link below to decode it locally.', '在上方输入歌名搜索夸克网盘分享链接，或在下方粘贴下载链接直接本地解码。'))}</div>`}

        ${s.quarkSelectedMock ? `<div class="m3-set-card" style="margin:10px 0 0;background:var(--surface)">
          <div class="row-between"><span class="accent" style="font-size:13px;font-weight:600">${esc(L(s, 'Sample share link (local demo, offline)', '示例分享链接（本地演示，离线）'))}</span><span class="tag neutral">示例</span></div>
          <div class="mono" style="font-size:12px;margin-top:8px;word-break:break-all">${esc(s.quarkSelectedMock.url)}</div>
          <div class="muted" style="font-size:12px;margin-top:4px">${esc(L(s, 'Extraction code: ', '提取码：'))}${esc(s.quarkSelectedMock.pwd)}</div>
          <div class="row gap8 wrap" style="margin-top:10px">
            <button type="button" class="m3-cpill selected" data-act="copy-local" data-text="${esc(s.quarkSelectedMock.url)}">${esc(L(s, 'Copy link', '复制链接'))}</button>
            <button type="button" class="m3-cpill" data-act="copy-local" data-text="${esc(s.quarkSelectedMock.pwd)}">${esc(L(s, 'Copy code', '复制提取码'))}</button>
            <button type="button" class="m3-cpill" data-act="quark-open-external-demo" data-url="${esc(s.quarkSelectedMock.url)}">${esc(L(s, 'Open', '打开'))}</button>
          </div>
        </div>` : ''}

        <div class="muted" style="font-size:11.5px;line-height:1.55;margin-top:14px">${esc(L(s, 'Links come from gequbao (third-party site). Download only music you have the right to access.', '链接来自第三方网站歌曲宝（gequbao），请仅下载和使用自己有版权或已获授权的音乐。'))}</div>
      </div>
    </div>` + playerQueueBarHtml(s);
  }

  // ---- Outer surfaces: Permission, LockScreen, Floating lyrics, Notification, Widget, Launcher ----
  function launcherHtml(s, opts = {}) {
    const apps = [
      ['YouTube', '#F4F4F4', '#E62117', '▶'], ['Settings', '#E8ECF4', '#4C84C4', '⚙'], ['Photos', '#FFFFFF', '#E8483F', '❀'], ['Gmail', '#FFFFFF', '#D93025', 'M'],
      ['Calendar', '#FFFFFF', '#1A73E8', '24'], ['Camera', '#E8EEF6', '#5F6368', '◎'], ['Chrome', '#FFFFFF', '#EA4335', '●'], ['Clock', '#E3ECF8', '#1A73E8', '◷'],
      ['Contacts', '#FFFFFF', '#4285F4', '☺'], ['Drive', '#FFFFFF', '#188038', '△'], ['Files', '#F4F6FA', '#4285F4', '▤'], ['Maps', '#FFFFFF', '#34A853', '◆'],
    ];
    return `<div class="android-launcher">
      <div class="al-clock">3:41</div>
      <div class="al-date">Thu, Dec 24</div>
      <div class="al-app-grid">${apps.slice(0, 8).map(([n, bg, fg, ch]) => `<div class="al-app"><div class="al-app-ico" style="background:${bg};color:${fg}">${ch}</div><span>${n}</span></div>`).join('')}</div>
      <div class="al-dock">${[['Phone', '#34A853', '☎'], ['Messages', '#4285F4', '✉'], ['Chrome', '#EA4335', '●'], ['Lilt', '#1E1B18', '♫']].map(([n, bg, ch]) => `<div class="al-app"><div class="al-app-ico" style="background:${bg === '#1E1B18' ? 'linear-gradient(135deg,#EAA574,#C48A5B)' : bg};color:${n === 'Lilt' ? '#1C1410' : (n === 'YouTube' || n === 'Gmail' ? '#D93025' : '#fff')}">${ch}</div></div>`).join('')}</div>
      <div class="al-gbar-search"><span style="color:#4285F4">G</span><span style="font-size:14px;color:#666;font-weight:400;flex:1;margin-left:12px">Search</span><span style="color:#4285F4">🎙</span></div>
      ${opts.overlayHtml || ''}
    </div>`;
  }

  function permissionScreenHtml(s, deniedOverride) {
    const denied = deniedOverride != null ? deniedOverride : (s.perm === 'denied');
    const dialog = s.sysPermDialog ? `<div class="m3-sys-perm-scrim">
      <div class="m3-sys-perm-card" role="dialog" aria-modal="true">
        <div class="sp-icon">${icon('musicNote', { style: 'm3', px: 28 })}</div>
        <div class="sp-text">${esc(L(s, 'Allow Lilt to access music and audio on this device?', '允许 Lilt 访问此设备上的音乐和音频？'))}</div>
        <button type="button" class="sp-btn" data-act="sys-perm-allow">${esc(L(s, 'Allow', '允许'))}</button>
        <button type="button" class="sp-btn secondary" data-act="sys-perm-deny">${esc(L(s, "Don't allow", '不允许'))}</button>
      </div>
    </div>` : '';
    const privacy = L(s, 'Online lyrics are on by default and can be turned off in Settings. Looking up lyrics sends only the song title, artist, album and duration — never your audio files, paths or listening history. Apart from that, the app goes online only when you check for updates in About.', '在线歌词默认开启，可在设置中关闭。查找歌词时只发送歌名、艺术家、专辑和时长——不会上传音频文件、路径或收听记录。除此之外，只有在「关于」页手动检查更新时才会联网。');
    const sysSettingsMock = s.sysAppSettingsMock ? `<div class="m3-sys-perm-scrim"><div class="m3-sys-perm-card" style="text-align:left;padding:20px 22px">
      <div style="font-size:19px;font-weight:600;margin-bottom:8px">Lilt · 应用权限</div>
      <div style="font-size:14px;padding:12px 0;border-top:1px solid #D5D1E0;border-bottom:1px solid #D5D1E0" class="row-between"><span>音乐和音频</span><button type="button" class="switch ${s.perm === 'granted' ? 'on' : ''}" data-act="toggle-perm-in-settings"></button></div>
      <div style="text-align:right;margin-top:14px"><button type="button" class="m3-sel-text-btn" data-act="close-sys-app-settings">返回 Lilt</button></div>
    </div></div>` : '';

    return `<div style="display:flex;flex-direction:column;height:100%;background:var(--bg);position:relative">
      ${statusBar(s)}
      <div class="m3-perm-screen">
        <div class="m3-perm-folder">${icon('folderOpen', { px: 58, style: 'line' }).replace('stroke-width="1.75"', 'stroke-width="1.4"')}</div>
        <div class="m3-perm-title">${esc(L(s, 'Your music stays here', '你的音乐留在这里'))}</div>
        <div class="m3-perm-body">${esc(L(s, 'Lilt needs permission to read audio files on this phone. Your library, playlists and listening history stay on this device.', 'Lilt 需要读取手机上的音频文件。曲库、歌单与收听记录都保存在本机。'))}</div>
        <div class="m3-perm-privacy">${esc(privacy)}</div>
        ${denied ? `<div class="m3-perm-body" style="margin-top:14px">${esc(L(s, 'Audio access was not granted, so Lilt cannot find or play your local songs. You can retry, or enable Music and audio in the app’s system settings.', '尚未获得音频权限，Lilt 无法查找和播放本地歌曲。你可以重试，或在系统应用设置中允许「音乐和音频」访问。'))}</div>` : ''}
        <button type="button" class="m3-perm-btn" data-act="request-audio-permission">${esc(denied ? L(s, 'Try audio access again', '重新授予音频权限') : L(s, 'Allow audio access', '允许访问音频'))}</button>
        <button type="button" class="m3-perm-btn2" data-act="open-app-settings-mock">${icon('settings', { style: 'm3', px: 18 })}<span>${esc(L(s, 'Open app settings', '打开应用设置'))}</span></button>
      </div>
      ${navBar(s)}
      ${dialog}${sysSettingsMock}
    </div>`;
  }

  function lockScreenHtml(s) {
    const horizUnlock = s.design === 'r1';
    const tr = Store.currentTrack();
    const pair = U.androidArtColors(tr ? tr.androidAlbumId : 0);
    const accentHex = D.ANDROID_ACCENTS.find((a) => a.id === s.accent)?.color || '#EAA574';
    const doc = Store.currentLyricsDoc();
    const compact = window.innerHeight < 700;
    const coverSize = compact ? Math.max(92, Math.min(window.innerWidth * 0.42, window.innerHeight * 0.20, 148)) : Math.max(150, Math.min(window.innerWidth * 0.62, window.innerHeight * 0.26, 200));
    const playSize = compact ? 64 : 76;

    // Underlying simulated Android surface (keyguard by default so we demonstrate non-bypassing; or home launcher)
    const underlying = s.navParams.underlying || 'keyguard';
    let underHtml = '';
    if (s.kgUnlockedDemo) {
      underHtml = launcherHtml(s, {
        overlayHtml: `<button type="button" class="kg-demo-banner-bottom" data-act="relock-lilt-surface">${icon('check', { px: 14 })}<span>系统 PIN 已通过 · 已进入桌面（点此返回）</span></button>`,
      });
    } else if (underlying === 'keyguard') {
      const draft = s.kgPinDraft || '';
      const digits = [1, 2, 3, 4, 5, 6, 7, 8, 9].map((d) => `<button type="button" class="m3-pin-key" data-act="keyguard-pin-tap" data-digit="${d}">${d}</button>`).join('');
      const dots = [0, 1, 2, 3].map((i) => `<i class="${i < draft.length ? 'on' : ''}"></i>`).join('');
      underHtml = `<div class="m3-keyguard">
        <div class="kg-lock">${icon('lock', { px: 20 })}<span>系统锁屏 Keyguard（模拟）· Lilt 已 finish()</span></div>
        <div class="kg-time">3:41</div><div class="kg-date">12月24日 星期四</div>
        <div class="kg-notif row gap8"><span style="opacity:.85;display:flex">${icon('musicNote', { style: 'm3', px: 18 })}</span><span class="grow ellip">Lilt · ${esc(tr ? tr.title : '正在播放')}</span><span style="font-size:11px;opacity:.65">现在</span></div>
        <div class="grow"></div>
        <div class="m3-pin-dots">${dots}</div>
        <div class="m3-keyguard-hint">${horizUnlock ? '左右滑动只关闭了 Lilt 锁屏页，系统 PIN 锁仍在。' : '上滑只关闭了 Lilt 锁屏页，系统 PIN 锁仍在。'}<br>输入任意 4 位 PIN 或点「演示」查看解锁到桌面。</div>
        <div class="m3-pin-pad">${digits}<button type="button" class="m3-pin-key m3-pin-side" data-act="keyguard-pin-clear">清除</button><button type="button" class="m3-pin-key" data-act="keyguard-pin-tap" data-digit="0">0</button><button type="button" class="m3-pin-key m3-pin-side accent" data-act="keyguard-pin-demo">演示</button></div>
      </div>`;
    } else {
      underHtml = launcherHtml(s);
    }

    // Five-line lyric window
    let lyricsLines = '';
    if (!tr) lyricsLines = `<div class="m3-lk-line" style="opacity:.42">${esc(L(s, 'Nothing playing', '暂无播放'))}</div>`;
    else if (doc.empty) lyricsLines = `<div class="m3-lk-line" style="opacity:.42">${esc(L(s, 'No lyrics', '暂无歌词'))}</div>`;
    else {
      const idx = doc.timed ? Math.max(0, D.activeLyricIndex(doc, s.position, tr.lyricsOffsetMs || 0)) : 0;
      const base = idx - 2;
      for (let k = 0; k < 5; k++) {
        const j = base + k;
        const l = j >= 0 && j < doc.lines.length ? doc.lines[j] : null;
        const rel = Math.abs(j - idx);
        const txt = l ? D.splitTranslation(l).main : '';
        const isAct = j === idx && l;
        lyricsLines += `<div class="m3-lk-line ${isAct ? 'active' : ''}" style="opacity:${isAct ? 1 : (rel === 1 ? 0.62 : 0.38)};font-size:${isAct ? (compact ? 15 : 18) : (compact ? 12.5 : 14.5)}px;color:${isAct ? accentHex : 'rgba(255,255,255,.92)'}">${esc(txt)}</div>`;
      }
    }

    const m = D.modeMeta(s.mode, s.lang);
    const modeCol = s.mode === 'sequential' ? 'rgba(255,255,255,.82)' : accentHex;
    const pct = tr && tr.duration ? (s.position / tr.duration * 100).toFixed(2) : 0;

    return `<div class="m3-lock-root">
      <div class="m3-lock-under">${underHtml}</div>
      ${s.lockRevealed && !s.kgUnlockedDemo ? `<button type="button" class="m3-perm-btn" style="position:absolute;top:10px;right:10px;left:auto;z-index:12;padding:5px 10px;font-size:10.5px;height:auto;border-radius:999px;margin-top:0;background:rgba(20,20,22,.88);color:#fff;border:1px solid rgba(255,255,255,.24);display:inline-flex;align-items:center;gap:4px" data-act="relock-lilt-surface">${icon('lock', { px: 12 })}<span>返回 Lilt 锁屏预览</span></button>` : ''}
      <div class="m3-lock-surface js-lock-drag ${compact ? 'm3-lock-compact' : ''}" data-lock-dir="${horizUnlock ? 'both' : 'up'}" style="--accent:${accentHex};color:${accentHex};transform:${s.lockRevealed ? (horizUnlock ? 'translateX(-110%)' : 'translateY(-110%)') : (horizUnlock ? 'translateX(0px)' : 'translateY(0px)')};opacity:${s.lockRevealed ? 0 : 1};transition:transform .36s cubic-bezier(.2,.85,.25,1), opacity .3s;pointer-events:${s.lockRevealed ? 'none' : 'auto'}">
        <div class="m3-lock-wallpaper" style="background:linear-gradient(135deg, ${pair[0]}, ${pair[1]})"></div>
        <div class="m3-lock-veil"></div>
        <div class="m3-lock-col">
          <div style="height:${compact ? 4 : 10}px"></div>
          <div class="m3-lock-date">${esc(s.lang === 'zh' ? '12月24日 周四' : 'Thu, Dec 24')}</div>
          <div class="m3-lock-clock">3:41</div>
          <div style="height:${compact ? 10 : 18}px"></div>
          ${U.coverHtml(tr || { androidAlbumId: 1 }, { size: coverSize, radius: 20, mode: 'android', noteSize: 42, shadow: '0 22px 44px rgba(0,0,0,.48)' })}
          <div style="height:${compact ? 10 : 16}px"></div>
          <div class="m3-lock-title" style="font-size:${compact ? 15 : 20}px">${esc(tr ? tr.title : L(s, 'Nothing playing', '暂无播放'))}</div>
          <div class="m3-lock-sub">${esc(tr ? [tr.artist, tr.album].filter(Boolean).join(' · ') : '')}</div>
          <div class="m3-lock-lyrics">${lyricsLines}</div>
          <div class="m3-seek-col" style="margin-top:6px">
            <input type="range" class="lilt-range js-seek-range" min="0" max="1000" value="${Math.round(Number(pct) * 10)}" style="--fill:${pct}%;--range-color:#fff" aria-label="播放进度">
            <div class="m3-seek-times" style="color:rgba(255,255,255,.72)"><span class="js-pos-text">${fmtDur(s.position)}</span><span class="js-dur-text">${fmtDur(tr ? tr.duration : 0)}</span></div>
          </div>
          <div class="m3-lock-transport">
            <div class="m3-lock-tp-side"><button type="button" class="m3-icon-btn" style="width:48px;height:48px;color:${tr && tr.favorite ? D.FAV_RED : 'rgba(255,255,255,.82)'}" data-act="toggle-favorite-current">${U.heartSvg(tr ? tr.favorite : false, compact ? 24 : 26)}</button></div>
            <div class="m3-lock-tp-center">
              ${m3IconBtn({ icon: 'prev', act: 'prev-track', label: L(s, 'Previous', '上一首'), size: compact ? 48 : 52, iconSize: compact ? 32 : 36, color: '#fff' })}
              <button type="button" class="m3-lock-play" style="width:${playSize}px;height:${playSize}px;margin:0 4px" data-act="toggle-play" aria-label="${esc(L(s, 'Play or pause', '播放或暂停'))}">${icon(s.playing ? 'pause' : 'play', { style: 'm3', px: compact ? 30 : 34, filled: true })}</button>
              ${m3IconBtn({ icon: 'next', act: 'next-track', label: L(s, 'Next', '下一首'), size: compact ? 48 : 52, iconSize: compact ? 32 : 36, color: '#fff' })}
            </div>
            <div class="m3-lock-tp-side" style="justify-content:flex-end"><button type="button" class="m3-mode-vbtn ${s.mode !== 'sequential' ? 'active' : ''}" style="color:${modeCol};background:none;padding:2px 6px" data-act="cycle-mode" title="${esc(m.label)}">${icon(m.icon, { style: 'm3', px: compact ? 24 : 26, color: modeCol })}<span class="mv-label" style="font-size:11px;color:rgba(255,255,255,.85)">${esc(m.short)}</span></button></div>
          </div>
          <button type="button" class="m3-unlock-hint ${horizUnlock ? 'm3-unlock-bidir' : ''}" data-act="lockscreen-unlock-swipe" aria-label="${esc(horizUnlock ? L(s, 'Swipe left or right to unlock', '左右滑动解锁') : L(s, 'Swipe up to unlock', '滑动解锁'))}">
            ${horizUnlock
              ? `<span class="m3-unlock-side">${icon('chevronLeft', { px: 16, color: 'rgba(255,255,255,.88)' })}${icon('chevronLeft', { px: 16, color: 'rgba(255,255,255,.58)' })}</span><span class="m3-unlock-bidir-label">${esc(L(s, 'Swipe left or right to unlock', '滑动解锁'))}</span><span class="m3-unlock-side">${icon('chevronRight', { px: 16, color: 'rgba(255,255,255,.58)' })}${icon('chevronRight', { px: 16, color: 'rgba(255,255,255,.88)' })}</span>`
              : `<span class="m3-unlock-chevrons">${icon('chevronUp', { px: 16, color: 'rgba(255,255,255,.58)' })}${icon('chevronUp', { px: 16, color: 'rgba(255,255,255,.73)' })}${icon('chevronUp', { px: 16, color: 'rgba(255,255,255,.88)' })}</span><span>${esc(L(s, 'Swipe up to unlock', '滑动解锁'))}</span>`}
          </button>
          <div style="height:${compact ? 2 : 6}px"></div>
        </div>
      </div>
      ${s.navStyle === '3btn' && s.lockRevealed ? `<div style="position:absolute;bottom:0;left:0;right:0;z-index:15">${navBar(s)}</div>` : ''}
    </div>`;
  }

  // Shared Android single-line karaoke floating lyric bar (matches FloatingLyricsOverlay.kt real look).
  function buildAndroidFloatOverlayHtml(s) {
    const tr = Store.currentTrack();
    const doc = Store.currentLyricsDoc();
    const idx = Math.max(0, D.activeLyricIndex(doc, s.position, tr ? tr.lyricsOffsetMs || 0 : 0));
    const line = doc.lines[idx] ? D.splitTranslation(doc.lines[idx]).main : (tr ? tr.title : L(s, 'Lilt', 'Lilt'));
    const prog = doc.empty || idx < 0 ? 0.45 : Math.max(0.08, D.lyricProgress(doc, idx, s.position, tr ? tr.lyricsOffsetMs || 0 : 0));
    const fs = s.floatingFontSize ? Math.min(s.floatingFontSize, 24) : 21;
    const lockSvg = `<svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>`;
    const closeSvg = `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="m6 6 12 12M18 6 6 18"/></svg>`;
    const dotsSvg = `<svg width="10" height="18" viewBox="0 0 10 18" fill="currentColor" opacity=".65" style="flex:none"><circle cx="2.5" cy="3" r="1.2"/><circle cx="7.5" cy="3" r="1.2"/><circle cx="2.5" cy="9" r="1.2"/><circle cx="7.5" cy="9" r="1.2"/><circle cx="2.5" cy="15" r="1.2"/><circle cx="7.5" cy="15" r="1.2"/></svg>`;
    const lineStyle = `font-size:${fs}px;font-weight:700;line-height:1.3;text-align:center;background:linear-gradient(90deg, ${s.floatingPlayedColor} 0%, ${s.floatingPlayedColor} ${(prog * 100).toFixed(1)}%, ${s.floatingUnplayedColor} ${(prog * 100).toFixed(1)}%, ${s.floatingUnplayedColor} 100%);-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;`;
    const outlineCss = s.floatingLyricsLocked ? 'filter:drop-shadow(1px 1px 0 #080706) drop-shadow(-1px 1px 0 #080706) drop-shadow(1px -1px 0 #080706) drop-shadow(-1px -1px 0 #080706) drop-shadow(0 2px 4px rgba(0,0,0,.55));' : '';
    return `<div class="float-lyric-overlay ${s.floatingLyricsLocked ? 'locked' : 'unlocked'}" style="top:38%">
      ${!s.floatingLyricsLocked ? `<span style="display:flex;color:rgba(255,255,255,.85);flex:none">${dotsSvg}</span>` : ''}
      <div class="fo-line1" style="${lineStyle}${outlineCss}">${esc(line)}</div>
      ${!s.floatingLyricsLocked ? `<div class="fo-btns" style="display:flex;gap:6px;flex:none;margin-left:2px">
          <button type="button" data-act="float-lock-toggle" title="锁定位置与控件" style="background:none;color:rgba(255,255,255,.9);padding:3px;display:flex">${lockSvg}</button>
          <button type="button" data-act="float-close-overlay" title="关闭悬浮歌词" style="background:none;color:rgba(255,255,255,.9);padding:3px;display:flex">${closeSvg}</button>
        </div>` : ''}
    </div>`;
  }

  function floatingLyricsSceneHtml(s) {
    return launcherHtml(s, { overlayHtml: buildAndroidFloatOverlayHtml(s) });
  }

  function notificationSceneHtml(s) {
    const tr = Store.currentTrack();
    return `<div style="position:relative;width:100%;height:100%;background:#000;overflow:hidden">
      ${launcherHtml(s)}
      <div class="android-shade" style="top:0">
        <div class="shade-status"><span>3:59 <span style="margin-left:10px;font-weight:400">Thu, Dec 24</span></span><span style="display:flex;align-items:center;gap:8px;font-size:13px">▲ 100%</span></div>
        <div class="shade-qs">
          <div class="shade-tile"><span>🌐 Internet</span><span>›</span></div>
          <div class="shade-tile on"><span>ᛒ Bluetooth</span><span>›</span></div>
          <div class="shade-tile"><span>🔦 Flashlight</span></div>
          <div class="shade-tile"><span>⊖ Do Not Disturb</span></div>
        </div>
        <div class="shade-media-card">
          <div class="shade-mc-top">
            <span style="width:34px;height:34px;border-radius:50%;border:2.5px solid #DCE1FF;display:flex;align-items:center;justify-content:center">${icon('play', { style: 'm3', px: 16, filled: true, color: '#DCE1FF' })}</span>
            <span class="shade-mc-chip">${icon('speaker', { px: 13 })}<span style="margin-left:4px">This phone</span></span>
          </div>
          <div class="shade-mc-mid">
            <div style="min-width:0"><div class="shade-mc-title ellip">${esc(tr ? tr.title : 'Lilt')}</div><div class="shade-mc-artist">${esc(tr ? tr.artist : '')}</div></div>
            <button type="button" class="shade-mc-playbox" data-act="toggle-play" aria-label="Play/Pause">${icon(s.playing ? 'pause' : 'play', { style: 'm3', px: 32, filled: true })}</button>
          </div>
          <div class="shade-mc-bottom">
            <button type="button" data-act="prev-track" style="color:#fff;background:none;padding:4px" aria-label="Previous">${icon('prev', { style: 'm3', px: 24, color: '#fff' })}</button>
            <div class="shade-mc-scrub"></div>
            <button type="button" data-act="next-track" style="color:#fff;background:none;padding:4px" aria-label="Next">${icon('next', { style: 'm3', px: 24, color: '#fff' })}</button>
            <button type="button" data-act="toggle-favorite-current" style="background:none;padding:4px" aria-label="Favorite">${icon('heart', { style: 'm3', px: 24, color: '#fff', filled: !!(tr && tr.favorite) })}</button>
            <button type="button" data-act="toggle-floating-lyrics" style="background:none;padding:4px;color:${s.floatingLyrics ? '#EAA574' : '#fff'};font-weight:700;font-size:20px" title="悬浮歌词">词</button>
          </div>
        </div>
        <div class="shade-silent-group">
          <div class="shade-silent-label">Silent</div>
          <div class="shade-silent-card">
            <div style="display:flex;align-items:center;gap:8px;font-weight:500;color:#444;margin-bottom:6px"><span style="width:20px;height:20px;border-radius:50%;background:#445;background:#556;border-radius:50%;display:inline-block"></span><span style="flex:1">Android System</span><span style="font-size:12px">2 ▾</span></div>
            <div style="margin-left:28px;line-height:1.5;color:#333">AT Translated Set 2 keyboard configured<br>Serial console enabled · Performance</div>
          </div>
        </div>
        <button type="button" data-act="navigate" data-route="home" style="margin:12px auto 0;display:block;color:#DCE1FF;font-size:12px;padding:6px 14px;border:1px solid rgba(255,255,255,.2);border-radius:999px;background:transparent">${esc(L(s, '收起通知栏返回 Lilt', '返回 Lilt'))}</button>
      </div>
    </div>`;
  }

  function widgetSceneHtml(s) {
    const tr = Store.currentTrack();
    const pct = tr ? (s.position / tr.duration * 100).toFixed(1) : 0;
    return launcherHtml(s, {
      overlayHtml: `<div class="lilt-widget" style="--accent:${D.ANDROID_ACCENTS.find((a) => a.id === s.accent)?.color || '#EAA574'}">
        <div data-act="open-player-from-widget" style="cursor:pointer;flex:none">${U.coverHtml(tr || { androidAlbumId: 1 }, { size: 56, radius: 12, mode: 'android', noteSize: 28 })}</div>
        <div style="flex:1;min-width:0;margin:0 8px 0 12px">
          <div class="w-title">${esc(tr ? tr.title : L(s, 'Lilt', 'Lilt'))}</div>
          <div class="w-artist">${esc(tr ? tr.artist : L(s, 'Open Lilt to play', '打开 Lilt 播放'))}</div>
          <div class="w-prog-row"><div class="w-prog"><i class="js-progress-fill" style="width:${pct}%"></i></div><span class="w-time js-pos-text">${fmtDur(s.position)}</span></div>
        </div>
        <div class="w-btns">
          <button type="button" class="w-btn" style="width:34px;height:38px" data-act="prev-track" aria-label="上一首">${icon('prev', { style: 'm3', px: 19 })}</button>
          <button type="button" class="w-btn" style="width:38px;height:38px" data-act="toggle-play" aria-label="播放/暂停">${icon(s.playing ? 'pause' : 'play', { style: 'm3', px: 24, filled: true })}</button>
          <button type="button" class="w-btn" style="width:34px;height:38px" data-act="next-track" aria-label="下一首">${icon('next', { style: 'm3', px: 19 })}</button>
        </div>
      </div>`,
    });
  }

  // ---- Main render entry ----
  function renderMobileBaseline(s) {
    if (s.route === 'lockscreen') return lockScreenHtml(s);
    if (s.route === 'floating-lyrics') return `<div style="position:relative;width:100%;height:100%;overflow:hidden">${launcherHtml(s, { overlayHtml: floatingOverlayInner(s) })}<div style="position:absolute;bottom:178px;top:auto;left:0;right:0;display:flex;justify-content:center;z-index:96;pointer-events:none"><div style="pointer-events:auto;display:flex;gap:6px;background:rgba(12,12,14,.9);border:1px solid rgba(255,255,255,.12);border-radius:999px;padding:4px">${s.floatingLyricsLocked ? `<button type="button" data-act="float-lock-toggle" style="color:#fff;font-size:11px;padding:4px 10px;background:none">解锁悬浮歌词（预览）</button>` : `<button type="button" data-act="float-lock-toggle" style="color:#fff;font-size:11px;padding:4px 10px;background:none">锁定悬浮歌词（预览）</button>`}<button type="button" data-act="back" style="color:var(--accent);font-size:11px;padding:4px 10px;background:none">返回 Lilt</button></div></div></div>`;
    if (s.route === 'notification') return notificationSceneHtml(s);
    if (s.route === 'widget') return widgetSceneHtml(s);
    if (s.route === 'permission-request') return permissionScreenHtml(s, false);
    if (s.route === 'permission-denied') return permissionScreenHtml(s, true);
    if (s.perm !== 'granted') return permissionScreenHtml(s, s.perm === 'denied');

    if (s.exitToLauncher) {
      return launcherHtml(s, {
        overlayHtml: `<div class="m3-exit-toast"><span>Lilt 已退到后台（模拟系统桌面）</span><button type="button" data-act="reopen-lilt-from-launcher">重新打开</button></div>`,
      });
    }

    let content = '';
    switch (s.route) {
      case 'home': content = homeScreenHtml(s); break;
      case 'player': content = playerScreenHtml(s); break;
      case 'lyrics-view': content = lyricsViewerHtml(s); break;
      case 'lyrics-edit': content = lyricsEditorHtml(s); break;
      case 'tags': content = tagEditorHtml(s); break;
      case 'queues': content = queuesScreenHtml(s); break;
      case 'queue-detail': content = queueDetailHtml(s); break;
      case 'playlist-detail': content = playlistDetailHtml(s); break;
      case 'album-detail': content = albumDetailHtml(s); break;
      case 'artist-detail': content = artistDetailHtml(s); break;
      case 'settings': content = settingsHtml(s); break;
      case 'missing': content = missingScreenHtml(s); break;
      case 'duplicates': content = duplicatesScreenHtml(s); break;
      case 'equalizer': content = equalizerScreenHtml(s); break;
      case 'rules': content = rulesScreenHtml(s); break;
      case 'about': content = aboutScreenHtml(s); break;
      case 'search': content = searchHtml(s); break;
      case 'quark-finder': content = quarkFinderHtml(s); break;
      // Canonical desktop/companion routes requested while on mobile -> show a helpful mapped screen.
      case 'mini-player': s.route = 'player'; content = playerScreenHtml(s); break;
      default: content = homeScreenHtml(s);
    }

    const immersive = s.route === 'player' || s.route === 'lyrics-view';
    const lightPack = s.pack === 'genshin' || s.pack === 'soft';
    return `<div class="m3-b ${immersive ? 'immersive' : ''} ${(s.theme === 'light' || (s.pack !== 'classic' && lightPack)) ? 'is-light' : ''}" data-nav="${esc(s.navStyle)}" data-route="${esc(s.route)}">
      ${immersive ? `<div style="position:absolute;top:0;left:0;right:0;height:var(--status-h);z-index:25;color:${lightPack ? '#3C3630' : '#F8F3EA'}"><div style="height:100%;display:flex;align-items:center;justify-content:space-between;padding:0 22px 0 30px;font-size:14px;font-weight:500"><span>3:41</span><span style="display:flex;gap:6px;align-items:center;font-size:11px">▲▂▄ █ 86</span></div></div>` : `<div class="m3-statusbar-wrap" style="background:var(--bg);flex:none;position:relative;z-index:5">${statusBar(s)}</div>`}
      ${content}
    </div>`;
  }

  function statusBarOverlayInner(s) {
    return `<div style="height:100%;display:flex;align-items:center;justify-content:space-between;padding:0 22px 0 30px;font-size:14px;color:inherit"><span>3:41</span><span>● 100%</span></div>`;
  }

  function floatingOverlayInner(s) {
    return buildAndroidFloatOverlayHtml(s);
  }

  function floatingFloatingNavBtn(s) {
    return '';
  }

  // Register renderer
  Store.registerRenderer('baseline', 'android', renderMobileBaseline);

  // Register search renderer for live input without focus loss (keyed by platform:design)
  Store.searchRenderers = Store.searchRenderers || {};
  Store.searchRenderers['android:baseline'] = (s, q) => searchResultsInner(s, q);
  Store.renderSearchResultsFn = Store.renderSearchResultsFn || ((s, q) => searchResultsInner(s, q));

  // ---- Actions specific to Android Baseline ----
  const acts = {
    'row-click-m3': (el, ev, s) => {
      const key = el.dataset.key;
      if (s.selectionMode) {
        if (s.selected.includes(key)) s.selected = s.selected.filter((x) => x !== key); else s.selected.push(key);
        Store.render({ full: true });
        return;
      }
      const list = el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : [key];
      const pos = Number(el.dataset.pos || 0);
      Store.playContext(list, pos, false);
      if (s.route === 'lyrics-view') { /* stay on viewer */ }
    },
    'row-click-pc': (el, ev, s) => {
      if (ev.target.closest('button')) return;
      acts['row-click-m3'](el, ev, s);
    },
    'row-menu': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('song-row', r, { key: el.dataset.key, ctx: el.dataset.ctx || 'library', ctxId: el.dataset.ctxId || '', align: s.platform === 'android' ? 'right' : 'left' });
    },
    'open-sort-menu': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('sort', r, { align: 'right' });
    },
    'm3-quick-section': (el, ev, s) => {
      const sec = el.dataset.sec || 'Home';
      s.homeSectionAndroid = sec;
      if (sec === 'Library') s.libraryTabAndroid = 'songs';
      s.folderPath = sec === 'Folders' ? '' : s.folderPath;
      Store.render({ full: true });
      Store.broadcastState();
    },
    'm3-open-library-tab': (el, ev, s) => {
      s.homeSectionAndroid = 'Library';
      s.libraryTabAndroid = el.dataset.tab || 'songs';
      Store.navigate('home', { recordHistory: true });
      s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = el.dataset.tab || 'songs';
      Store.render({ full: true });
    },
    'm3-go-library': () => {
      const s = Store.S; s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = 'songs';
      Store.navigate('home');
    },
    'm3-lib-chip': (el, ev, s) => {
      s.libraryTabAndroid = el.dataset.val;
      s.selectionMode = false; s.selected = [];
      Store.render({ full: true });
    },
    'm3-batch-fav': (el, ev, s) => {
      const list = s.selected.map((id) => Store.track(id)).filter(Boolean);
      const allFav = list.length > 0 && list.every((t) => t.favorite);
      Store.setFavoriteBatch(s.selected, !allFav);
      s.selected = []; s.selectionMode = false;
      Store.render({ full: true });
    },
    'toggle-album-layout': (el, ev, s) => { s.albumLayoutAndroid = (s.albumLayoutAndroid || 'grid') === 'grid' ? 'list' : 'grid'; Store.render({ full: true }); },
    'open-album': (el, ev, s) => { Store.navigate('album-detail', { detailId: el.dataset.name, albumName: el.dataset.name, artist: el.dataset.artist || '' }); },
    'open-artist': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); Store.navigate('artist-detail', { detailId: el.dataset.name, artistName: el.dataset.name }); },
    'play-album': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const ids = s.tracks.filter((t) => t.album === el.dataset.name).map((t) => t.id);
      Store.playContext(ids, 0, false);
    },
    'play-artist': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const ids = s.tracks.filter((t) => t.artist === el.dataset.name).map((t) => t.id);
      Store.playContext(ids, 0, false);
    },
    'open-playlist-detail': (el, ev, s) => { Store.navigate('playlist-detail', { detailId: Number(el.dataset.id) }); },
    'open-queue-detail': (el, ev, s) => { Store.navigate('queue-detail', { detailId: Number(el.dataset.id) }); },
    'open-queue-sheet': () => { Store.openSheet('queue', {}); },
    'queue-sheet-toggle-edit': (el, ev, s) => {
      if (s.sheet) s.sheet.editing = !s.sheet.editing;
      Store.render({ overlayOnly: true });
    },
    'open-save-queue-prompt': () => {
      const s = Store.S;
      s.sheet = null; s.menu = null;
      s.modal = { kind: 'save-queue', name: L(s, 'Queue', '队列') };
      Store.render({ overlayOnly: true });
    },
    'play-named-queue': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); Store.playNamedQueue(Number(el.dataset.qid || el.dataset.id)); },
    'shuffle-named-queue': (el, ev, s) => { Store.playNamedQueue(Number(el.dataset.qid || el.dataset.id), true); },
    'play-list-ids': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); const ids = (el.dataset.list || '').split(',').filter(Boolean); Store.playContext(ids, 0, false); },
    'shuffle-list-ids': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); const ids = (el.dataset.list || '').split(',').filter(Boolean); Store.playContext(ids, 0, true); },
    'play-folder': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      Store.playContext(Store.tracksInFolder(el.dataset.path || '').map((t) => t.id), 0, false);
    },
    'folder-crumb': (el, ev, s) => { s.folderPath = el.dataset.path || ''; s.selectionMode = false; s.selected = []; Store.render({ full: true }); },
    'play-recent-item': (el, ev, s) => {
      const ids = (el.dataset.list || '').split(',').filter(Boolean);
      const pos = Math.max(0, ids.indexOf(el.dataset.key));
      Store.playContext(ids, pos, false);
    },
    'bookmark-seek-song': (el, ev, s) => {
      if (ev.target.closest('button')) return;
      const id = el.dataset.key;
      Store.playTrack(id, [id], { resumeSec: Number(el.dataset.pos || 0) });
    },
    'player-overflow-menu': (el, ev, s) => {
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('player-overflow', r, { align: 'right' });
    },
    'playlist-overflow': (el, ev, s) => {
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('playlist-overflow', r, { id: el.dataset.id, align: 'right' });
    },
    'queue-overflow': (el, ev, s) => {
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('queue-overflow', r, { id: el.dataset.id, align: 'right' });
    },
    'queue-card-more': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      Store.openMenu('queue-card', r, { id: el.dataset.id, align: 'right' });
    },
    'playlist-add-songs-open': (el, ev, s) => {
      const pid = Number(el.dataset.pid || el.dataset.id || s.navParams.detailId);
      s.menu = null;
      s.modal = { kind: 'add-songs-to-playlist', playlistId: pid, query: '', selected: [] };
      Store.render({ overlayOnly: true });
    },
    'open-add-songs': (el, ev, s) => {
      const pid = Number(el.dataset.pid || el.dataset.id || s.navParams.detailId);
      if (s.design === 'r1' && s.platform === 'android') Store.openSheet('add-songs', { playlistId: pid, query: '', selected: [] });
      else { s.modal = { kind: 'add-songs-to-playlist', playlistId: pid, query: '', selected: [] }; Store.render({ overlayOnly: true }); }
    },
    'settings-cat': (el, ev, s) => { s.settingsCategoryAndroid = el.dataset.val; Store.render({ full: true }); },
    'set-prev-always': (el, ev, s) => { s.previousAlways = el.dataset.val === '1' || el.dataset.val === true; Store.render({ full: true }); },
    'set-min-play-pct': (el, ev, s) => { s.minPlayPercent = Number(el.dataset.val); Store.render({ full: true }); },
    'set-queue-conflict': (el, ev, s) => { s.queueConflict = el.dataset.val; Store.render({ full: true }); },
    'fade-slider': (el, ev, s) => {
      const key = el.dataset.key, val = Number(el.value);
      s[key] = val;
      el.style.setProperty('--fill', `${(val / 4000) * 100}%`);
      document.querySelectorAll(`.js-setting-val-${key}`).forEach((n) => { n.textContent = val <= 0 ? L(s, 'Off', '关闭') : (val / 1000).toFixed(1) + ' s'; });
    },
    'clear-wallpaper': (el, ev, s) => { s.customWallpaper = ''; s.pack = 'classic'; Store.render({ full: true }); },
    'clear-search-input': (el, ev, s) => {
      s.searchQuery = '';
      const inp = document.getElementById('android-search-input');
      if (inp) { inp.value = ''; inp.focus(); }
      updateSearchOnlyB(s, '');
    },
    'clear-search-history': (el, ev, s) => { s.searchHistory = []; updateSearchOnlyB(s, s.searchQuery || ''); },
    'pick-search-history': (el, ev, s) => {
      s.searchQuery = el.dataset.q || '';
      const inp = document.getElementById('android-search-input');
      if (inp) { inp.value = s.searchQuery; inp.focus(); }
      s.searchGroup = 'all';
      updateSearchOnlyB(s, s.searchQuery);
    },
    'search-group-chip': (el, ev, s) => { s.searchGroup = el.dataset.val || 'all'; updateSearchOnlyB(s, s.searchQuery || ''); },
    'open-folder-from-search': (el, ev, s) => { s.folderPath = el.dataset.path || ''; Store.navigate('folders'); },
    'scroll-top': (el) => {
      const sc = el.closest('.m3-body')?.querySelector('.m3-scroll') || document.querySelector('.m3-scroll');
      if (sc) sc.scrollTo({ top: 0, behavior: Store.S.reduceMotion ? 'auto' : 'smooth' });
    },
    'import-m3u-demo': () => Store.toast(L(Store.S, 'M3U import simulated locally', '已模拟导入 M3U（本地演示）')),
    'rescan-demo': () => {
      const s = Store.S;
      if (s.perm !== 'granted') { s.perm = 'prompt'; Store.render({ full: true }); return; }
      s.scanState = 'scanning'; s.scanSeen = 0;
      Store.render({ full: true });
      setTimeout(() => { if (!Store.S) return; Store.S.scanSeen = 31; if (Store.S.scanState === 'scanning') Store.render({ full: true }); }, 450);
      setTimeout(() => { if (!Store.S) return; Store.S.scanState = 'done'; Store.S.scanSeen = Store.S.tracks.length; Store.render({ full: true }); Store.toast(L(Store.S, 'Scan complete', '扫描完成')); }, 1100);
    },
    'toggle-folder-rule': (el, ev, s) => {
      const p = el.dataset.path, k = el.dataset.kind;
      const arr = k === 'exclude' ? s.excluded : s.included;
      if (arr.includes(p)) s[k === 'exclude' ? 'excluded' : 'included'] = arr.filter((x) => x !== p);
      else arr.push(p);
      Store.render({ full: true });
    },
    'open-relink-missing': (el, ev, s) => { Store.openModal('relink-missing', { missingId: el.dataset.mid }); },
    'lyrics-retry-fetch': (el, ev, s) => {
      const tr = Store.track(el.dataset.key || s.currentId);
      if (!tr) return;
      // Offline-safe local retry: uses fixture lyrics if available, otherwise deterministic local not_found state.
      const orig = (window.LILT_FIXTURE.tracks || []).find((x) => x.id === tr.id);
      if (orig && orig.lyrics) { tr.lyrics = orig.lyrics; tr.fetchStatus = 'idle'; Store.toast(L(s, 'Lyrics loaded from local cache', '已从本地缓存载入歌词')); }
      else { tr.fetchStatus = 'not_found'; Store.toast(L(s, 'Offline prototype: no network lookup performed', '离线原型：未发起网络搜索')); }
      Store.render({ full: true });
    },
    'open-color-picker': (el, ev, s) => {
      s.lyricsColorTarget = el.dataset.target || 'played';
      const col = s.lyricsColorTarget === 'played' ? s.floatingPlayedColor : s.floatingUnplayedColor;
      Store.openModal('color-picker', { target: s.lyricsColorTarget, colorHex: col });
    },
    'reset-float-color': (el, ev, s) => {
      if (el.dataset.which === 'played') { s.floatingPlayedColor = '#7CFC00'; s.floatingPlayedCustom = false; }
      else { s.floatingUnplayedColor = '#87CEEB'; s.floatingUnplayedCustom = false; }
      Store.render({ full: true });
    },
    'open-widget-scene': () => { Store.navigate('widget'); },
    'check-updates-demo': (el, ev, s) => {
      s.updateState = 'checking'; Store.render({ full: true });
      setTimeout(() => { if (!Store.S) return; Store.S.updateState = 'latest'; Store.render({ full: true }); }, 1200);
    },
    'request-audio-permission': (el, ev, s) => { s.sysPermDialog = true; Store.render({ full: true }); },
    'sys-perm-allow': (el, ev, s) => { s.sysPermDialog = false; s.perm = 'granted'; if (s.route === 'permission-request' || s.route === 'permission-denied') s.route = 'home'; Store.render({ full: true }); },
    'sys-perm-deny': (el, ev, s) => { s.sysPermDialog = false; s.perm = 'denied'; if (s.route === 'permission-request') s.route = 'permission-denied'; Store.render({ full: true }); },
    'open-app-settings-mock': (el, ev, s) => { s.sysAppSettingsMock = true; Store.render({ full: true }); },
    'close-sys-app-settings': (el, ev, s) => { s.sysAppSettingsMock = false; Store.render({ full: true }); },
    'toggle-perm-in-settings': (el, ev, s) => { s.perm = s.perm === 'granted' ? 'denied' : 'granted'; Store.render({ full: true }); },
    'reopen-lilt-from-launcher': (el, ev, s) => { s.exitToLauncher = false; s.route = 'home'; s.homeSectionAndroid = 'Home'; Store.render({ full: true }); },
    'android-home-press': (el, ev, s) => {
      if (s.route === 'player' || s.route === 'lyrics-view' || s.route === 'lyrics-edit') { Store.back(); return; }
      s.exitToLauncher = true; s.modal = null; s.sheet = null; s.menu = null; Store.render({ full: true });
    },
    'android-recents-press': () => { Store.toast(L(Store.S, 'Recent apps (simulated)', '最近任务（模拟）')); },
    'lockscreen-unlock-swipe': (el, ev, s) => { s.lockRevealed = true; Store.render({ full: true }); },
    'relock-lilt-surface': (el, ev, s) => { s.lockRevealed = false; s.kgUnlockedDemo = false; Store.render({ full: true }); },
    'keyguard-pin-tap': (el, ev, s) => {
      const d = String(el.dataset.digit != null ? el.dataset.digit : '1');
      s.kgPinDraft = ((s.kgPinDraft || '') + d).slice(0, 4);
      if (s.kgPinDraft.length >= 4) { s.kgPinDraft = ''; s.kgUnlockedDemo = true; }
      Store.render({ full: true });
    },
    'keyguard-pin-clear': (el, ev, s) => { s.kgPinDraft = ''; Store.render({ full: true }); },
    'keyguard-pin-demo': (el, ev, s) => {
      s.kgPinDraft = ''; s.kgUnlockedDemo = true;
      Store.render({ full: true });
    },
    'float-lock-toggle': (el, ev, s) => { s.floatingLyricsLocked = !s.floatingLyricsLocked; Store.render({ full: true }); },
    'float-close-overlay': (el, ev, s) => { s.floatingLyrics = false; if (s.route === 'floating-lyrics') s.route = 'home'; Store.render({ full: true }); },
    'open-player-from-widget': () => { Store.navigate('player', {}, { recordHistory: false }); },
    'quark-finder-kw': (el, ev, s) => { s.quarkKeyword = el.value; },
    'quark-clear-kw': (el, ev, s) => { s.quarkKeyword = ''; Store.render({ full: true }); },
    'quark-mock-search': (el, ev, s) => {
      const inp = document.getElementById('quark-finder-kw-input');
      s.quarkKeyword = inp ? inp.value : (s.quarkKeyword || '晚风');
      if (!s.quarkKeyword.trim()) s.quarkKeyword = '晚风';
      Store.render({ full: true });
    },
    'toggle-quark-web': (el, ev, s) => { s.quarkWebCollapsed = !s.quarkWebCollapsed; Store.render({ full: true }); },
    'quark-web-reload': () => Store.toast(L(Store.S, 'Offline prototype: WebView reload skipped', '离线原型：已跳过网页刷新')),
    'quark-fill-sample': (el, ev, s) => {
      // Construct a real base64 JSON sample encoding a pan.quark.cn share URL to prove pure local decoding works.
      const sampleJson = JSON.stringify({ url: 'https://pan.quark.cn/s/abc123DEF', pwd: 'x7k2' });
      const b64 = btoa(unescape(encodeURIComponent(sampleJson)));
      s.quarkInput = 'https://www.gequbao.com/dp/' + b64;
      if (s.modal && s.modal.kind === 'quark-link') { s.modal.input = s.quarkInput; Store.render({ overlayOnly: true }); }
      else Store.render({ full: true });
    },
    'quark-pick-suggestion': (el, ev, s) => {
      const t = Store.track(el.dataset.key);
      const idHex = Math.abs(D.javaHash(t ? t.title + t.artist : 'x')).toString(36).slice(0, 7).padEnd(7, 'A');
      s.quarkSelectedMock = { url: `https://pan.quark.cn/s/${idHex}abc`, pwd: Math.abs(D.javaHash('pwd' + idHex)).toString(36).slice(0, 4) };
      Store.render({ full: true });
    },
    'lyrics-offset-draft-step': (el, ev, s) => {
      const tr = Store.track(el.dataset.key || s.currentId);
      if (!tr) return;
      const base = tr.lyricsOffsetDraft != null ? tr.lyricsOffsetDraft : (tr.lyricsOffsetMs || 0);
      tr.lyricsOffsetDraft = base + Number(el.dataset.val || 0);
      Store.render({ full: true });
    },
    'lyrics-offset-draft-reset': (el, ev, s) => { const tr = Store.track(el.dataset.key || s.currentId); if (tr) tr.lyricsOffsetDraft = 0; Store.render({ full: true }); },
    'lrc-offset-draft': (el, ev, s) => {
      const tr = Store.track(el.dataset.key || s.currentId);
      if (!tr) return;
      tr.lyricsOffsetDraft = Number(el.value);
      el.style.setProperty('--fill', `${((tr.lyricsOffsetDraft + 1000) / 2000) * 100}%`);
      document.querySelectorAll('.js-offset-label').forEach((n) => n.textContent = `${tr.lyricsOffsetDraft > 0 ? '+' : ''}${tr.lyricsOffsetDraft} ms`);
    },
    'save-lyrics-route-android': (el, ev, s) => {
      const key = s.navParams.key || el.dataset.key || s.currentId;
      const tr = Store.track(key);
      const ta = document.getElementById('lyrics-editor-textarea');
      if (tr) {
        tr.lyrics = ta ? ta.value : (tr.lyricsDraft != null ? tr.lyricsDraft : tr.lyrics);
        if (tr.lyricsOffsetDraft != null) { tr.lyricsOffsetMs = tr.lyricsOffsetDraft; delete tr.lyricsOffsetDraft; }
        tr.lyricsSource = 'local'; tr.lyricsProvider = ''; delete tr.lyricsDraft;
        Store.toast(L(s, 'Lyrics saved', '歌词已保存'));
      }
      Store.back();
    },
  };

  // Wrap existing PC-oriented core actions only for Android where appropriate
  Store.registerActions(acts, 'android:baseline');
  // Cross-design Android shared helpers (R1 inherits common row/menu helpers unless overridden).
  Store.registerActions({
    'row-click-m3': acts['row-click-m3'],
    'row-menu': acts['row-menu'],
    'open-sort-menu': acts['open-sort-menu'],
    'play-list-ids': acts['play-list-ids'],
    'shuffle-list-ids': acts['shuffle-list-ids'],
    'play-named-queue': acts['play-named-queue'],
    'shuffle-named-queue': acts['shuffle-named-queue'],
    'open-playlist-detail': acts['open-playlist-detail'],
    'open-queue-detail': acts['open-queue-detail'],
    'open-album': acts['open-album'],
    'open-artist': acts['open-artist'],
    'search-group-chip': acts['search-group-chip'],
    'pick-search-history': acts['pick-search-history'],
    'clear-search-history': acts['clear-search-history'],
    'clear-search-input': acts['clear-search-input'],
    'toggle-album-layout': acts['toggle-album-layout'],
    'm3-lib-chip': acts['m3-lib-chip'],
    'm3-go-library': acts['m3-go-library'],
    'folder-crumb': acts['folder-crumb'],
    'open-relink-missing': acts['open-relink-missing'],
    'lyrics-retry-fetch': acts['lyrics-retry-fetch'],
    'toggle-folder-rule': acts['toggle-folder-rule'],
    'open-widget-scene': acts['open-widget-scene'],
    'check-updates-demo': acts['check-updates-demo'],
    'set-prev-always': acts['set-prev-always'],
    'set-min-play-pct': acts['set-min-play-pct'],
    'set-queue-conflict': acts['set-queue-conflict'],
    'fade-slider': acts['fade-slider'],
    'clear-wallpaper': acts['clear-wallpaper'],
    'open-color-picker': acts['open-color-picker'],
    'reset-float-color': acts['reset-float-color'],
    'quark-finder-kw': acts['quark-finder-kw'],
    'quark-clear-kw': acts['quark-clear-kw'],
    'quark-mock-search': acts['quark-mock-search'],
    'quark-web-reload': acts['quark-web-reload'],
    'quark-fill-sample': acts['quark-fill-sample'],
    'quark-pick-suggestion': acts['quark-pick-suggestion'],
    'lockscreen-unlock-swipe': acts['lockscreen-unlock-swipe'],
    'relock-lilt-surface': acts['relock-lilt-surface'],
    'keyguard-pin-tap': acts['keyguard-pin-tap'],
    'keyguard-pin-clear': acts['keyguard-pin-clear'],
    'keyguard-pin-demo': acts['keyguard-pin-demo'],
    'float-lock-toggle': acts['float-lock-toggle'],
    'float-close-overlay': acts['float-close-overlay'],
    'open-player-from-widget': acts['open-player-from-widget'],
    'android-home-press': acts['android-home-press'],
    'android-recents-press': acts['android-recents-press'],
    'reopen-lilt-from-launcher': acts['reopen-lilt-from-launcher'],
  }, 'android');

  // Android-specific menu items and modal action overrides via Store hooks (dialogs.js uses these).
  Store.androidBaselineHelpers = { choicePill, m3IconBtn, appBar, offsetControlsHtml, androidCoverColors, immersiveBackdropStyle, statusBar };
  Store._m3bScreens = {
    tagEditorHtml, missingScreenHtml, duplicatesScreenHtml, rulesScreenHtml, quarkFinderHtml, lyricsEditorHtml,
    launcherHtml, seekBarM3, selBarM3, emptyLibraryGuideHtml, songRowM3: U.songRowM3, computeDuplicateGroups,
  };
  Store._androidSearchInnerBaseline = searchResultsInner;

  function updateSearchOnlyB(s, q) {
    const slot = document.querySelector('.js-search-results-slot');
    if (slot) {
      slot.innerHTML = searchResultsInner(s, q);
      Store.syncPlaybackDom(true);
    }
  }
})();
