/* Lilt UI Lab — shared pure HTML component builders (UI-only, no network). */
(function () {
  'use strict';
  const D = window.LiltData;
  const { esc, fmtDur, rgba, mix } = D;
  const icon = (name, opts) => window.LiltIcons.icon(name, opts);

  const t = (lang, en, zh) => (lang === 'zh' ? zh : en);

  function dataAttrs(attrs) {
    if (!attrs) return '';
    return Object.entries(attrs).map(([k, v]) => {
      if (v == null || v === false) return '';
      return ` data-${k}="${esc(v)}"`;
    }).join('');
  }

  function btn(o = {}) {
    const kind = o.kind || 'ghost';
    const cls = `btn btn-${kind}${o.sm ? ' btn-sm' : ''}${o.cls ? ' ' + o.cls : ''}`;
    const ic = o.icon ? icon(o.icon) : '';
    const label = o.label != null ? `<span>${esc(o.label)}</span>` : '';
    const dis = o.disabled ? ' disabled' : '';
    const title = o.title || o.label || '';
    return `<button type="button" class="${cls}" data-act="${esc(o.act || '')}"${dataAttrs(o.data)}${dis} title="${esc(title)}"${o.aria ? ` aria-label="${esc(o.aria)}"` : ''}>${ic}${label}</button>`;
  }

  function iconBtn(o = {}) {
    const cls = ['icon-btn', o.cls || '', o.active ? 'active' : '', o.fav ? 'fav' : ''].filter(Boolean).join(' ');
    const style = [
      o.size ? `width:${o.size}px;height:${o.size}px;` : '',
      o.iconSize ? `font-size:${o.iconSize}px;` : '',
      o.color ? `color:${o.color};` : '',
    ].join('');
    const label = o.title || o.label || o.icon || '';
    const inner = o.iconHtml || icon(o.icon, { filled: o.filled, style: o.iconStyle });
    return `<button type="button" class="${cls}"${style ? ` style="${style}"` : ''} data-act="${esc(o.act || '')}"${dataAttrs(o.data)} aria-label="${esc(label)}" title="${esc(label)}"${o.disabled ? ' disabled' : ''}${o.pressed != null ? ` aria-pressed="${o.pressed}"` : ''}>${inner}</button>`;
  }

  function chip(o = {}) {
    const cls = `chip${o.selected ? ' selected' : ''}${o.cls ? ' ' + o.cls : ''}`;
    const ic = o.icon ? icon(o.icon) : '';
    const dot = o.dot ? `<span class="chip-dot" style="background:${esc(o.dot)}"></span>` : '';
    return `<button type="button" class="${cls}" data-act="${esc(o.act || '')}"${dataAttrs(o.data)} aria-selected="${o.selected ? 'true' : 'false'}">${dot}${ic}<span>${esc(o.label)}</span>${o.badge != null ? `<span class="chip-count">${esc(o.badge)}</span>` : ''}</button>`;
  }

  function seg(options, current, act, extraData = {}, cls = '') {
    return `<div class="seg ${cls}" role="group">${options.map((op) => {
      const val = typeof op === 'object' ? op.value : op;
      const label = typeof op === 'object' ? op.label : op;
      const sel = val === current;
      return `<button type="button" class="${sel ? 'selected' : ''}" data-act="${esc(act)}" data-val="${esc(val)}"${dataAttrs(extraData)} aria-pressed="${sel}">${esc(label)}</button>`;
    }).join('')}</div>`;
  }

  function switchHtml(on, act, data = {}, label = '') {
    return `<button type="button" role="switch" aria-checked="${on ? 'true' : 'false'}" class="switch${on ? ' on' : ''}" data-act="${esc(act)}"${dataAttrs(data)} aria-label="${esc(label || 'switch')}"></button>`;
  }

  function rangeHtml(o = {}) {
    const min = o.min != null ? o.min : 0, max = o.max != null ? o.max : 100, step = o.step != null ? o.step : 1;
    const v = D.clamp(Number(o.value || 0), min, max);
    const pct = max > min ? ((v - min) / (max - min)) * 100 : 0;
    const st = `--fill:${pct.toFixed(2)}%` + (o.color ? `;--range-color:${o.color}` : '');
    return `<input type="range" class="lilt-range ${o.cls || ''}" min="${min}" max="${max}" step="${step}" value="${v}" style="${st}" data-act="${esc(o.act || '')}" data-live="${esc(o.live || o.act || '')}"${dataAttrs(o.data)} aria-label="${esc(o.label || 'slider')}"${o.disabled ? ' disabled' : ''}>`;
  }

  function modeIcon(mode) {
    return (D.modeMeta(mode, 'zh').icon);
  }

  // ---- Covers ----
  function currentThemeInfo() {
    const s = (window.LiltStore && window.LiltStore.S) || {};
    const dark = s.theme !== 'light' && !(s.theme === 'system' && false);
    const aid = s.design === 'r1' ? (s.accent === 'sky' ? 'cobalt' : s.accent) : s.accent;
    let accent = '#EAA574';
    try {
      if (s.design === 'r1' && D.R1_ACCENTS && D.R1_ACCENTS[aid]) accent = D.R1_ACCENTS[aid].accent || D.R1_ACCENTS[aid].main || accent;
      else if (D.PC_ACCENTS) accent = (D.PC_ACCENTS[dark ? 'dark' : 'light'] && D.PC_ACCENTS[dark ? 'dark' : 'light'][aid]) || accent;
    } catch (e) {}
    return { dark, accent };
  }

  // Exact port of base/app/src/widgets.rs draw_cover (pixel-accurate at any size)
  function pcCoverSvg(seed, accent, dark = true, size = 100) {
    if (accent == null) { const ti = currentThemeInfo(); accent = ti.accent; dark = ti.dark; }
    const cp = D.coverPalette(seed, accent, dark);
    const w = size, h = size;
    const dotR = Math.max(w * 0.007, 1).toFixed(2);
    let dots = '';
    for (let i = 0; i < 4; i++) {
      for (let j = 0; j < 3; j++) {
        dots += `<circle cx="${(w * (0.66 + i * 0.055)).toFixed(2)}" cy="${(h * (0.72 + j * 0.055)).toFixed(2)}" r="${dotR}" fill="${cp.ink}" fill-opacity="0.353"/>`;
      }
    }
    const fs = Math.max(9, Math.min(40, w * 0.17)).toFixed(2);
    const ini = D.esc(D.initials(seed));
    return `<svg viewBox="0 0 ${w} ${h}" width="100%" height="100%" style="display:block" aria-hidden="true" focusable="false">
      <rect x="0" y="0" width="${w}" height="${h}" fill="${cp.deep}"/>
      <circle cx="${(w * 0.68).toFixed(2)}" cy="${(h * 0.30).toFixed(2)}" r="${(w * 0.38).toFixed(2)}" fill="${cp.tint}" fill-opacity="0.824"/>
      <circle cx="${(w * 0.77).toFixed(2)}" cy="${(h * 0.24).toFixed(2)}" r="${(w * 0.16).toFixed(2)}" fill="${cp.glow}" fill-opacity="0.588"/>
      <circle cx="${(w * 0.24).toFixed(2)}" cy="${(h * 0.74).toFixed(2)}" r="${(w * 0.27).toFixed(2)}" fill="none" stroke="${cp.ink}" stroke-opacity="0.235" stroke-width="${(w * 0.012).toFixed(2)}"/>
      <line x1="${(w * 0.12).toFixed(2)}" y1="${(h * 0.64).toFixed(2)}" x2="${(w * 0.88).toFixed(2)}" y2="${(h * 0.64).toFixed(2)}" stroke="${cp.ink}" stroke-opacity="0.196" stroke-width="${(w * 0.008).toFixed(2)}"/>
      ${dots}
      <text x="${(w * 0.10).toFixed(2)}" y="${(h - h * 0.13).toFixed(2)}" fill="${cp.ink}" fill-opacity="0.882" font-size="${fs}" font-family="Segoe UI, Georgia, serif" font-weight="500">${ini}</text>
      <rect x="0.5" y="0.5" width="${w - 1}" height="${h - 1}" fill="none" stroke="#FFFFFF" stroke-opacity="0.07" stroke-width="1"/>
    </svg>`;
  }

  // Exact port of Components.kt artBrush: artPalettes[(abs(albumId) % 5)]
  function androidArtColors(albumIdOrSeed) {
    let idx = 0;
    const raw = albumIdOrSeed == null || albumIdOrSeed === '' ? '0' : String(albumIdOrSeed).trim();
    try {
      if (/^-?\d+$/.test(raw)) {
        let b = BigInt(raw);
        if (b < 0n) b = -b;
        idx = Number(b % 5n);
      } else {
        idx = Math.abs(D.javaHash(raw)) % 5;
      }
    } catch (e) {
      idx = Math.abs(D.javaHash(raw || 'Lilt')) % 5;
    }
    if (idx < 0) idx = (idx + 5) % 5;
    return D.ART_PALETTES[idx] || D.ART_PALETTES[0];
  }

  function coverHtml(songOrSeed, o = {}) {
    const mode = o.mode || 'pc';
    const size = o.size || 46;
    const rad = o.radius != null ? o.radius : (mode === 'android' ? 8 : (size * 0.075));
    const cls = `cover ${o.cls || ''}`.trim();
    const st = `width:${size}px;height:${size}px;border-radius:${rad}px;` + (o.shadow ? `box-shadow:${o.shadow};` : '') + (o.style || '');
    let inner = '';
    if (mode === 'android') {
      const albumId = typeof songOrSeed === 'object' && songOrSeed ? (songOrSeed.androidAlbumId || songOrSeed.albumId || songOrSeed.title) : songOrSeed;
      const pair = androidArtColors(albumId);
      const notePx = o.noteSize || 28;
      inner = `<div style="width:100%;height:100%;background:linear-gradient(135deg, ${pair[0]}, ${pair[1]});display:flex;align-items:center;justify-content:center;position:relative;overflow:hidden">
        <span style="color:rgba(255,255,255,0.82);display:flex;align-items:center;justify-content:center">${icon('musicNote', { style: 'm3', px: notePx })}</span>
        ${o.sheen ? `<div style="position:absolute;inset:0;background:linear-gradient(to bottom, rgba(255,255,255,0.08), transparent 35%, rgba(0,0,0,0.18));"></div>` : ''}
      </div>`;
    } else {
      const ti = currentThemeInfo();
      const seed = typeof songOrSeed === 'object' && songOrSeed ? (songOrSeed.coverSeed || songOrSeed.album || songOrSeed.title || 'Lilt') : songOrSeed;
      inner = pcCoverSvg(seed, o.accent || ti.accent, o.dark != null ? o.dark : ti.dark, size);
    }
    const badge = o.playingBadge ? `<span class="cover-eq-badge"><i></i><i></i><i></i></span>` : '';
    return `<div class="${cls}" style="${st}">${inner}${badge}</div>`;
  }

  function emptyState(o = {}) {
    const cls = o.android ? 'empty-state m3-empty' : 'empty-state';
    const ic = icon(o.icon || 'musicNote', o.android ? { style: 'm3' } : {});
    return `<div class="${cls}" style="${o.style || ''}">
      <div class="empty-icon-wrap">${ic}</div>
      <div class="empty-title">${esc(o.title || '')}</div>
      ${o.body ? `<div class="empty-body">${esc(o.body)}</div>` : ''}
      ${o.action ? `<div class="empty-actions">${o.action}</div>` : ''}
    </div>`;
  }

  // ---- PC song table row (common.rs SongTable) ----
  function songRowPC(o) {
    const s = o.song, lang = o.lang || 'zh';
    const isCur = !!o.current, sel = !!o.selected;
    const cls = `pc-srow${isCur ? ' is-current' : ''}${sel ? ' is-selected' : ''}${o.compact ? ' compact' : ''}`;
    const cover = coverHtml(s, { size: 34, radius: 4, mode: 'pc', accent: o.accent });
    const check = sel
      ? `<span class="pc-check on">${icon('check', { iconSize: 10 })}</span>`
      : `<span class="pc-check"></span>`;
    const favDot = `<span class="pc-inline-heart">${s.favorite ? icon('heart', { filled: true }) : ''}</span>`;
    const yearTxt = s.year && String(s.year) !== '0' ? `  ·  ${s.year}` : '';
    const sub = o.subtitle != null ? o.subtitle : `${s.artist}${yearTxt}`;
    const eqBars = isCur ? `<span class="pc-mini-bars"><i></i><i></i><i></i></span>` : '';

    let right = '';
    if (o.selectionMode) {
      right = `<span class="pc-srow-tail"></span>`;
    } else if (o.reorder) {
      right = `<span class="pc-reorder-btns">
        ${iconBtn({ icon: 'chevronUp', size: 24, iconSize: 13, title: t(lang, 'Move up', '上移'), act: 'move-item-up', data: { key: s.id, idx: o.index, kind: o.reorderKind || 'playlist' }, disabled: o.index === 0 })}
        ${iconBtn({ icon: 'chevronDown', size: 24, iconSize: 13, title: t(lang, 'Move down', '下移'), act: 'move-item-down', data: { key: s.id, idx: o.index, kind: o.reorderKind || 'playlist' }, disabled: o.index === (o.totalCount || 1) - 1 })}
      </span>`;
    } else {
      const quick = o.inQueue
        ? iconBtn({ icon: 'close', size: 26, iconSize: 13, title: t(lang, 'Remove from queue', '从队列移除'), act: 'remove-from-queue-item', data: { key: s.id, idx: o.index, qid: o.queueId } })
        : iconBtn({ icon: 'queue', size: 26, iconSize: 14, title: t(lang, 'Add to queue', '加入队列'), act: 'add-to-queue', data: { keys: s.id } });
      const more = iconBtn({ icon: 'more', size: 26, iconSize: 15, title: t(lang, 'More', '更多'), act: 'row-menu', data: { key: s.id, ctx: o.ctx || 'library', ctxId: o.ctxId || '' } });
      right = `<span class="pc-row-actions">${quick}${more}</span>`;
    }

    return `<div class="${cls}" data-row-key="${esc(s.id)}" data-act="row-click-pc" data-key="${esc(s.id)}" data-ctx="${esc(o.ctx || 'library')}" data-ctx-id="${esc(o.ctxId || '')}" data-pos="${o.index || 0}" data-list="${esc(o.listIds || '')}" role="row" aria-selected="${sel}">
      <button type="button" class="pc-check-btn" data-act="toggle-select" data-key="${esc(s.id)}" aria-label="${esc(t(lang, 'Select', '选择'))}">${check}</button>
      <div class="pc-srow-cover">${cover}${eqBars}</div>
      ${favDot}
      <div class="pc-srow-text">
        <div class="pc-srow-title ellip">${esc(s.title)}</div>
        <div class="pc-srow-sub ellip">${esc(sub)}</div>
      </div>
      ${o.showAlbum !== false ? `<div class="pc-srow-album ellip">${esc(s.album)}</div>` : ''}
      ${o.showPlays ? `<div class="pc-srow-plays mono">${s.playCount}</div>` : ''}
      <div class="pc-srow-dur mono">${fmtDur(s.duration)}</div>
      ${right}
    </div>`;
  }

  function pcTableHeader(o = {}) {
    return `<div class="pc-table-head" role="row">
      <span class="pc-th-check"></span><span class="pc-th-cover"></span><span class="pc-th-fav"></span>
      <div class="pc-srow-text">${esc(t(o.lang || 'zh', 'TITLE', '标题'))}</div>
      ${o.showAlbum !== false ? `<div class="pc-srow-album">${esc(t(o.lang || 'zh', 'ALBUM', '专辑'))}</div>` : ''}
      ${o.showPlays ? `<div class="pc-srow-plays">${esc(t(o.lang || 'zh', 'PLAYS', '播放'))}</div>` : ''}
      <div class="pc-srow-dur">${esc(t(o.lang || 'zh', 'TIME', '时长'))}</div>
      <div class="pc-srow-tail"></div>
    </div>`;
  }

  function pcSelectionBar(selectedCount, lang, opts = {}) {
    const none = selectedCount === 0;
    return `<div class="pc-selection-bar">
      <span class="pc-sel-count">${selectedCount} ${esc(t(lang, 'selected', '项已选择'))}</span>
      ${btn({ label: t(lang, 'Play', '播放'), icon: 'play', kind: 'tonal', sm: true, act: 'sel-play', disabled: none })}
      ${iconBtn({ icon: 'playlistPlay', size: 28, title: t(lang, 'Play next', '下一首播放'), act: 'sel-play-next', disabled: none })}
      ${btn({ label: t(lang, 'Queue', '队列'), icon: 'queue', kind: 'ghost', sm: true, act: 'sel-add-queue', disabled: none })}
      ${btn({ label: t(lang, 'Playlist', '歌单'), icon: 'listMusic', kind: 'ghost', sm: true, act: 'open-add-to-playlist-sel', disabled: none })}
      ${btn({ label: t(lang, 'Tags', '标签'), icon: 'tag', kind: 'ghost', sm: true, act: 'open-tag-editor-sel', disabled: none })}
      ${btn({ label: t(lang, 'Favorite', '收藏'), icon: 'heart', kind: 'ghost', sm: true, act: 'sel-favorite', disabled: none })}
      ${opts.allowRemove ? btn({ label: t(lang, 'Remove', '移除'), icon: 'trash', kind: 'ghost', sm: true, act: 'sel-remove-from-container' }) : ''}
      ${opts.allowDelete ? btn({ label: t(lang, 'Delete', '删除'), icon: 'trash', kind: 'ghost', sm: true, act: 'sel-delete' }) : ''}
      <span class="spacer"></span>
      ${btn({ label: t(lang, 'Clear', '清除'), kind: 'text', sm: true, act: 'clear-selection' })}
    </div>`;
  }

  function azRail(letters, active, act = 'az-jump') {
    const list = letters && letters.length ? letters : 'ABCDEFGHIJKLMNOPQRSTUVWXYZ#'.split('');
    return `<div class="az-rail">${list.map((l) => `<button type="button" class="${l === active ? 'active' : ''}" data-act="${act}" data-val="${esc(l)}">${esc(l)}</button>`).join('')}</div>`;
  }

  // ---- Android M3 SongRow (Components.kt exact) ----
  function songRowM3(o) {
    const s = o.song, lang = o.lang || 'zh';
    const isCur = !!o.current, sel = !!o.selected;
    const narrow = !!o.narrow; // screenWidthDp < 400 hides duration
    const cls = `m3-srow${isCur ? ' is-current' : ''}${sel ? ' is-selected' : ''}${o.swipe ? ' has-swipe' : ''}`;
    const cover = coverHtml(s, { size: 46, radius: 8, mode: 'android' });
    let tail = '';
    if (o.selectionMode) {
      tail = `<span class="m3-checkbox ${sel ? 'on' : ''}">${sel ? icon('check') : ''}</span>`;
    } else if (o.reorder) {
      tail = `<div class="m3-reorder">
        ${iconBtn({ icon: 'chevronUp', size: 40, title: t(lang, 'Move up', '上移'), act: 'move-item-up', data: { key: s.id, idx: o.index, kind: o.reorderKind || 'playlist' }, disabled: o.index === 0 })}
        ${iconBtn({ icon: 'chevronDown', size: 40, title: t(lang, 'Move down', '下移'), act: 'move-item-down', data: { key: s.id, idx: o.index, kind: o.reorderKind || 'playlist' }, disabled: o.index === (o.totalCount || 1) - 1 })}
      </div>`;
    } else {
      const favIcon = icon('heartOutline', { style: 'm3' });
      const favInner = s.favorite
        ? `<svg class="ico" viewBox="0 0 24 24" style="width:24px;height:24px" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z" fill="currentColor"/></svg>`
        : `<svg class="ico" viewBox="0 0 24 24" style="width:24px;height:24px" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z" fill="none" stroke="currentColor" stroke-width="1.8"/></svg>`;
      const heartBtn = `<button type="button" class="m3-icon-btn m3-fav-btn ${s.favorite ? 'is-fav' : ''}" style="width:48px;height:48px;color:${s.favorite ? D.FAV_RED : 'var(--muted)'}" data-act="toggle-favorite" data-key="${esc(s.id)}" aria-label="${esc(s.favorite ? t(lang, 'Remove favorite', '取消收藏') : t(lang, 'Favorite', '收藏'))}" title="${esc(s.favorite ? t(lang, 'Remove favorite', '取消收藏') : t(lang, 'Favorite', '收藏'))}">${favInner}</button>`;
      const dur = !narrow ? `<span class="m3-srow-dur">${fmtDur(s.duration)}</span>` : '';
      const qBtn = o.showQuickQueue !== false ? `<button type="button" class="m3-icon-btn" style="width:40px;height:40px" data-act="add-to-queue" data-keys="${esc(s.id)}" aria-label="${esc(t(lang, 'Add to queue', '加入队列'))}" title="${esc(t(lang, 'Add to queue', '加入队列'))}">${icon('queue', { style: 'm3', px: 22, color: 'var(--muted)' })}</button>` : '';
      const moreBtn = `<button type="button" class="m3-icon-btn" style="width:40px;height:40px" data-act="row-menu" data-key="${esc(s.id)}" data-ctx="${esc(o.ctx || 'library')}" data-ctx-id="${esc(o.ctxId || '')}" aria-label="${esc(t(lang, 'More', '更多'))}" title="${esc(t(lang, 'More', '更多'))}">${icon('moreVert', { style: 'm3', px: 22 })}</button>`;
      tail = `${dur}${o.showFavorite !== false ? heartBtn : ''}${qBtn}${moreBtn}`;
    }
    const sub = o.subtitle != null ? o.subtitle : [s.artist, s.album].filter(Boolean).join(' · ');
    return `<div class="${cls}" data-row-key="${esc(s.id)}" data-key="${esc(s.id)}">
      <div class="m3-srow-main" data-act="row-click-m3" data-key="${esc(s.id)}" data-ctx="${esc(o.ctx || 'library')}" data-ctx-id="${esc(o.ctxId || '')}" data-pos="${o.index || 0}" data-list="${esc(o.listIds || '')}">
        ${cover}
        <div class="m3-srow-text">
          <div class="m3-srow-title ellip" style="color:${isCur ? 'var(--accent)' : 'var(--text)'}">${o.highlight ? highlightText(s.title, o.highlight, 'var(--accent)') : esc(s.title)}</div>
          <div class="m3-srow-sub ellip">${esc(sub)}</div>
        </div>
        <div class="m3-srow-tail">${tail}</div>
      </div>
    </div>`;
  }

  function highlightText(text, needle, color) {
    const s = String(text || ''), n = String(needle || '').trim();
    if (!n) return esc(s);
    const idx = s.toLowerCase().indexOf(n.toLowerCase());
    if (idx < 0) return esc(s);
    return `${esc(s.slice(0, idx))}<span style="color:${color};font-weight:600">${esc(s.slice(idx, idx + n.length))}</span>${esc(s.slice(idx + n.length))}`;
  }

  // R1 row: clean 2-icon right side (heart + more), duration in meta (or before heart on wide), optional left-swipe actions on touch.
  function r1Row(o) {
    const s = o.song, lang = o.lang || 'zh';
    const isCur = !!o.current, sel = !!o.selected;
    const heartSvg = s.favorite
      ? `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z" fill="currentColor"/></svg>`
      : `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
    const heart = `<button type="button" class="r1-heart-btn ${s.favorite ? 'is-fav' : ''}" data-act="toggle-favorite" data-key="${esc(s.id)}" aria-label="${esc(s.favorite ? t(lang, '取消收藏', '取消收藏') : t(lang, '收藏', '收藏'))}">${heartSvg}</button>`;
    const more = iconBtn({ icon: 'moreVert', size: o.platform === 'android' ? 38 : 30, iconSize: 19, title: t(lang, '更多', '更多'), act: 'row-menu', data: { key: s.id, ctx: o.ctx || 'library', ctxId: o.ctxId || '' } });
    const check = o.selectionMode ? `<span class="r1-check ${sel ? 'on' : ''}">${sel ? icon('check') : ''}</span>` : '';
    const reorder = o.reorder ? `<div class="r1-reorder">${iconBtn({ icon: 'chevronUp', size: 32, act: 'move-item-up', data: { key: s.id, idx: o.index, kind: o.reorderKind || 'playlist' }, disabled: o.index === 0, title: '上移' })}${iconBtn({ icon: 'chevronDown', size: 32, act: 'move-item-down', data: { key: s.id, idx: o.index, kind: o.reorderKind || 'playlist' }, disabled: o.index === (o.totalCount || 1) - 1, title: '下移' })}</div>` : '';
    const inner = `<div class="r1-row-inner ${isCur ? 'is-current' : ''} ${sel ? 'is-selected' : ''}">
      ${o.platform === 'android' && o.swipe !== false ? `<div class="r1-swipe-under">
        <button type="button" data-act="play-next-key" data-key="${esc(s.id)}">${icon('playlistPlay')}<span>${esc(t(lang, 'Next up', '下一首'))}</span></button>
        <button type="button" data-act="add-to-queue" data-keys="${esc(s.id)}">${icon('queue')}<span>${esc(t(lang, 'Enqueue', '入队'))}</span></button>
      </div>` : ''}
      <div class="r1-row-face" ${o.platform === 'android' ? `data-swipe-row="${esc(s.id)}"` : ''} data-act="row-click-m3" data-key="${esc(s.id)}" data-ctx="${esc(o.ctx || 'library')}" data-ctx-id="${esc(o.ctxId || '')}" data-pos="${o.index || 0}" data-list="${esc(o.listIds || '')}">
        ${check}
        ${coverHtml(s, { size: o.coverSize || (o.platform === 'android' ? 46 : 40), radius: o.platform === 'android' ? 11 : 10, mode: o.platform === 'android' ? 'android' : 'pc', playingBadge: isCur && o.playing })}
        <div class="r1-row-text">
          <div class="r1-row-title ellip" style="color:${isCur ? 'var(--accent)' : 'var(--text)'}">${o.highlight ? highlightText(s.title, o.highlight, 'var(--accent)') : esc(s.title)}</div>
          <div class="r1-row-sub ellip">${esc(o.subtitle != null ? o.subtitle : `${s.artist} · ${s.album}`)}</div>
        </div>
        ${o.showAlbum && o.platform === 'pc' ? `<div class="r1-row-album ellip">${esc(s.album)}</div>` : ''}
        <div class="r1-row-tail">${reorder || `${!o.selectionMode ? `<span class="r1-dur">${fmtDur(s.duration)}</span>${heart}${more}` : ''}`}</div>
      </div>
    </div>`;
    return `<div class="r1-row ${isCur ? 'is-current' : ''} ${sel ? 'is-selected' : ''}" data-row-key="${esc(s.id)}">${inner}</div>`;
  }

  function modeButton(mode, lang, act = 'cycle-mode', o = {}) {
    const m = D.modeMeta(mode, lang);
    const color = mode === 'sequential' ? (o.mutedColor || 'var(--muted)') : (o.accentColor || 'var(--accent)');
    if (o.withLabel) {
      return `<button type="button" class="mode-btn-labeled ${mode !== 'sequential' ? 'active' : ''}" data-act="${act}" aria-label="${esc(m.label)}" title="${esc(m.label)}" style="color:${color}">
        ${icon(m.icon)}<span>${esc(o.shortLabel ? m.short : m.label)}</span>
      </button>`;
    }
    return iconBtn({ icon: m.icon, size: o.size || 40, iconSize: o.iconSize || 22, color, title: m.label, act });
  }

  function transportPC(o) {
    // Baseline PC transport_controls: edge=round(play*0.6), skip=round(play*0.76), gap=max(2, play*0.1)
    const play = o.playSize || 44;
    const edge = Math.round(play * 0.6), skip = Math.round(play * 0.76), gap = Math.max(2, play * 0.1);
    const mode = D.modeMeta(o.mode, o.lang);
    const modeCol = o.mode === 'sequential' ? 'var(--muted)' : 'var(--accent)';
    const heart = o.favorite != null
      ? iconBtn({ icon: 'heart', filled: o.favorite, size: edge, iconSize: edge * 0.56, color: o.favorite ? D.FAV_RED : 'var(--muted)', title: t(o.lang, 'Favorite', '收藏'), act: 'toggle-favorite-current', data: { favstate: o.favorite ? '1' : '0' } })
      : `<span class="tp-slot" style="width:${edge}px;height:${edge}px;display:inline-block"></span>`;
    return `<div class="pc-transport" style="gap:${gap}px;width:${Math.round(edge * 2 + skip * 2 + play + gap * 4)}px">
      ${iconBtn({ icon: mode.icon, size: edge, iconSize: edge * 0.58, color: modeCol, title: t(o.lang, 'Playback mode', '播放模式'), act: 'cycle-mode' })}
      ${iconBtn({ icon: 'prev', size: skip, iconSize: skip * 0.66, color: 'var(--text)', title: t(o.lang, 'Previous', '上一首'), act: 'prev-track' })}
      <button type="button" class="pc-play-circle" style="width:${play}px;height:${play}px" data-act="toggle-play" aria-label="${esc(t(o.lang, 'Play / pause', '播放 / 暂停'))}" title="${esc(t(o.lang, 'Play / pause', '播放 / 暂停'))}">${icon(o.playing ? 'pause' : 'play', { filled: true, px: Math.round(play * 0.46) })}</button>
      ${iconBtn({ icon: 'next', size: skip, iconSize: skip * 0.66, color: 'var(--text)', title: t(o.lang, 'Next', '下一首'), act: 'next-track' })}
      ${heart}
    </div>`;
  }

  function transportCentered(o) {
    // R1 unified: leading=mode, center=prev/play/next, trailing=heart. Play button always geometric center.
    const play = o.playSize || 66, side = o.sideSize || 48, iconSize = o.iconSize || 32;
    const m = D.modeMeta(o.mode, o.lang);
    const modeCol = o.mode === 'sequential' ? 'var(--muted)' : 'var(--accent)';
    const modeSlot = o.leadingMode === false
      ? `<span style="width:${o.slotW || 56}px;height:${side}px;display:block"></span>`
      : `<button type="button" class="r1-tp-mode" data-act="cycle-mode" aria-label="${esc(m.label)}" title="${esc(m.label)}">${icon(m.icon, { px: 22, color: modeCol })}${o.modeLabel ? `<small style="color:${modeCol}">${esc(m.short)}</small>` : ''}</button>`;
    const heartSlot = o.trailingHeart === false
      ? `<span style="width:${o.slotW || 56}px;height:${side}px;display:block"></span>`
      : `<button type="button" class="r1-tp-heart ${o.favorite ? 'is-fav' : ''}" data-act="toggle-favorite-current" aria-label="${esc(o.favorite ? t(o.lang, '取消收藏', '取消收藏') : t(o.lang, '收藏', '收藏'))}" title="${esc(o.favorite ? t(o.lang, '取消收藏', '取消收藏') : t(o.lang, '收藏', '收藏'))}" style="color:${o.favorite ? D.FAV_RED : 'var(--text-muted, var(--muted))'}">${heartSvg(o.favorite, 24)}</button>`;
    return `<div class="r1-transport ${o.compact ? 'compact' : ''}">
      <div class="r1-tp-side r1-tp-leading">${modeSlot}</div>
      <div class="r1-tp-center">
        ${iconBtn({ icon: 'prev', size: side, iconSize: iconSize, color: 'var(--text)', title: t(o.lang, '上一首', '上一首'), act: 'prev-track' })}
        <button type="button" class="r1-play-circle" style="width:${play}px;height:${play}px" data-act="toggle-play" aria-label="${esc(t(o.lang, '播放 / 暂停', '播放 / 暂停'))}" title="${esc(t(o.lang, '播放 / 暂停', '播放 / 暂停'))}">${icon(o.playing ? 'pause' : 'play', { filled: true, px: Math.round(play * 0.44) })}</button>
        ${iconBtn({ icon: 'next', size: side, iconSize: iconSize, color: 'var(--text)', title: t(o.lang, '下一首', '下一首'), act: 'next-track' })}
      </div>
      <div class="r1-tp-side r1-tp-trailing">${heartSlot}</div>
    </div>`;
  }

  function heartSvg(filled, px = 24) {
    return filled
      ? `<svg width="${px}" height="${px}" viewBox="0 0 24 24" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z" fill="currentColor"/></svg>`
      : `<svg width="${px}" height="${px}" viewBox="0 0 24 24" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
  }

  // ---- EQ panel (22 presets + tone/preamp/balance) ----
  function eqPanel(o) {
    const lang = o.lang || 'zh', eq = o.eq, android = !!o.android, r1 = !!o.r1;
    const accent = o.accent || 'var(--accent)';
    const presetNames = Object.keys(D.EQ_PRESETS);
    const devicePills = `<div class="eq-devices no-scrollbar">${D.EQ_DEVICES.map((d) =>
      `<button type="button" class="eq-dev-pill ${eq.deviceId === d.id ? 'selected' : ''}" data-act="eq-device" data-val="${d.id}">${esc(t(lang, d.en, d.zh))}</button>`
    ).join('')}</div>`;

    const curve = `<div class="eq-curve-box ${eq.enabled ? '' : 'off'}">
      <div class="eq-curve-head"><span>${esc(t(lang, 'Response', '响应曲线'))}</span><span class="mono muted">${esc((D.preampDb(eq) >= 0 ? '+' : '') + D.preampDb(eq).toFixed(1))} dB</span></div>
      <div class="eq-curve-wrap">${D.eqCurveSVG(eq.gains, eq.enabled, o.rawAccent || '#EAA574', 640, 76)}</div>
    </div>`;

    const presets = `<div class="eq-section-label">${esc(t(lang, r1 ? 'Presets' : 'PRESETS', r1 ? '预设（22）' : '预设'))}</div>
      <div class="eq-presets no-scrollbar ${r1 ? 'r1-presets' : ''}">${presetNames.map((p) =>
        `<button type="button" class="eq-preset-chip ${eq.preset === p ? 'selected' : ''}" data-act="eq-preset" data-val="${esc(p)}">${esc(p)}</button>`
      ).join('')}<button type="button" class="eq-preset-chip ${eq.preset === 'Custom' ? 'selected' : ''}" data-act="eq-custom" disabled>${esc(t(lang, 'Custom', '自定义'))}</button></div>`;

    const freqsShort = ['31.5', '63', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];
    const showSliders = r1 && o.androidLayout === 'sliders' || (!o.vertical && r1);
    let bands = '';
    if (!r1 || o.eqLayout !== 'sliders') {
      bands = `<div class="eq-faders">${eq.gains.map((g, i) => `
        <div class="eq-fader-col">
          <span class="eq-fader-val mono">${g > 0 ? '+' : ''}${Math.round(g)}</span>
          <div class="eq-fader-track">${rangeHtml({ value: g, min: -15, max: 15, step: 0.5, act: 'eq-band', live: 'eq-band-live', data: { band: i }, cls: 'eq-vert-range', label: freqsShort[i] + 'Hz' })}</div>
          <span class="eq-fader-freq">${freqsShort[i]}</span>
        </div>`).join('')}</div>`;
    } else {
      bands = `<div class="eq-sliders-list">${eq.gains.map((g, i) => `
        <div class="eq-slider-row">
          <span class="mono eq-slider-freq">${freqsShort[i]} Hz</span>
          ${rangeHtml({ value: g, min: -15, max: 15, step: 0.5, act: 'eq-band', live: 'eq-band-live', data: { band: i }, label: freqsShort[i] })}
          <span class="mono eq-slider-val js-eq-val-${i}">${g > 0 ? '+' : ''}${Number(g).toFixed(1)} dB</span>
        </div>`).join('')}</div>`;
    }

    const preampLabel = eq.preampMode === 'off' ? t(lang, 'Off', '关闭') : eq.preampMode === 'headroom' ? t(lang, 'Headroom', '余量') : t(lang, 'Boost', '提升');
    const bassPct = Math.round(eq.bass * 100), virtPct = Math.round(eq.virtualizer * 100);
    const balTxt = eq.balance === 100 ? t(lang, 'Center', '居中') : eq.balance < 100 ? `L ${eq.balance}` : `R ${200 - eq.balance}`;

    return `<div class="eq-panel ${android ? 'eq-android' : 'eq-pc'} ${r1 ? 'eq-r1' : ''}">
      <div class="eq-top-row">
        <div class="eq-title-block">
          <div class="eq-title">${esc(t(lang, 'Ten bands, shaped in real time. Profiles follow the output device.', '十段实时调整，按输出设备保存。'))}</div>
          ${!r1 ? devicePills : ''}
        </div>
        <div class="row gap8">
          ${r1 && android ? seg([{ value: 'faders', label: t(lang, 'Faders', '推子') }, { value: 'sliders', label: t(lang, 'Sliders', '滑条') }], o.eqLayout || 'faders', 'eq-layout-mode') : ''}
          ${switchHtml(eq.enabled, 'eq-toggle', {}, t(lang, 'On', '开'))}
          <span class="b12 accent">${esc(eq.enabled ? t(lang, 'On', '开') : t(lang, 'Off', '关'))}</span>
          ${btn({ label: t(lang, 'Reset', '重置'), icon: 'refresh', kind: 'ghost', sm: true, act: 'eq-reset' })}
        </div>
      </div>
      ${r1 && android ? `<div class="eq-out-card card"><div class="row"><div class="grow"><div class="b12">${esc(t(lang, 'Output', '输出'))}</div><div class="muted b12">${esc(t(lang, 'The profile follows the active output device.', '配置会跟随当前输出设备。'))}</div></div>${chip({ label: t(lang, 'Per device', '按设备'), selected: eq.perDevice, act: 'eq-per-device' })}</div>${devicePills}</div>` : ''}
      ${o.showCurve === false ? '' : curve}
      ${presets}
      <div class="eq-section-label row-between"><span>${esc(t(lang, 'Bands', '频段'))}</span><span class="muted b11">${esc(preampLabel)} · ${esc(balTxt)}</span></div>
      ${bands}
      <div class="eq-tone-grid">
        <div class="eq-tone-item">
          <div class="eq-tone-head">${esc(t(lang, 'Preamp', '前级'))}</div>
          <div class="row gap4">${seg([{ value: 'off', label: t(lang, 'Off', '关闭') }, { value: 'headroom', label: t(lang, 'Headroom', '余量') }, { value: 'boost', label: t(lang, 'Boost', '提升') }], eq.preampMode, 'eq-preamp-mode')}</div>
        </div>
        <div class="eq-tone-item">
          <div class="eq-tone-head row-between"><span>${esc(t(lang, 'Bass boost', '低音增强'))}</span><span class="mono muted">${bassPct}%</span></div>
          ${rangeHtml({ value: bassPct, min: 0, max: 100, step: 1, act: 'eq-bass', live: 'eq-bass-live', label: 'bass' })}
        </div>
        <div class="eq-tone-item">
          <div class="eq-tone-head row-between"><span>${esc(t(lang, android && r1 ? 'Virtual surround' : 'Virtualizer', android && r1 ? '虚拟环绕' : '虚拟环绕'))}</span><span class="mono muted">${virtPct}%</span></div>
          ${rangeHtml({ value: virtPct, min: 0, max: 100, step: 1, act: 'eq-virt', live: 'eq-virt-live', label: 'virtualizer' })}
        </div>
        <div class="eq-tone-item">
          <div class="eq-tone-head row-between"><span>${esc(t(lang, 'Balance', '左右平衡'))}</span><span class="mono muted">${esc(balTxt)}</span></div>
          ${rangeHtml({ value: eq.balance, min: 0, max: 200, step: 1, act: 'eq-balance', live: 'eq-balance-live', label: 'balance' })}
        </div>
      </div>
      ${eq.suggestHeadroom != null ? `<div class="eq-suggest card row gap12"><div class="grow"><div class="b12">${esc(t(lang, 'Suggested headroom', '建议余量'))} −${Number(eq.suggestHeadroom).toFixed(1)} dB</div><div class="muted b11">${esc(t(lang, 'to keep peaks at +6 dB', '峰值保持在 +6 dB 以内'))}</div></div>${btn({ label: t(lang, 'Use', '采用'), kind: 'tonal', sm: true, act: 'eq-apply-headroom' })}</div>` : ''}
      ${r1 && android ? `<div class="eq-footnote muted">${esc(t(lang, 'Ten bands from 31.5 Hz to 16 kHz, ±15 dB. Preamp, bass and balance are applied per channel; the surround strength uses the device effect when available. Profiles and the current device selection are stored locally and restored when the service restarts.', '十段 31.5 Hz 至 16 kHz，±15 dB。前级、低音和平衡会按声道应用；环绕强度在设备支持时使用系统音效。配置与当前设备选择保存在本机，服务重启后恢复。'))}</div>` : ''}
    </div>`;
  }

  // ---- Lyrics rendering ----
  function lyricsLinesHtml(doc, position, offsetMs, o = {}) {
    const lang = o.lang || 'zh';
    if (!doc || doc.empty) {
      return `<div class="lyrics-empty">
        <div class="lyrics-empty-note">♪</div>
        <div>${esc(o.emptyTitle || t(lang, 'No lyrics for this track', '这首歌没有歌词'))}</div>
        ${o.emptyBody ? `<div class="muted b12" style="margin-top:6px">${esc(o.emptyBody)}</div>` : ''}
        ${o.actions || ''}
      </div>`;
    }
    const idx = D.activeLyricIndex(doc, position, offsetMs);
    const showTr = o.showTranslation !== false;
    const opacity = o.opacity != null ? o.opacity : 1;
    if (!doc.timed && !o.forceTimedStyle) {
      return `<div class="lyrics-plain" style="opacity:${opacity}">${doc.lines.map((l) => `<div class="lp-line">${esc(l.text)}</div>`).join('')}</div>`;
    }
    return `<div class="lyrics-scroll-inner ${o.leftAlign ? 'left-align' : ''}" style="--lyric-size:${o.fontSize || 18}px;--lyric-alpha:${opacity}">${doc.lines.map((l, i) => {
      const rel = i - idx;
      const stateCls = i === idx ? 'active' : (i < idx ? 'past' : 'future');
      const tr = showTr && l.translation ? `<div class="lyric-tr">${esc(l.translation)}</div>` : '';
      return `<div class="lyric-line ${stateCls} rel-${Math.max(-3, Math.min(3, rel))}" data-lyric-idx="${i}" data-lyric-time="${l.time}" data-act="${o.clickableSeek === false ? '' : 'lyric-seek'}" data-time="${l.time}">
        <div class="lyric-main">${esc(l.text)}</div>${tr}
      </div>`;
    }).join('')}</div>`;
  }

  function modalFrame(o) {
    const size = o.size || 'S';
    return `<div class="modal-scrim ${o.sheet ? 'sheet-scrim' : ''} ${o.cls || ''}" data-scrim="${o.sticky ? 'none' : 'close'}" data-act="scrim-click">
      <div class="${o.sheet ? 'sheet-card' : 'modal-card'} size-${size} ${o.cardCls || ''}" role="dialog" aria-modal="true" aria-label="${esc(o.title || '')}" style="${o.cardStyle || ''}" data-dialog-root="1">
        ${o.sheet ? `<div class="sheet-handle" data-act="${o.sticky ? '' : 'close-modal'}"></div>` : ''}
        ${o.title ? `<div class="${o.sheet ? 'sheet-head' : 'modal-head'}">
          <div class="row gap8 grow">${o.icon ? icon(o.icon) : ''}<span class="ellip">${esc(o.title)}</span>${o.subtitle ? `<span class="muted b11 ellip">${esc(o.subtitle)}</span>` : ''}</div>
          ${o.hideClose ? '' : iconBtn({ icon: 'close', size: 28, title: '关闭', act: 'close-modal' })}
        </div>` : ''}
        <div class="${o.sheet ? 'sheet-body' : 'modal-body'} ${o.bodyCls || ''}" ${o.preserveScroll ? `data-scroll-keep="${esc(o.preserveScroll)}"` : ''}>${o.body || ''}</div>
        ${o.footer ? `<div class="${o.sheet ? 'sheet-foot' : 'modal-foot'}">${o.footer}</div>` : ''}
      </div>
    </div>`;
  }

  // R1 compact 3-line preview: previous / active / next sandwich around activeIndex (shared by initial render & in-place sync).
  function r1Preview3Html(doc, idx, tr, lang) {
    const lines = (doc && doc.lines) || [];
    const empty = !doc || doc.empty || !lines.length;
    const curIdx = Math.max(0, Number(idx) || 0);
    const pick = (j) => (j >= 0 && j < lines.length && lines[j]) ? (D.splitTranslation(lines[j]).main || '') : '';
    const prevTxt = empty ? '' : pick(curIdx - 1);
    const curTxt = empty ? '' : pick(curIdx);
    const nextTxt = empty ? '' : pick(curIdx + 1);
    const sideCell = (cls, txt) => `<div class="r1-pv-line ${cls} ellip">${txt ? esc(txt) : '&nbsp;'}</div>`;
    const curLabel = empty ? t(lang || 'zh', 'Tap for lyrics', '点击查看歌词') : (curTxt || (tr ? tr.title : '')) || t(lang || 'zh', 'Tap for lyrics', '点击查看歌词');
    return `${sideCell('prev', prevTxt)}<div class="r1-pv-line cur ellip">${esc(curLabel)}</div>${sideCell('next', nextTxt)}`;
  }

  window.LiltUI = {
    t, icon, esc, btn, iconBtn, chip, seg, switchHtml, rangeHtml,
    pcCoverSvg, androidArtColors, coverHtml, emptyState,
    songRowPC, pcTableHeader, pcSelectionBar, azRail, songRowM3, highlightText, r1Row,
    modeButton, modeIcon, transportPC, transportCentered, heartSvg, eqPanel, lyricsLinesHtml, r1Preview3Html, modalFrame,
    dataAttrs,
  };
})();
