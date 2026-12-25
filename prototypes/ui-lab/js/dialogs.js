/* Lilt UI Lab — all dialogs, bottom sheets, dropdown/context menus, and popovers.
 * Respects Baseline vs R1 truth:
 *  - Baseline Android AddToPlaylistSheet / AddSongsToPlaylistSheet are AlertDialogs; QueueSheet is ModalBottomSheet.
 *  - Baseline Android LyricsSearchDialog is a full-screen Dialog.
 *  - R1 adaptive widths S420 / M560 / L760 (PC), true BottomSheet for pickers on Android, two-option Delete dialog.
 * All local / offline; zero network requests. */
(function () {
  'use strict';
  const D = window.LiltData, U = window.LiltUI, I = window.LiltIcons, Store = window.LiltStore;
  const { esc, fmtDur, rgba } = D;
  const icon = (name, o) => I.icon(name, o);

  function L(s, en, zh) { return s.lang === 'zh' ? zh : en; }
  function isAndroid(s) { return s.platform === 'android'; }
  function isR1(s) { return s.design === 'r1'; }

  function frame(s, o) {
    const android = isAndroid(s), r1 = isR1(s);
    const m3 = android && (!r1 || o.dialogStyle);
    let cls = '';
    if (m3 && !o.sheet) cls += ' m3-alert-dialog';
    if (o.cls) cls += ' ' + o.cls;
    const hideClose = android && !r1 && !o.sheet && o.hideClose !== false;
    return U.modalFrame({
      title: o.title, subtitle: o.subtitle, body: o.body, footer: o.footer,
      size: o.size || 'S', sheet: !!o.sheet, cardCls: cls, cardStyle: o.cardStyle || '', bodyCls: o.bodyCls || '',
      hideClose, sticky: !!o.stickyScrim, icon: o.icon,
    });
  }

  function cancelBtn(s, label) {
    return `<button type="button" class="btn btn-${isAndroid(s) ? 'text' : 'ghost'} ${isAndroid(s) ? '' : ''}" data-act="close-modal" style="${isAndroid(s) ? 'color:var(--accent);height:36px;padding:0 14px;border-radius:20px' : ''}">${esc(label || L(s, 'Cancel', '取消'))}</button>`;
  }
  function primaryBtn(label, act, opts = {}) {
    const dis = opts.disabled ? ' disabled' : '';
    const kind = opts.kind || 'primary';
    const extra = opts.attrs || '';
    if (isAndroid(Store.S) && (kind === 'text' || opts.androidText)) {
      return `<button type="button" class="m3-sel-text-btn" data-act="${esc(act)}"${extra}${dis} style="height:36px;opacity:${opts.disabled ? '.45' : '1'}">${opts.icon ? icon(opts.icon, { px: 16 }) : ''}${esc(label)}</button>`;
    }
    return `<button type="button" class="btn btn-${kind} ${opts.sm ? 'btn-sm' : ''}" data-act="${esc(act)}"${extra}${dis}>${opts.icon ? icon(opts.icon, { px: 15 }) : ''}<span>${esc(label)}</span></button>`;
  }

  function pickDialogContainer(s, kinds) {
    if (s.sheet && kinds.includes(s.sheet.kind)) return s.sheet;
    return s.modal;
  }

  // ---- Prompt input dialog (new/rename/save queue/playlist) ----
  function renderNamePrompt(s, m) {
    const kind = m.kind;
    const isQueue = kind === 'new-queue' || kind === 'rename-queue' || kind === 'save-queue';
    const titleMap = {
      'new-playlist': L(s, 'New playlist', '新建歌单'),
      'rename-playlist': L(s, 'Rename playlist', '重命名歌单'),
      'new-queue': L(s, 'New queue', '新建队列'),
      'rename-queue': L(s, 'Rename queue', '重命名队列'),
      'save-queue': L(s, 'Save the current queue', '保存当前队列'),
    };
    const title = titleMap[kind] || L(s, 'Name', '名称');
    const confirmLabel = (kind === 'new-playlist' || kind === 'new-queue') ? L(s, 'Create', '创建') : L(s, 'Save', '保存');
    const val = m.name != null ? m.name : '';
    const valid = String(val).trim().length > 0;
    const sub = kind === 'new-playlist' ? L(s, 'Give the set a name. It stays on this device.', '给歌单起个名字，只保存在本机。')
      : kind === 'new-queue' ? L(s, 'Queues are temporary. Up to twenty live side by side.', '队列是临时的，最多可同时保存二十个。') : '';

    const keysCount = (m.keys || []).length;
    const metaLine = keysCount ? `<div class="muted" style="font-size:11.5px;margin-top:6px">${keysCount} ${esc(kind.includes('queue') ? L(s, 'songs ready', '首歌曲待加入') : L(s, 'songs selected', '首歌曲已选择'))}</div>` : '';

    const androidPrompt = isAndroid(s) && !isR1(s) && !m.forceSheet;
    if (androidPrompt) {
      return frame(s, {
        title, dialogStyle: true, hideClose: true,
        body: `<div class="m3-out-field" style="margin-top:6px"><label>${esc(L(s, 'Name', '名称'))}</label><input type="text" autofocus value="${esc(val)}" data-act="modal-text-input" data-field="name" style="height:52px"></div>${sub ? `<div class="muted" style="font-size:12px;margin-top:6px;line-height:1.5">${esc(sub)}</div>` : ''}`,
        footer: `${cancelBtn(s)}<button type="button" class="m3-sel-text-btn" data-act="submit-name-prompt" data-kind="${esc(kind)}" data-confirm-name="1" ${valid ? '' : 'disabled'} style="height:36px;color:var(--accent);opacity:${valid ? 1 : .45}">${esc(kind === 'new-playlist' || kind === 'new-queue' ? confirmLabel : L(s, 'Save', '保存'))}</button>`,
      });
    }

    const useSheet = isAndroid(s) && isR1(s) && !!m.forceSheet;
    return frame(s, {
      title, size: 'S', sheet: useSheet, icon: isQueue ? 'queue' : 'playlists',
      body: `${sub ? `<div class="muted" style="font-size:12px;margin-bottom:10px;line-height:1.5">${esc(sub)}</div>` : ''}
        <div class="pc-field-label">${esc(L(s, 'Name', '名称'))}</div>
        <input type="text" class="${isAndroid(s) ? 'm3-tf' : 'pc-field-input'}" id="name-prompt-input" value="${esc(val)}" placeholder="${esc(L(s, 'Playlist name', '歌单名称'))}" data-act="modal-text-input" data-field="name" style="height:36px">
        ${metaLine}`,
      footer: `${cancelBtn(s)}${primaryBtn(confirmLabel, 'submit-name-prompt', { disabled: !valid, attrs: ` data-kind="${esc(kind)}" data-confirm-name="1"` })}`,
    });
  }

  // ---- Add to playlist (PC modal, Baseline Android AlertDialog, R1 Android BottomSheet) ----
  function renderAddToPlaylistBody(s, m, inSheet) {
    const keys = m.keys || [];
    const n = keys.length;
    const selected = m.selected || [];
    const favChecked = !!m.favorite;
    const newName = m.new_name || '';

    if (isAndroid(s) && !isR1(s)) {
      // Exact Baseline AlertDialog version (AddToPlaylistSheet.kt)
      const listHtml = s.playlists.map((p) => {
        const sel = selected.map(String).includes(String(p.id));
        return `<div class="m3-alert-list-item" data-act="atp-toggle-pl" data-val="${p.id}" style="justify-content:space-between">
          <div class="row gap10 grow" style="min-width:0">
            <span class="m3-checkbox ${sel ? 'on' : ''}" style="margin:0">${sel ? icon('check', { px: 14 }) : ''}</span>
            <span class="ellip">${esc(p.name)}</span>
          </div>
          <span class="muted" style="font-size:12px">${esc(L(s, `${p.songs.length} tracks`, `${p.songs.length} 首`))}</span>
        </div>`;
      }).join('');
      return {
        body: `<div class="muted" style="font-size:13px;margin-bottom:8px">${esc(L(s, 'Choose one or more playlists.', '可多选歌单。'))}</div>
          <div style="max-height:250px;overflow-y:auto">
            <div class="m3-alert-list-item" data-act="atp-toggle-fav" style="justify-content:space-between">
              <div class="row gap10"><span class="m3-checkbox ${favChecked ? 'on' : ''}" style="margin:0">${favChecked ? icon('check', { px: 14 }) : ''}</span><span style="color:${D.FAV_RED};font-weight:500">${esc(L(s, 'Favorites', '我喜欢'))}</span></div>
            </div>
            ${listHtml || `<div class="muted" style="padding:10px 0;font-size:13px">${esc(L(s, 'No playlists yet. Use New playlist above.', '还没有歌单，请使用上方的“新建歌单”。'))}</div>`}
          </div>
          <div class="row gap8" style="margin-top:10px">
            <input type="text" class="m3-tf" style="margin:0;font-size:13px;padding:9px 12px" value="${esc(newName)}" placeholder="${esc(L(s, 'New playlist', '新建歌单'))}" data-act="modal-text-input" data-field="new_name">
            <button type="button" class="m3-sel-text-btn" data-act="atp-create-and-add" data-newplaylist-name-btn="1" ${newName.trim() ? '' : 'disabled'} style="color:var(--accent);white-space:nowrap">${esc(L(s, 'Add', '添加'))}</button>
          </div>`,
        footer: `<button type="button" class="m3-sel-text-btn" data-act="${inSheet ? 'close-sheet' : 'close-modal'}" style="height:36px;color:var(--accent)">${esc(L(s, 'Cancel', '取消'))}</button><button type="button" class="m3-sel-text-btn" data-act="atp-confirm" style="height:36px;color:var(--accent)">${esc(L(s, 'Confirm', '确定'))}</button>`,
      };
    }

    // PC Baseline / PC R1 / Android R1 (sheet or modal)
    const totalSelCount = selected.length + (favChecked ? 1 : 0);
    const searchQ = (m.search || '').toLowerCase();
    const pls = s.playlists.filter((p) => !searchQ || p.name.toLowerCase().includes(searchQ));
    const rowsHtml = pls.map((p) => {
      const sel = selected.map(String).includes(String(p.id));
      const cover = p.songs[0] ? U.coverHtml(Store.track(p.songs[0]), { size: 36, radius: 8, mode: isAndroid(s) ? 'android' : 'pc' }) : icon('playlists', { px: 28 });
      const chk = `<span class="r1-check ${sel ? 'on' : ''}" style="width:20px;height:20px">${sel ? icon('check', { px: 13 }) : ''}</span>`;
      return `<div class="atp-r1-row" data-act="atp-toggle-pl" data-val="${p.id}" data-pl-row-name="${esc(p.name.toLowerCase())}" style="display:flex;align-items:center;gap:10px;padding:8px 10px;border-radius:10px;cursor:pointer;background:${sel ? 'var(--accent-soft)' : 'transparent'}">
        ${chk}${cover}<div class="grow" style="min-width:0"><div class="ellip" style="font-size:13px;font-weight:${sel ? 600 : 500}">${esc(p.name)}</div><div class="muted" style="font-size:11px">${esc(D.tracksLabel(p.songs.length, s.lang))}</div></div>
      </div>`;
    }).join('');

    const favRow = `<div class="atp-r1-row" data-act="atp-toggle-fav" style="display:flex;align-items:center;gap:10px;padding:9px 10px;border-radius:10px;cursor:pointer;background:${favChecked ? 'rgba(232,50,60,.10)' : 'var(--surface-hi)'};margin-bottom:6px">
      <span class="r1-check ${favChecked ? 'on' : ''}" style="width:20px;height:20px;border-color:${favChecked ? D.FAV_RED : 'var(--border-strong)'};background:${favChecked ? D.FAV_RED : 'transparent'}">${favChecked ? icon('check', { px: 13, color: '#fff' }) : ''}</span>
      <span style="width:36px;display:flex;justify-content:center;color:${D.FAV_RED}">${icon('heart', { filled: favChecked, px: 22 })}</span>
      <div class="grow"><div style="font-size:13px;font-weight:600;color:${D.FAV_RED}">${esc(L(s, 'Favorites', '我喜欢'))}</div><div class="muted" style="font-size:11px">${s.tracks.filter((t) => t.favorite).length} ${esc(L(s, 'songs', '首歌曲'))}</div></div>
    </div>`;

    const newInput = `<div class="row gap8" style="margin-top:10px">
      <input type="text" class="pc-field-input grow" style="height:34px" value="${esc(newName)}" placeholder="${esc(L(s, 'Or make a new playlist', '或者新建歌单'))}" data-act="modal-text-input" data-field="new_name">
    </div>`;

    const canAdd = totalSelCount > 0 || newName.trim().length > 0;
    const closeAct = inSheet ? 'close-sheet' : 'close-modal';
    const foot = isAndroid(s)
      ? `<button type="button" class="m3-sel-text-btn" data-act="${closeAct}" style="height:38px;color:var(--muted)">${esc(L(s, 'Cancel', '取消'))}</button><button type="button" class="m3-cpill selected" style="height:38px;padding:0 20px;opacity:${canAdd ? 1 : .45}" data-act="atp-confirm" ${canAdd ? '' : 'disabled'}>${esc(newName.trim() ? L(s, 'Create & add', '新建并添加') : L(s, 'Add selected', `添加到所选 (${totalSelCount})`))}</button>`
      : `${btnPlain(s, isR1(s) ? L(s, `Add to selected (${totalSelCount})`, `加入所选 (${totalSelCount})`) : L(s, 'Add to selected', '加入所选'), 'atp-confirm', canAdd, 'primary')}${newName.trim() ? btnPlain(s, L(s, 'Create and add', '新建并添加'), 'atp-create-and-add', true, 'tonal') : btnPlain(s, L(s, 'Create and add', '新建并添加'), 'atp-create-and-add', false, 'tonal')}${btnPlain(s, L(s, 'Cancel', '取消'), closeAct, true, 'ghost')}`;

    return {
      body: `${isR1(s) ? `<div class="muted" style="font-size:12px;margin-bottom:8px">${n} ${esc(L(s, 'songs selected', '首歌曲已选择'))}</div>` : `<div class="muted" style="font-size:11.5px;margin-bottom:6px">${n} ${esc(L(s, 'songs', '首歌曲'))}</div>`}
        ${favRow}
        ${isR1(s) && s.playlists.length > 6 ? `<input type="text" class="pc-field-input" style="margin-bottom:6px;height:30px;font-size:12px" placeholder="${esc(L(s, 'Search playlists', '搜索歌单'))}" value="${esc(m.search || '')}" data-act="modal-text-input" data-field="search">` : ''}
        <div style="max-height:${inSheet ? '34vh' : '220px'};overflow-y:auto;border-radius:8px;background:${isAndroid(s) ? 'transparent' : 'var(--bg)'};padding:2px">${rowsHtml || `<div class="muted" style="font-size:12px;padding:8px">${esc(L(s, 'No playlists yet. Name one below.', '还没有歌单，在下面创建一个。'))}</div>`}</div>
        ${newInput}
        ${!canAdd ? `<div class="muted" style="font-size:11px;margin-top:6px">${esc(L(s, 'Select a playlist or Favorites first', '请先选择歌单或“我喜欢”'))}</div>` : ''}`,
      footer: foot,
    };
  }

  function btnPlain(s, label, act, enabled, kind, attrs = '') {
    const k = kind || 'ghost';
    return `<button type="button" class="btn btn-${k} btn-sm" data-act="${esc(act)}"${attrs} style="height:30px;font-size:12px" ${enabled ? '' : 'disabled'}>${esc(label)}</button>`;
  }

  function renderAddToPlaylistModal(s, m) {
    if (isAndroid(s) && !isR1(s)) {
      const { body, footer } = renderAddToPlaylistBody(s, m, false);
      return frame(s, {
        title: m.keys && m.keys.length > 1 ? L(s, `Add ${m.keys.length} songs to`, `将 ${m.keys.length} 首歌曲添加到`) : L(s, 'Add to', '添加到'),
        body, footer, dialogStyle: true, size: 'S',
      });
    }
    const useSheet = isAndroid(s) && isR1(s);
    const { body, footer } = renderAddToPlaylistBody(s, m, useSheet);
    return frame(s, { title: L(s, 'Add to playlist', '添加到歌单'), body, footer, size: isR1(s) ? 'M' : 'M', sheet: useSheet });
  }

  // ---- Add songs to playlist ----
  Store.renderAddSongsListFn = function (s) {
    const m = (s.sheet && (s.sheet.kind === 'add-songs' || s.sheet.kind === 'add-songs-to-playlist')) ? s.sheet : (s.modal || {});
    const pid = m.playlistId;
    const p = Store.findPlaylist(pid);
    const existing = p ? new Set(p.songs.map(String)) : new Set();
    const q = String(m.query || '').trim().toLowerCase();
    let pool = Store.visibleTracks();
    if (q) pool = pool.filter((t) => (t.title + ' ' + t.artist + ' ' + t.album + ' ' + t.displayName).toLowerCase().includes(q));
    const available = pool.filter((t) => !existing.has(String(t.id)));
    const isAndroidP = isAndroid(s);
    if (!pool.length && !q) return `<div class="muted" style="padding:18px 8px;font-size:12.5px;text-align:center">${esc(L(s, 'The library is empty.', '曲库中没有歌曲。'))}</div>`;
    if (!available.length) {
      const msg = !q && pool.length && pool.every((t) => existing.has(String(t.id))) ? L(s, 'Every song is already in this playlist.', '所有歌曲都已在歌单中。') : L(s, 'No matching songs.', '没有匹配的歌曲。');
      return `<div class="muted" style="padding:18px 8px;font-size:12.5px;text-align:center">${esc(msg)}</div>`;
    }
    const sel = (m.selected || []).map(String);
    return available.slice(0, 120).map((t) => {
      const on = sel.includes(String(t.id));
      return `<div data-act="addsongs-toggle" data-val="${esc(t.id)}" style="display:flex;align-items:center;gap:10px;padding:${isAndroidP ? '7px 4px' : '6px 8px'};border-radius:8px;cursor:pointer;background:${on ? 'var(--accent-soft)' : 'transparent'}">
        ${U.coverHtml(t, { size: 34, radius: 7, mode: isAndroidP ? 'android' : 'pc' })}
        <div class="grow" style="min-width:0"><div class="ellip" style="font-size:${isAndroidP ? '14px' : '12.5px'}">${esc(t.title)}</div><div class="muted ellip" style="font-size:11px">${esc(t.artist)} · ${esc(t.album)}</div></div>
        <span class="m3-checkbox ${on ? 'on' : ''}" style="margin:0;width:20px;height:20px">${on ? icon('check', { px: 13 }) : ''}</span>
      </div>`;
    }).join('');
  };

  function renderAddSongsToPlaylist(s, m, forceSheet = false) {
    const p = Store.findPlaylist(m.playlistId);
    const useSheet = forceSheet || (isAndroid(s) && isR1(s));
    const selCount = (m.selected || []).length;
    const inSheetClose = useSheet ? 'close-sheet' : 'close-modal';
    const body = `${p ? `<div class="muted" style="font-size:11.5px;margin-bottom:8px">${esc(p.name)}  ·  ${esc(D.tracksLabel(p.songs.length, s.lang))}</div>` : ''}
      <input type="text" class="${isAndroid(s) ? 'm3-tf' : 'pc-field-input'}" style="margin-bottom:8px;height:36px" value="${esc(m.query || '')}" placeholder="${esc(L(s, 'Search title, artist or album', '搜索歌名、歌手或专辑'))}" data-act="modal-text-input" data-field="query" aria-label="${esc(L(s, 'Search title, artist or album', '搜索歌名、歌手或专辑'))}">
      <div id="add-songs-list-slot" style="max-height:${useSheet ? '44vh' : '280px'};overflow-y:auto;background:${isAndroid(s) ? 'transparent' : 'var(--bg)'};border-radius:8px;padding:2px">${Store.renderAddSongsListFn(s)}</div>`;
    const foot = `${btnPlain(s, L(s, 'Cancel', '取消'), inSheetClose, true, isAndroid(s) ? 'text' : 'ghost')}${isAndroid(s) && !isR1(s)
      ? `<button type="button" class="m3-sel-text-btn" data-act="addsongs-confirm" ${selCount ? '' : 'disabled'} style="color:var(--accent);opacity:${selCount ? 1 : .45}">${esc(selCount ? L(s, `Add selected (${selCount})`, `添加所选 (${selCount})`) : L(s, 'Add selected', '添加所选'))}</button>`
      : btnPlain(s, `${L(s, 'Add selected', '添加所选')}${selCount ? ` (${selCount})` : ''}`, 'addsongs-confirm', selCount > 0, 'primary')}`;
    return frame(s, { title: L(s, 'Add songs', '添加歌曲'), body, footer: foot, size: isR1(s) ? 'M' : 'M', sheet: useSheet });
  }

  // ---- Lyrics search ----
  function buildLyricsCandidates(s, tr) {
    const baseLrc = (tr && tr.lyrics && tr.lyrics.trim()) ? tr.lyrics : [
      '[00:00.80]♪',
      '[00:05.20]晚风穿过空荡的站台',
      '[00:05.20]//The evening wind crosses the empty platform',
      '[00:10.60]我把旧车票折成一只小船',
      '[00:10.60]//I fold the old ticket into a little boat',
      '[00:16.00]城市在暮色里慢慢退后',
      '[00:16.00]//The city slowly drifts back in dusk',
      '[00:21.40]灯光沿着地平线醒来',
      '[00:21.40]//Streetlights wake along the horizon',
      '[00:27.00]你留下的歌还在耳边回旋',
      '[00:27.00]//Your song still circles in my ears',
    ].join('\n');

    // Shift timestamps slightly for version 2 (live take)
    const shifted = baseLrc.replace(/\[(\d+):(\d+(?:\.\d+)?)\]/g, (m0, mm, ss) => {
      const t = Number(mm) * 60 + Number(ss) + 0.8;
      return `[${String(Math.floor(t / 60)).padStart(2, '0')}:${(t % 60).toFixed(2).padStart(5, '0')}]`;
    });
    const doc = D.parseLyrics(baseLrc);
    const plain = doc.lines.map((l) => l.text).filter((x) => x && x !== '♪').join('\n');
    const title = tr ? tr.title : L(s, 'Glass Horizon', '晚风经过旧车站');
    const artist = tr ? tr.artist : '林岚';
    const dur = tr ? tr.duration : 252;
    return [
      { id: 'c0', provider: 'netease', providerName: L(s, 'NetEase Cloud Music', '网易云音乐'), title, artist, duration: dur, plain: false, lyric: baseLrc, tag: '' },
      { id: 'c1', provider: 'qq', providerName: L(s, 'QQ Music', 'QQ音乐'), title: `${title} (Live)`, artist, duration: dur + 4, plain: false, lyric: shifted, tag: '' },
      { id: 'c2', provider: 'lrclib', providerName: 'LRCLIB', title, artist, duration: dur, plain: true, lyric: plain || '纯音乐，请欣赏', tag: L(s, ' · text', ' · 文本') },
    ];
  }

  function candidatePreviewHtml(cand, s) {
    if (!cand) return `<div class="muted" style="padding:16px 4px;font-size:12.5px">${esc(L(s, 'Select a result to preview it.', '选择一个结果查看歌词预览。'))}</div>`;
    if (cand.plain) {
      return `<div style="line-height:1.75;font-size:13px;white-space:pre-line">${esc(cand.lyric)}</div>`;
    }
    const doc = D.parseLyrics(cand.lyric);
    return `<div style="display:flex;flex-direction:column;gap:4px">${doc.lines.map((l) => {
      const mm = String(Math.floor(l.time / 60)).padStart(2, '0'), ss = (l.time % 60).toFixed(2).padStart(5, '0');
      const sp = D.splitTranslation(l);
      return `<div style="font-size:12px;line-height:1.5"><span class="mono faint" style="font-size:10.5px;margin-right:8px">[${mm}:${ss}]</span><span style="font-weight:500">${esc(sp.main)}</span>${sp.sub ? `<div style="color:var(--muted);margin-left:62px;font-size:11px">${esc(sp.sub)}</div>` : ''}</div>`;
    }).join('')}</div>`;
  }

  function filterCandidates(cands, keyword) {
    const kw = String(keyword || '').trim().toLowerCase();
    if (!kw) return cands;
    const parts = kw.split(/\s+/).filter(Boolean);
    return cands.filter((c) => parts.every((p) => (c.title + ' ' + c.artist + ' ' + c.providerName).toLowerCase().includes(p)));
  }

  function providerStatusRow(s, compact = false) {
    const label = isR1(s) ? L(s, 'Local demo candidates (offline, no network requests)', '本地候选样例（离线演示，未发起网络请求）') : L(s, 'NetEase, QQ and LRCLIB · local sample cache', '网易云、QQ、LRCLIB · 本地候选样例');
    return `<div class="row wrap gap8" style="margin:6px 0;font-size:10.5px;color:var(--muted)">
      <span class="row gap4">${icon('check', { px: 12, color: 'var(--good)' })}<span>${esc(label)}</span></span>
      ${!compact ? `<span class="tag neutral">${esc(L(s, 'Providers: auto', '源：自动'))}</span>` : ''}
    </div>`;
  }

  function renderLyricsSearch(s, m) {
    const tr = Store.track(m.key || s.currentId) || Store.currentTrack();
    const candsAll = buildLyricsCandidates(s, tr);
    const hits = filterCandidates(candsAll, m.keyword || '');
    const selIdx = Math.min(m.selectedIdx || 0, Math.max(0, hits.length - 1));
    const selCand = hits[selIdx] || null;

    if (m.loading) {
      return frame(s, { title: L(s, 'Lyrics search', '歌词搜索'), body: `<div style="padding:36px 0;text-align:center;color:var(--muted)"><div class="spin" style="display:inline-block;width:26px;height:26px;border:2.5px solid var(--accent);border-top-color:transparent;border-radius:50%;margin-bottom:12px"></div><div>${esc(L(s, 'Searching NetEase, QQ and LRCLIB…', '正在搜索网易云、QQ 和 LRCLIB…'))}</div></div>`, size: 'M' });
    }

    // Baseline Android: full-screen Dialog (LyricsSearchDialog.kt) matching real layout 72
    if (isAndroid(s) && !isR1(s)) {
      const useFailed = !!m.offlineFailed;
      const shownHits = useFailed ? [] : hits;
      const curCand = useFailed ? null : selCand;
      const statusLine = useFailed
        ? L(s, 'NetEase  Request failed · QQ Music  Request failed · LRCLIB  Request failed', '网易云音乐 请求失败 · QQ音乐 请求失败 · LRCLIB 请求失败')
        : L(s, 'Local sample cache (offline prototype · no network sent)', '本地候选样例 · 离线演示未请求网络');
      const list = shownHits.length ? shownHits.map((h, i) => {
        const sel = i === selIdx;
        return `<div data-act="lyrics-pick-candidate" data-val="${h.id}" style="padding:10px 14px;border-radius:12px;margin-bottom:6px;cursor:pointer;border:1px solid ${sel ? 'var(--accent)' : 'transparent'};background:${sel ? 'var(--accent-soft)' : 'var(--surface)'}">
          <div class="row-between"><div class="ellip" style="font-size:14px;font-weight:600">${esc(h.title)}${h.tag ? `<span class="muted" style="font-weight:400;font-size:12px">${esc(h.tag)}</span>` : ''}</div>${(i === 0 && tr && !D.parseLyrics(tr.lyrics || '').empty) ? `<span class="tag neutral">${esc(L(s, 'In use', '使用中'))}</span>` : ''}</div>
          <div class="muted" style="font-size:12px;margin-top:3px">${esc(h.artist)} · ${fmtDur(h.duration)} · ${esc(h.providerName)}</div>
        </div>`;
      }).join('') : `<div style="padding:38px 8px;text-align:center;font-size:13.5px;color:var(--muted)">${esc(L(s, 'No results. Try a different keyword.', '没有搜索结果，可以换一个关键词。'))}</div>`;

      return `<div class="m3-lyrics-search-full" role="dialog" aria-modal="true" aria-label="${esc(L(s, 'Lyrics search', '歌词搜索'))}" style="background:var(--bg)">
        <div style="display:flex;align-items:center;justify-content:space-between;padding:8px 18px 6px;flex:none">
          <b style="font-size:22px;color:var(--text)">${esc(L(s, 'Lyrics search', '歌词搜索'))}</b>
          <button type="button" class="m3-icon-btn" data-act="close-modal" aria-label="${esc(L(s, 'Close', '关闭'))}" title="${esc(L(s, 'Close', '关闭'))}" style="width:40px;height:40px">${icon('close', { style: 'm3', px: 24 })}</button>
        </div>
        <div style="padding:0 18px;flex:none">
          <div class="row" style="gap:10px;align-items:stretch">
            <div class="m3-out-field grow" style="margin:8px 0 0">
              <label style="font-size:12px">${esc(L(s, 'Title or artist', '歌曲名 / 歌手'))}</label>
              <input type="text" value="${esc(m.keyword || '')}" data-act="modal-text-input" data-field="keyword" style="height:54px;padding:14px 16px;font-size:15px;border-radius:6px">
            </div>
            <button type="button" data-act="lyrics-do-search" style="height:48px;padding:0 22px;border-radius:999px;background:var(--accent);color:var(--on-accent);font-weight:600;font-size:15px;display:inline-flex;align-items:center;gap:6px;margin-top:14px;flex:none">${icon('search', { px: 18 })}<span>${esc(L(s, 'Search', '搜索'))}</span></button>
          </div>
          <div style="font-size:11.5px;color:var(--muted);margin:6px 0 4px">${esc(statusLine)}</div>
          <div class="row gap6" style="margin-bottom:6px">
            <button type="button" class="m3-sel-text-btn" data-act="lyrics-toggle-offline-fail" style="padding:2px 6px;font-size:11px;color:${useFailed ? 'var(--accent)' : 'var(--muted)'}">${useFailed ? esc(L(s, 'Show local sample candidates', '显示本地样例候选')) : esc(L(s, 'Simulate offline request failure', '模拟断网请求失败状态'))}</button>
          </div>
        </div>
        <div style="flex:1.1;min-height:0;overflow-y:auto;padding:0 18px">${list}</div>
        <div style="margin:0 18px;background:var(--surface);border-radius:14px;padding:12px 14px;flex:0.85;min-height:110px;max-height:30%;overflow-y:auto">
          ${curCand ? `<div class="muted b11" style="margin-bottom:6px;font-weight:600">${esc(curCand.providerName)}</div>` : ''}
          <div style="font-size:12.5px;color:${curCand ? 'var(--text)' : 'var(--text)'};line-height:1.6">${useFailed ? `<span style="color:var(--text)">${esc(L(s, 'Select a result to preview it.', '选择一个结果查看歌词预览。'))}</span>` : candidatePreviewHtml(curCand, s)}</div>
        </div>
        <div style="display:flex;justify-content:flex-end;gap:10px;padding:10px 18px 6px;flex:none">
          <button type="button" data-act="close-modal" style="height:44px;padding:0 22px;border-radius:999px;border:1px solid var(--accent);color:var(--accent);font-size:14px;background:transparent">${esc(L(s, 'Cancel', '取消'))}</button>
          <button type="button" data-act="lyrics-apply-candidate" data-val="${curCand ? curCand.id : ''}" ${curCand ? '' : 'disabled'} style="height:44px;padding:0 20px;border-radius:999px;border:none;font-size:14px;font-weight:600;background:${curCand ? 'var(--accent)' : 'var(--surface-hi)'};color:${curCand ? 'var(--on-accent)' : 'var(--muted)'}">${esc(L(s, 'Use this version', '使用这个版本'))}</button>
        </div>
        <div style="height:22px;display:flex;align-items:center;justify-content:center;flex:none"><span style="width:104px;height:4px;border-radius:4px;background:rgba(240,236,230,.85)"></span></div>
      </div>`;
    }

    // R1 Android BottomSheet with 候选/预览 segmented tabs on narrow screens
    if (isAndroid(s) && isR1(s)) {
      const wide = window.innerWidth >= 640;
      const tab = m.previewTab || 'candidates';
      const offlineFail = !!m.offlineFailed;
      const shownHits = offlineFail ? [] : hits;
      const shownSel = offlineFail ? null : selCand;
      const listItems = shownHits.length ? shownHits.map((h, i) => {
        const sel = shownSel && h.id === shownSel.id;
        return `<div data-act="lyrics-pick-candidate" data-val="${h.id}" data-from="sheet" data-cand-key="${esc((h.title + ' ' + h.artist + ' ' + h.providerName).toLowerCase())}" style="padding:10px 12px;border-radius:12px;cursor:pointer;background:${sel ? 'var(--accent-soft)' : 'var(--surface)'};margin-bottom:6px;border:1px solid ${sel ? 'var(--accent)' : 'transparent'}">
          <div class="row-between"><span class="ellip" style="font-size:14px;font-weight:600">${esc(h.title)}${h.tag ? `<span class="muted" style="font-weight:400;font-size:12px">${esc(h.tag)}</span>` : ''}</span>${sel ? icon('check', { px: 16, color: 'var(--accent)' }) : ''}</div>
          <div class="muted" style="font-size:12px;margin-top:2px">${esc(h.artist)} · ${fmtDur(h.duration)} · ${esc(h.providerName)}</div>
        </div>`;
      }).join('') : `<div class="muted" style="padding:20px;text-align:center;font-size:13px">${esc(L(s, 'No results. Try a different keyword.', '没有搜索结果，可以换一个关键词。'))}</div>`;

      const statusRow = offlineFail
        ? `<div style="font-size:11.5px;color:var(--danger);margin:4px 0;padding:6px 10px;border-radius:8px;background:rgba(228,80,80,.1)">${esc(L(s, 'NetEase failed · QQ Music failed · LRCLIB failed', '网易云音乐 请求失败 · QQ音乐 请求失败 · LRCLIB 请求失败'))}</div>`
        : providerStatusRow(s, true);
      const failToggle = `<div style="margin:2px 0 6px"><button type="button" class="m3-sel-text-btn" data-act="lyrics-toggle-offline-fail" style="padding:2px 4px;font-size:11px;color:var(--muted)">${esc(offlineFail ? L(s, 'Show local sample candidates', '显示本地样例候选') : L(s, 'Simulate offline request failure', '模拟断网请求失败状态'))}</button></div>`;
      const searchTop = `<div class="row gap8" style="margin-bottom:4px">
        <input type="text" class="m3-tf" style="margin:0;flex:1;padding:9px 12px;font-size:13.5px" value="${esc(m.keyword || '')}" placeholder="${esc(L(s, 'Title or artist', '歌曲名 / 歌手'))}" data-act="modal-text-input" data-field="keyword">
        <button type="button" class="m3-cpill selected" data-act="lyrics-do-search">${esc(L(s, 'Search', '搜索'))}</button>
      </div>${statusRow}${failToggle}`;

      const previewHtmlInner = offlineFail
        ? `<div style="color:var(--muted);font-size:13px;padding:14px 4px">${esc(L(s, 'Select a result to preview it.', '选择一个结果查看歌词预览。'))}</div>`
        : candidatePreviewHtml(shownSel, s);
      const listHtmlInner = offlineFail
        ? `<div class="muted" style="padding:26px 12px;text-align:center;font-size:13px">${esc(L(s, 'No results. Try a different keyword.', '没有搜索结果，可以换一个关键词。'))}</div>`
        : listItems;

      let bodyInner = '';
      if (wide) {
        bodyInner = `${searchTop}<div style="display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:6px"><div style="max-height:40vh;overflow-y:auto">${listHtmlInner}</div><div style="max-height:40vh;overflow-y:auto;padding:10px 12px;border-radius:12px;background:var(--bg);font-size:12.5px">${previewHtmlInner}</div></div>`;
      } else {
        bodyInner = `${U.seg([{ value: 'candidates', label: `${L(s, 'Candidates', '候选')} (${shownHits.length})` }, { value: 'preview', label: L(s, 'Preview', '预览') }], tab, 'lyrics-ls-tab', {}, 'seg-full').replace('class="seg seg-full"', 'class="seg seg-full" style="width:100%;margin-bottom:8px"')}
          ${tab === 'candidates' ? `${searchTop}<div style="max-height:34vh;overflow-y:auto">${listHtmlInner}</div>` : `<div style="max-height:46vh;overflow-y:auto;padding:10px 12px;border-radius:12px;background:var(--surface);font-size:13px;line-height:1.6">${previewHtmlInner}</div>`}`;
      }

      return frame(s, {
        title: L(s, 'Lyrics search', '歌词搜索'), sheet: true,
        body: bodyInner,
        footer: `<button type="button" class="m3-sel-text-btn" data-act="close-sheet" style="color:var(--muted)">${esc(L(s, 'Cancel', '取消'))}</button>${tab === 'preview' || wide ? `<button type="button" class="m3-cpill selected" style="height:38px;padding:0 20px" data-act="lyrics-apply-candidate" data-val="${shownSel ? shownSel.id : ''}" ${shownSel ? '' : 'disabled'}>${esc(L(s, 'Use this version', '使用这个版本'))}</button>` : `<button type="button" class="m3-cpill tonal" style="height:36px" data-act="lyrics-ls-tab" data-val="preview" ${shownSel ? '' : 'disabled'}>${esc(L(s, 'Preview', '预览'))}</button>`}`,
      });
    }

    // PC Baseline (narrow stacked, 460-500px) vs PC R1 (L760 two-column 候选/预览 side by side)
    if (isR1(s)) {
      const twoCol = window.innerWidth >= 700;
      const narrowTab = m.previewTab || 'candidates';
      const listHtml = hits.length ? hits.map((h, i) => {
        const sel = selCand && h.id === selCand.id;
        return `<div class="ls-cand-item ${sel ? 'selected' : ''}" data-act="lyrics-pick-candidate" data-val="${h.id}" data-cand-key="${esc((h.title + ' ' + h.artist + ' ' + h.providerName).toLowerCase())}" style="padding:8px 10px;border-radius:8px;cursor:pointer;border:1px solid ${sel ? 'var(--accent)' : 'transparent'};background:${sel ? 'var(--accent-soft)' : 'var(--surface)'};margin-bottom:5px">
          <div class="row-between"><span class="ellip" style="font-size:12.5px;font-weight:600">${esc(h.title)}${h.tag ? `<span class="muted" style="font-weight:400">${esc(h.tag)}</span>` : ''}</span>${sel ? icon('check', { px: 14, color: 'var(--accent)' }) : ''}</div>
          <div class="muted" style="font-size:11px;margin-top:2px">${esc(h.artist)} · ${fmtDur(h.duration)} · ${esc(h.providerName)}</div>
        </div>`;
      }).join('') : `<div class="muted" style="padding:20px 8px;text-align:center;font-size:12px">${esc(L(s, 'No results. Try a different keyword.', '没有搜索结果，可以换一个关键词。'))}</div>`;

      const searchBox = `<div class="row gap8" style="margin-bottom:4px">
        <input type="text" class="pc-field-input grow" style="height:32px" value="${esc(m.keyword || '')}" placeholder="${esc(L(s, 'Title or artist', '歌名或歌手'))}" data-act="modal-text-input" data-field="keyword">
        <button type="button" class="btn btn-primary btn-sm" data-act="lyrics-do-search" style="height:32px">${esc(L(s, 'Search', '搜索'))}</button>
      </div>${providerStatusRow(s, true)}`;

      const listCol = `<div style="max-height:320px;overflow-y:auto;padding-right:4px">${listHtml}</div>`;
      const prevCol = `<div style="max-height:320px;overflow-y:auto;padding:12px 14px;border-radius:10px;background:var(--bg);border:1px solid var(--border);min-height:200px">
        ${selCand ? `<div class="row-between" style="margin-bottom:8px;padding-bottom:6px;border-bottom:1px solid var(--border)"><div class="ellip b12" style="font-weight:600">${esc(selCand.title)}</div><span class="tag ${selCand.plain ? 'neutral' : ''}">${esc(selCand.providerName)}</span></div>` : ''}
        ${candidatePreviewHtml(selCand, s)}</div>`;

      const body = `${searchBox}${twoCol
        ? `<div style="display:grid;grid-template-columns:minmax(240px, 1fr) minmax(0, 1.25fr);gap:14px;margin-top:4px">${listCol}${prevCol}</div>`
        : `${U.seg([{ value: 'candidates', label: `${L(s, 'Candidates', '候选')} (${hits.length})` }, { value: 'preview', label: L(s, 'Preview', '预览') }], narrowTab, 'lyrics-ls-tab')}<div style="margin-top:8px">${narrowTab === 'candidates' ? listCol : prevCol}</div>`}`;
      return frame(s, {
        title: L(s, 'Lyrics search', '歌词搜索'), size: twoCol ? 'L' : 'M',
        subtitle: tr ? `${tr.title} · ${tr.artist}` : '',
        body, footer: `${cancelBtn(s)}${primaryBtn(L(s, 'Use this version', '使用这个版本'), 'lyrics-apply-candidate', { disabled: !selCand, attrs: ` data-val="${selCand ? selCand.id : ''}"` })}`,
      });
    }

    // PC Baseline narrow stacked modal
    const listHtml = hits.length ? hits.map((h, i) => {
      const sel = i === selIdx;
      return `<div class="pc-modal-list-item ${sel ? 'sel' : ''}" data-act="lyrics-pick-candidate" data-val="${h.id}" style="flex-wrap:wrap">
        <span class="grow ellip">${esc(h.title)}${h.tag ? `<span class="muted">${esc(h.tag)}</span>` : ''}</span>
        ${i === 0 && tr && !D.parseLyrics(tr.lyrics || '').empty ? `<span class="tag neutral">${esc(L(s, 'In use', '使用中'))}</span>` : ''}
        <span class="muted" style="font-size:10.5px;width:100%">${esc(h.artist)} · ${fmtDur(h.duration)} · ${esc(h.providerName)}</span>
      </div>`;
    }).join('') : `<div class="muted" style="padding:14px;text-align:center;font-size:12px">${esc(L(s, 'No results. Try a different keyword.', '没有搜索结果，可以换一个关键词。'))}</div>`;

    return frame(s, {
      title: L(s, 'Lyrics search', '歌词搜索'), size: 'L',
      body: `<div class="row-between" style="font-size:11.5px;margin-bottom:4px"><span class="muted">${esc(L(s, 'Song', '歌曲'))}</span><span class="ellip muted" style="max-width:270px">${esc(tr ? tr.title : '')}</span></div>
        <div class="row gap6" style="margin:4px 0 6px"><input type="text" class="pc-field-input grow" style="height:30px" value="${esc(m.keyword || '')}" placeholder="${esc(L(s, 'Title or artist', '歌名或歌手'))}" data-act="modal-text-input" data-field="keyword"><button type="button" class="btn btn-primary btn-sm" data-act="lyrics-do-search" style="height:30px">${esc(L(s, 'Search', '搜索'))}</button></div>
        ${providerStatusRow(s)}
        <div class="pc-modal-list" style="max-height:170px">${listHtml}</div>
        <div style="margin-top:10px;font-size:11.5px;font-weight:600;color:var(--muted);margin-bottom:4px">${esc(L(s, 'Preview', '预览'))} ${selCand ? '· ' + esc(selCand.providerName) : ''}</div>
        <div style="height:145px;overflow-y:auto;border:1px solid var(--border);border-radius:6px;background:var(--bg);padding:8px 10px">${candidatePreviewHtml(selCand, s)}</div>`,
      footer: `${primaryBtn(L(s, 'Use this version', '使用这个版本'), 'lyrics-apply-candidate', { disabled: !selCand, attrs: ` data-val="${selCand ? selCand.id : ''}"`, kind: 'primary' })}${cancelBtn(s)}`,
    });
  }

  // ---- Sleep timer & speed ----
  function renderSleepModal(s, m) {
    const isAct = s.sleep.active;
    const remTxt = isAct
      ? (s.sleep.mode === 'tracks' ? `${L(s, 'Stops after', '剩余')} ${s.sleep.tracksLeft} ${L(s, 'songs', '首后停止')}` : `${L(s, 'Time remaining:', '剩余时间：')} <b class="js-remaining-text">${fmtDur(Math.max(0, s.sleep.remainingSec))}</b>`)
      : '';
    const closeAct = 'close-modal';
    const h = m.hours != null ? m.hours : 0, mm = m.minutes != null ? m.minutes : 15, songs = m.songs != null ? m.songs : 15;
    const mode = m.mode || 'time';

    const stepper = (label, field, val, unit) => `<div class="row-between" style="margin:8px 0;gap:12px">
      <span style="font-size:13px">${esc(label)}</span>
      <div class="row gap6">
        ${U.iconBtn({ icon: 'minus', size: 28, act: 'sleep-step-num', data: { field, delta: -1 } })}
        <input type="number" min="0" max="999" value="${val}" data-act="sleep-field-change" data-field="${field}" class="pc-field-input mono" style="width:64px;text-align:center;height:30px">
        ${U.iconBtn({ icon: 'add', size: 28, act: 'sleep-step-num', data: { field, delta: 1 } })}
        <span class="muted" style="font-size:12px;width:20px">${esc(unit)}</span>
      </div>
    </div>`;

    const presets = (s.sleep.lastPresets || [{ h: 1, m: 30 }, { h: 0, m: 15 }]).slice(0, 5);
    const body = `${isAct ? `<div style="padding:9px 12px;border-radius:8px;background:var(--accent-soft);color:var(--accent);font-size:12.5px;margin-bottom:12px" class="row-between"><span>${remTxt}</span><button type="button" class="btn btn-sm btn-tonal" data-act="sleep-stop">${esc(L(s, 'Stop timer', '停止计时'))}</button></div>` : ''}
      <div class="row gap6" style="margin-bottom:8px">
        ${isAndroid(s) ? `<button type="button" class="m3-cpill ${mode === 'time' ? 'selected' : ''}" data-act="sleep-mode" data-val="time">${esc(L(s, 'After time', '按时长'))}</button><button type="button" class="m3-cpill ${mode === 'tracks' ? 'selected' : ''}" data-act="sleep-mode" data-val="tracks">${esc(L(s, 'After songs', '按曲目数'))}</button>`
          : U.seg([{ value: 'time', label: L(s, 'After time', '按时长') }, { value: 'tracks', label: L(s, 'After N songs', '按歌曲数') }], mode, 'sleep-mode')}
      </div>
      ${mode === 'time'
        ? `${stepper(L(s, 'Hours', '小时'), 'hours', h, L(s, 'hr', '小时'))}${stepper(L(s, 'Minutes', '分钟'), 'minutes', mm, L(s, 'min', '分钟'))}
          <div class="row gap6 wrap" style="margin:8px 0">${presets.map((p, i) => `<button type="button" class="${isAndroid(s) ? 'm3-cpill' : 'chip'}" style="height:26px;font-size:11.5px" data-act="sleep-preset-time" data-h="${p.h}" data-m="${p.m}">${p.h}:${String(p.m).padStart(2, '0')}</button>`).join('')}</div>
          ${!isAndroid(s) ? `<div class="muted" style="font-size:10.5px">${esc(L(s, 'The target adds 1 second to the request.', '目标版本会额外加 1 秒。'))}</div>` : ''}`
        : `${stepper(L(s, 'Songs', '曲目数'), 'songs', songs, '')}<div class="row gap6 wrap" style="margin:8px 0">${[5, 10, 15, 20, 30].map((n) => `<button type="button" class="${isAndroid(s) ? 'm3-cpill' : 'chip'}" style="height:26px;font-size:11.5px" data-act="sleep-preset-tracks" data-val="${n}">${n}</button>`).join('')}</div>`}
      <div class="${isAndroid(s) ? 'm3-set-switch-row' : 'pc-set-row'}" style="min-height:34px;padding:6px 0">
        <span>${esc(isAndroid(s) ? L(s, 'Stop after the current track', '等当前曲目结束后停止') : L(s, 'Wait until the current song ends', '等待当前歌曲播完'))}</span>
        ${U.switchHtml(!!m.waitEnd, 'sleep-toggle-opt', { opt: 'waitEnd' })}
      </div>
      <div class="${isAndroid(s) ? 'm3-set-switch-row' : 'pc-set-row'}" style="min-height:34px;padding:6px 0">
        <span>${esc(isAndroid(s) ? L(s, 'Fade out before stopping', '停止前淡出') : L(s, 'Gradually fade out the last song', '最后一首歌曲逐渐淡出'))}</span>
        ${U.switchHtml(!!m.fade, 'sleep-toggle-opt', { opt: 'fade' })}
      </div>
      ${isAndroid(s) ? `<div class="muted" style="font-size:11.5px;margin-top:8px;line-height:1.5">${esc(L(s, 'The timer runs in the playback service, so it keeps working with the screen off.', '定时器在播放服务中运行，息屏后仍会继续计时。'))}</div>` : `<div class="muted" style="font-size:10px;margin-top:6px">${esc(L(s, 'The target remembers the last five times and song counts.', '目标版本会记住最近五次时长与歌曲数。'))}</div>`}`;

    const foot = isAndroid(s)
      ? `<button type="button" class="m3-sel-text-btn" data-act="${closeAct}" style="color:var(--muted)">${esc(L(s, 'Close', '关闭'))}</button><button type="button" class="m3-cpill selected" style="height:36px;padding:0 20px" data-act="sleep-start">${esc(L(s, 'Start', '开始'))}</button>`
      : `${btnPlain(s, L(s, 'Start timer', '开始计时'), 'sleep-start', true, 'primary')}${cancelBtn(s)}`;
    return frame(s, { title: L(s, 'Sleep timer', '睡眠定时'), body, footer: foot, size: 'S', dialogStyle: isAndroid(s) && !isR1(s), sheet: isAndroid(s) && isR1(s) });
  }

  function renderSpeedModal(s, m) {
    const v = m.value != null ? m.value : s.speed;
    const chips = [0.5, 0.75, 0.9, 1, 1.25, 1.5, 2].map((x) => `<button type="button" class="${isAndroid(s) ? 'm3-cpill' : 'chip'} ${Math.abs(v - x) < 0.005 ? 'selected' : ''}" style="height:27px;font-size:11.5px" data-act="speed-preset-chip" data-val="${x}">${x.toFixed(2)}×</button>`).join('');
    const body = `${!isAndroid(s) ? `<div class="muted" style="font-size:11px;margin-bottom:6px">${esc(L(s, 'Pitch follows the speed in this desktop build.', '此桌面版本中音调会随速度变化。'))}</div>` : ''}
      <div style="display:flex;align-items:center;gap:12px;margin:8px 0">
        ${U.rangeHtml({ value: v, min: 0.5, max: 3, step: 0.01, act: 'speed-draft', label: 'speed', cls: 'grow' })}
        <b class="mono accent js-speed-draft-val" id="modal-speed-val" style="width:52px;text-align:right">${Number(v).toFixed(2)}×</b>
      </div>
      <input type="range" id="modal-speed-range" class="sr-only" value="${v}" min="0.5" max="3" step="0.01" tabindex="-1" aria-hidden="true">
      <div class="row wrap gap6" style="margin-top:10px">${chips}</div>`;
    const foot = isAndroid(s)
      ? `<button type="button" class="m3-sel-text-btn" data-act="speed-preset-chip" data-val="1" style="color:var(--muted);margin-right:auto">${esc(L(s, 'Reset to 1.00×', '恢复 1.00×'))}</button><button type="button" class="m3-sel-text-btn" data-act="close-modal" style="color:var(--accent)">${esc(L(s, 'Cancel', '取消'))}</button><button type="button" class="m3-sel-text-btn" data-act="apply-speed" style="color:var(--accent)">${esc(L(s, 'Done', '完成'))}</button>`
      : `${btnPlain(s, L(s, 'Reset to 1.00×', '恢复 1.00×'), 'speed-preset-chip', true, 'ghost').replace('data-act="speed-preset-chip"', 'data-act="speed-preset-chip" data-val="1"')}${btnPlain(s, L(s, 'Apply', '应用'), 'apply-speed', true, 'primary')}${cancelBtn(s)}`;
    return frame(s, { title: L(s, 'Play speed', '播放速度'), body, footer: foot, size: 'S', dialogStyle: isAndroid(s) && !isR1(s), sheet: isAndroid(s) && isR1(s) });
  }

  // ---- Delete song ----
  function renderDeleteSong(s, m) {
    const tr = Store.track(m.key) || Store.currentTrack();
    const df = !!m.deleteFile;
    const title = L(s, 'Delete song', '删除歌曲');
    if (isR1(s)) {
      // Two mutually exclusive option cards.
      const optCard = (val, iconName, t1, t2, danger) => {
        const sel = (val === 'file') === df;
        return `<div data-act="pick-delete-mode" data-val="${val}" role="radio" aria-checked="${sel}" style="cursor:pointer;display:flex;gap:11px;align-items:flex-start;padding:12px 13px;border-radius:12px;border:1.5px solid ${sel ? (danger ? 'var(--danger)' : 'var(--accent)') : 'var(--border)'};background:${sel ? (danger ? 'rgba(228,80,80,.08)' : 'var(--accent-soft)') : 'var(--surface-hi)'};margin-bottom:9px">
          <span class="r1-check ${sel ? 'on' : ''}" style="margin-top:2px;width:19px;height:19px;${sel && danger ? 'background:var(--danger);border-color:var(--danger)' : ''}">${sel ? icon('check', { px: 12, color: danger ? '#fff' : 'var(--on-accent)' }) : ''}</span>
          <div class="grow"><div class="row gap6" style="font-weight:600;font-size:13.5px;color:${danger && sel ? 'var(--danger)' : 'var(--text)'}">${icon(iconName, { px: 16 })}<span>${esc(t1)}</span></div><div class="muted" style="font-size:12px;line-height:1.5;margin-top:4px">${esc(t2)}</div></div>
        </div>`;
      };
      const body = `<div style="font-weight:600;font-size:14px;margin-bottom:2px">${esc(tr ? tr.title : '')}</div>
        <div class="muted" style="font-size:12px;margin-bottom:12px">${esc(tr ? `${tr.artist} · ${tr.album}` : '')}</div>
        ${optCard('keep', 'folder', L(s, 'Keep file, remove from library', '保留文件，仅从曲库移除'), L(s, 'File stays on disk; auto-scans skip it. Restore anytime in Settings → Data.', '文件保留在磁盘上，自动扫描不会再次加入；可在「设置 → 数据备份」恢复。'), false)}
        ${optCard('file', 'trash', L(s, 'Delete local file permanently', '永久删除本地文件'), L(s, isAndroid(s) ? 'The local file will be permanently deleted and cannot be recovered. The system will ask you to confirm.' : 'The local file will be permanently deleted and cannot be recovered.', isAndroid(s) ? '将永久删除本地文件，无法恢复。确认后系统会再次要求确认。' : '将永久删除本地文件，无法恢复。'), true)}`;
      const confirmLbl = df ? L(s, 'Delete file', '永久删除') : L(s, 'Remove', '移除');
      const foot = isAndroid(s)
        ? `<button type="button" class="m3-sel-text-btn" data-act="close-modal" style="color:var(--muted)">${esc(L(s, 'Cancel', '取消'))}</button><button type="button" class="m3-cpill" style="height:38px;padding:0 20px;background:${df ? 'var(--danger)' : 'var(--accent)'};color:${df ? '#fff' : 'var(--on-accent)'}" data-act="confirm-delete-song">${esc(confirmLbl)}</button>`
        : `${btnPlain(s, confirmLbl, 'confirm-delete-song', true, df ? 'danger' : 'primary')}${cancelBtn(s)}`;
      return frame(s, { title, body, footer: foot, size: 'S', dialogStyle: isAndroid(s), sheet: false });
    }

    const warn = df
      ? L(s, 'The local file will be permanently deleted and cannot be recovered.', '将永久删除本地文件，无法恢复。') + (isAndroid(s) ? L(s, ' The system will ask you to confirm.', '确认后系统会再次要求确认。') : '')
      : L(s, 'The file stays on disk and automatic scans skip it; restore it in Settings → Data.', isAndroid(s) ? '不删除本地文件；自动扫描不会再次加入，可在 设置 → 数据 中恢复。' : '不删除本地文件；自动扫描不会再次加入，可在 设置 → 数据 中恢复。');
    const body = `${isAndroid(s) ? '' : `<div style="font-size:13px;font-weight:600">${esc(tr ? tr.title : '')}</div><div class="muted" style="font-size:11.5px;margin:2px 0 10px">${esc(tr ? `${tr.artist} · ${tr.album}` : '')}</div>`}
      <label class="row gap8" style="cursor:pointer;font-size:13px;padding:4px 0" data-act="toggle-delete-file-flag"><span style="width:18px;height:18px;border-radius:4px;border:1.5px solid ${df ? 'var(--accent)' : 'var(--border-strong)'};background:${df ? 'var(--accent)' : 'transparent'};display:inline-flex;align-items:center;justify-content:center;color:var(--on-accent)">${df ? icon('check', { px: 12 }) : ''}</span><b>${esc(L(s, 'Also delete local file', '同时删除本地文件'))}</b></label>
      <div style="margin-top:10px;font-size:12px;line-height:1.6;color:${df ? 'var(--danger)' : 'var(--muted)'}">${esc(warn)}</div>`;
    const foot = isAndroid(s)
      ? `<button type="button" class="m3-sel-text-btn" data-act="close-modal" style="color:var(--accent)">${esc(L(s, 'Cancel', '取消'))}</button><button type="button" class="m3-sel-text-btn" data-act="confirm-delete-song" style="color:var(--danger)">${esc(df ? L(s, 'Delete', '删除') : L(s, 'Remove', '移除'))}</button>`
      : `${btnPlain(s, df ? L(s, 'Delete', '删除') : L(s, 'Remove', '移除'), 'confirm-delete-song', true, 'primary')}${cancelBtn(s)}`;
    return frame(s, { title, body, footer: foot, size: 'S', dialogStyle: isAndroid(s) });
  }

  // ---- Quark link modal (PC Baseline native modal; R1 sheet/modal) ----
  function renderQuarkModal(s, m) {
    const steps = L(s, '1. Search in your browser and open the song\'s page.\n2. Right-click “下载歌曲” and copy its link, then paste it below (or paste a pan.quark.cn link directly).', '1. 在浏览器中搜索并进入歌曲详情页。\n2. 右键「下载歌曲」复制链接，粘贴到下方（也可直接粘贴 pan.quark.cn 分享链接）。');
    const kw = m.keyword || '';
    const inp = m.input || '';
    const body = `<div class="muted" style="white-space:pre-line;font-size:11.5px;line-height:1.6">${esc(steps)}</div>
      <div class="pc-field-label" style="margin-top:10px">${esc(L(s, 'Song name / artist', '歌名 / 歌手'))}</div>
      <div class="row gap6">
        <input type="text" id="quark-keyword-field" class="pc-field-input grow" style="height:32px" value="${esc(kw)}" placeholder="${esc(L(s, 'Song name / artist', '歌名 / 歌手'))}" data-act="quark-keyword-live">
        <button type="button" class="btn btn-primary btn-sm" data-act="quark-search-browser-demo" style="height:32px;white-space:nowrap">${esc(L(s, 'Search in browser', '在浏览器中搜索'))}</button>
      </div>
      ${m.showBrowserUrl ? `<div class="row-between" style="margin-top:6px;padding:6px 10px;border-radius:6px;background:var(--accent-soft);font-size:11px;color:var(--accent)"><span class="mono ellip">${esc(m.showBrowserUrl)}</span><span class="tag neutral" style="flex:none">未打开</span></div>` : ''}
      <div class="pc-field-label" style="margin-top:12px">${esc(L(s, 'Paste download or Quark link', '粘贴下载链接或夸克链接'))}</div>
      <div class="row gap6">
        <input type="text" class="pc-field-input mono grow" style="height:32px;font-size:11px" value="${esc(inp)}" placeholder="https://www.gequbao.com/dp/… 或 https://pan.quark.cn/s/…" data-act="quark-input-live">
        <button type="button" class="btn btn-ghost btn-sm" data-act="quark-modal-sample" style="height:32px;white-space:nowrap" title="填入示例 /dp/ 链接">${esc(L(s, 'Sample', '示例'))}</button>
      </div>
      <div id="quark-parse-result">${Store.renderQuarkResultHtml(inp, s.lang)}</div>
      <div class="muted" style="font-size:10.5px;line-height:1.55;margin-top:12px">${esc(L(s, 'Links come from a third-party site. Download only music you have the right to access.', '链接来自第三方网站，请仅下载和使用自己有版权或已获授权的音乐。'))}${isR1(s) ? esc(L(s, ' Only opens an external browser/app when you explicitly tap Open or Search.', ' 仅当你主动点击「在浏览器中搜索」或「打开」时才会访问外部应用。')) : ''}</div>`;
    const foot = isAndroid(s) ? `<button type="button" class="m3-sel-text-btn" data-act="${isR1(s) ? 'close-sheet' : 'close-modal'}" style="color:var(--accent)">${esc(L(s, 'Close', '关闭'))}</button>` : `${cancelBtn(s, L(s, 'Close', '关闭'))}`;
    return frame(s, { title: L(s, 'Quark netdisk links', '夸克网盘链接'), body, footer: foot, size: isR1(s) ? 'M' : 'M', sheet: isAndroid(s) && isR1(s), dialogStyle: isAndroid(s) && !isR1(s) });
  }

  // ---- PC duplicates / missing / about / shortcuts ----
  function renderDuplicatesModal(s) {
    const groups = Store.groupsDuplicates ? Store.groupsDuplicates() : [];
    const body = `<div class="muted" style="font-size:11.5px;line-height:1.55;margin-bottom:8px">${esc(L(s, 'Groups share a normalised title and artist with a similar length. The best copy is marked Keep. Lilt only reports duplicates; it never deletes files.', '分组依据是规范化后的标题、艺术家与相近时长。最佳副本标记为“保留”。Lilt 只报告重复，不会删除文件。'))}</div>
      ${!groups.length ? `<div class="b12">${esc(L(s, 'No duplicate songs found.', '没有找到重复歌曲。'))}</div>` : `<div class="muted b11" style="margin-bottom:8px">${groups.length} ${esc(L(s, 'duplicate groups', '组重复'))} · ${groups.reduce((a, g) => a + g.length, 0)} ${esc(L(s, 'files', '个文件'))}</div>`}
      <div style="max-height:330px;overflow-y:auto;display:flex;flex-direction:column;gap:8px">${groups.map((g) => `<div style="background:var(--surface-hi);border-radius:10px;padding:10px 12px">
        ${g.map((t, i) => `<div style="padding:6px 0;${i ? 'border-top:1px solid var(--border);margin-top:6px;padding-top:10px' : ''}">
          <div class="row-between"><b class="b12">${esc(t.title)}</b>${i === 0 ? `<span class="tag">${esc(L(s, 'KEEP', '保留'))}</span>` : ''}</div>
          <div class="muted b11">${esc(t.artist)} · ${esc(t.album)}</div>
          <div class="mono faint" style="font-size:9.5px;margin-top:3px;word-break:break-all">${esc(t.format)} · ${fmtDur(t.duration)} · ${(t.size / 1048576).toFixed(2)} MB · ${esc(t.pcPath)}</div>
          <div class="row gap6" style="margin-top:6px">${btnPlain(s, L(s, 'Play', '播放'), 'play-track-context', true, 'ghost', ` data-key="${esc(t.id)}" data-list="${g.map((x) => x.id).join(',')}" data-pos="${i}"`)}${btnPlain(s, L(s, 'Show', '打开'), 'locate-file-demo', true, 'text')}</div>
        </div>`).join('')}
      </div>`).join('')}</div>`;
    return frame(s, { title: L(s, 'Duplicate songs', '重复歌曲'), body, footer: btnPlain(s, L(s, 'Close', '关闭'), 'close-modal', true, 'primary'), size: isR1(s) ? 'M' : 'L' });
  }

  function renderMissingModal(s) {
    const list = s.missingEntries;
    const body = `<div class="muted" style="font-size:11.5px;line-height:1.55;margin-bottom:10px">${esc(L(s, 'Playlists and saved song data keep their place when a file moves. Choose the new file to reconnect it; audio files are never changed.', '文件移动后，歌单和歌曲数据仍会保留。选择新文件即可重新关联；不会修改音频文件本身。'))}</div>
      ${!list.length ? `<div class="b12">${esc(L(s, 'No missing files. Everything in the library resolves.', '没有失效文件，曲库中的引用都能找到。'))}</div>` : `<div style="max-height:330px;overflow-y:auto;display:flex;flex-direction:column;gap:8px">${list.map((m) => `<div style="background:var(--surface-hi);border-radius:10px;padding:10px 12px">
        <div class="row-between"><b class="b12">${esc(m.title)}</b></div>
        <div class="mono faint" style="font-size:9.5px;margin-top:2px">${esc(m.path || m.key)}</div>
        <div class="muted" style="font-size:11px;margin-top:5px">${esc(L(s, 'Playlists', '歌单'))} · ${esc(L(s, 'Favourite', '收藏'))} · ${m.playCount || 0} ${esc(L(s, 'plays', '次播放'))} · ${m.bookmarks || 0} ${esc(L(s, 'bookmarks', '个书签'))} · ${esc(L(s, 'Lyrics', '歌词'))}</div>
        <div style="margin-top:8px;text-align:right">${btnPlain(s, L(s, 'Locate…', '定位…'), 'open-relink-missing', true, 'ghost', ` data-mid="${esc(m.id)}"`)}</div>
      </div>`).join('')}</div>`}`;
    return frame(s, { title: L(s, 'Missing files', '失效文件'), body, footer: btnPlain(s, L(s, 'Close', '关闭'), 'close-modal', true, 'primary'), size: isR1(s) ? 'M' : 'L' });
  }

  function renderRelinkModal(s, m) {
    const item = s.missingEntries.find((x) => x.id === m.missingId) || s.missingEntries[0];
    if (!item) return renderMissingModal(s);
    const q = (m.relinkQuery || '').trim().toLowerCase();
    const list = Store.visibleTracks().filter((t) => !q || (t.title + t.artist + t.displayName).toLowerCase().includes(q)).slice(0, 30);
    const body = `<div class="muted" style="font-size:12px;line-height:1.55;margin-bottom:10px">${esc(L(s, `Choose the song that replaces “${item.title}”. Playlists, queues and saved data move to the new file.`, `选择替代“${item.title}”的歌曲。歌单、队列和保存的数据会转移到新文件。`))}</div>
      <input type="text" class="${isAndroid(s) ? 'm3-tf' : 'pc-field-input'}" style="width:100%;height:34px;margin-bottom:8px" value="${esc(m.relinkQuery || '')}" placeholder="${esc(L(s, 'Search the library', '搜索曲库'))}" data-act="modal-text-input" data-field="relinkQuery">
      <div id="relink-list-slot" style="max-height:260px;overflow-y:auto;background:${isAndroid(s) ? 'transparent' : 'var(--bg)'};border-radius:8px">${relinkListHtml(s, item, list)}</div>`;
    const foot = isAndroid(s) ? `<button type="button" class="m3-sel-text-btn" data-act="close-modal" style="color:var(--accent)">${esc(L(s, 'Cancel', '取消'))}</button>` : cancelBtn(s);
    return frame(s, { title: L(s, 'Choose the replacement', '选择替代文件'), body, footer: foot, size: 'M', dialogStyle: isAndroid(s) && !isR1(s), sheet: isAndroid(s) && isR1(s) });
  }

  function relinkListHtml(s, item, list) {
    if (!list.length) return `<div class="muted" style="padding:14px;text-align:center;font-size:12px">${esc(L(s, 'No songs match that search.', '没有匹配的歌曲。'))}</div>`;
    return list.map((t) => `<div class="m3-alert-list-item" style="padding:8px 8px;border-bottom:1px solid var(--border)" data-act="relink-choose" data-key="${esc(t.id)}" data-mid="${esc(item.id)}">
      ${U.coverHtml(t, { size: 32, radius: 6, mode: isAndroid(s) ? 'android' : 'pc' })}
      <div class="grow" style="min-width:0"><div class="ellip" style="font-size:13px;font-weight:500">${esc(t.title)}</div><div class="muted ellip" style="font-size:11px">${esc(t.artist)} · ${esc(t.album)}</div></div>
      <span class="accent b11">${esc(L(s, 'Relink', '关联'))}</span>
    </div>`).join('');
  }

  function renderAboutModal(s) {
    const st = s.updateState || 'idle';
    let stTxt = '';
    if (st === 'checking') stTxt = L(s, 'Checking GitHub Releases…', '正在检查 GitHub Releases…');
    else if (st === 'latest') stTxt = L(s, 'You are up to date. Latest release: 0.2.6', '已是最新版本。最新发布：0.2.6');
    else if (st === 'error') stTxt = L(s, 'Update check failed: offline prototype (network disabled)', '检查更新失败：离线原型（未发起网络请求）');
    const body = `<div style="font-size:15px;font-weight:700">Lilt 0.2.6</div>
      <div class="divider" style="margin:12px 0"></div>
      <div class="b12" style="font-weight:600">${esc(L(s, 'Updates', '检查更新'))}</div>
      <div class="muted" style="font-size:11px;margin-top:4px">${esc(L(s, 'Current version', '当前版本'))}: 0.2.6</div>
      ${stTxt ? `<div class="${st === 'error' ? 'danger' : 'accent'}" style="font-size:11.5px;margin-top:6px">${esc(stTxt)}</div>` : ''}
      <div class="row gap8 wrap" style="margin-top:10px;align-items:center">
        <button type="button" class="btn btn-primary btn-sm" data-act="check-updates-modal" style="height:28px">${icon('refresh', { px: 13 })}<span>${esc(L(s, 'Check for updates', '检查更新'))}</span></button>
        <span class="mono accent ellip" style="font-size:10px">https://github.com/Colorful-black1/Lilt/releases</span>
      </div>
      <div class="muted" style="font-size:10px;margin-top:8px">${esc(L(s, 'Simulated locally; prototype never contacts GitHub.', '本地模拟状态机，原型不会向 GitHub 发起请求。'))}</div>`;
    return frame(s, { title: L(s, 'About Lilt', '关于 Lilt'), body, footer: btnPlain(s, L(s, 'Close', '关闭'), 'close-modal', true, 'ghost'), size: 'S' });
  }

  function renderShortcutsModal(s) {
    const local = [['Space', 'Play / pause', '播放 / 暂停'], ['Ctrl + →', 'Next track', '下一首'], ['Ctrl + ←', 'Previous track', '上一首'], ['Ctrl + F', 'Search', '搜索'], ['Esc', 'Close a panel', '关闭面板']];
    const global = [['Ctrl + Alt + Space', 'Play / pause', '播放 / 暂停'], ['Ctrl + Alt + →', 'Next track', '下一首'], ['Ctrl + Alt + ←', 'Previous track', '上一首'], ['Ctrl + Alt + ↑ / ↓', 'Volume ±5%', '音量 ±5%'], ['Ctrl + Alt + L', 'Desktop lyrics', '桌面歌词']];
    const row = ([k, en, zh]) => `<div class="pc-shortcut-row"><span class="mono accent" style="font-size:11.5px">${esc(k)}</span><span>${esc(L(s, en, zh))}</span></div>`;
    return frame(s, {
      title: L(s, 'Keyboard shortcuts', '键盘快捷键'),
      body: `${local.map(row).join('')}<div class="muted" style="font-size:10.5px;margin:12px 0 4px">${esc(L(s, 'Global shortcuts, also while Lilt is in the tray', '全局快捷键，Lilt 在托盘后台时同样有效'))}</div>${global.map(row).join('')}`,
      footer: btnPlain(s, L(s, 'Close', '关闭'), 'close-modal', true, 'primary'), size: isR1(s) ? 'M' : 'S',
    });
  }

  function renderTagEditorModal(s, m) {
    const keys = m.keys && m.keys.length ? m.keys : [s.currentId];
    const tr = Store.track(keys[0]);
    const multi = keys.length > 1;
    const v = (k) => (tr && (!multi || tr[k] != null) && !multi ? tr[k] : (tr && !multi ? tr[k] : ''));
    const field = (id, label, val) => `<label style="display:flex;flex-direction:column;gap:4px;font-size:11px;color:var(--muted)"><span>${esc(label)}</span><input id="${id}" class="pc-field-input" value="${esc(val == null ? '' : val)}" style="height:30px;font-size:12px;color:var(--text)"></label>`;
    const body = `<div class="muted" style="font-size:10.5px;margin-bottom:10px">${keys.length} ${esc(L(s, 'song(s). Empty fields are left unchanged.', '首歌曲。留空的字段不会改动。'))}</div>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px 12px">
        ${field('tag-field-title', L(s, 'Title', '标题'), tr ? tr.title : '')}
        ${field('tag-field-artist', L(s, 'Artist', '艺术家'), tr ? tr.artist : '')}
        ${field('tag-field-album', L(s, 'Album', '专辑'), tr ? tr.album : '')}
        ${field('tag-field-genre', L(s, 'Genre', '流派'), tr ? tr.genre : '')}
        ${field('tag-field-year', L(s, 'Year', '年份'), tr ? tr.year : '')}
        ${field('tag-field-track', L(s, 'Track', '音轨号'), tr ? tr.track : '')}
      </div>
      <div class="row-between" style="margin-top:12px"><span class="muted b12">${esc(L(s, 'Cover', '封面'))}</span><div class="row gap6">${btnPlain(s, L(s, 'Choose image', '选择图片'), 'tag-cover-demo', true, 'ghost')}${btnPlain(s, L(s, 'Clear', '清除'), 'tag-cover-clear', true, 'text')}</div></div>`;
    return frame(s, { title: L(s, 'Edit tags', '编辑标签'), body, footer: `${btnPlain(s, L(s, 'Save tags', '保存标签'), 'save-tags-modal', true, 'primary')}${cancelBtn(s)}`, size: isR1(s) ? 'M' : 'M' });
  }

  function renderLyricsEditorModal(s, m) {
    const key = m.key || s.currentId;
    const tr = Store.track(key);
    const text = m.text != null ? m.text : (tr ? tr.lyrics || '' : '');
    const doc = D.parseLyrics(text);
    return frame(s, {
      title: L(s, 'Edit lyrics', '编辑歌词'), size: 'M',
      body: `<div class="muted" style="font-size:11px;line-height:1.5;margin-bottom:8px">${esc(L(s, 'Plain text or LRC with [mm:ss.xx] timestamps. Saved in the Lyrics subfolder beside the audio.', '支持纯文本或带 [mm:ss.xx] 时间轴的 LRC，保存到音频所在文件夹的 Lyrics 子目录。'))}</div>
        <textarea id="lyrics-editor-textarea" data-act="lyrics-draft-input" class="pc-field-input" style="width:100%;height:290px;padding:9px;font-family:Consolas,'Microsoft YaHei',monospace;font-size:11.5px;line-height:1.45" spellcheck="false">${esc(text)}</textarea>
        <div class="muted js-lrc-stats" style="font-size:10.5px;margin-top:6px">${doc.timed ? `${doc.lines.length} ${esc(L(s, 'timed lines', '行带时间'))}` : esc(L(s, 'Plain text', '纯文本'))}</div>`,
      footer: `${btnPlain(s, L(s, 'Save lyrics', '保存歌词'), 'save-lyrics-modal', true, 'primary')}${cancelBtn(s)}`,
    });
  }

  function renderBookmarkModal(s, m) {
    const pos = m.position != null ? m.position : s.position;
    const body = `<div class="muted" style="font-size:11.5px;margin-bottom:8px">${esc(L(s, 'Saved at the current moment, if this is the playing song.', '如果这是正在播放的歌曲，将记录当前时间点。'))} <b class="mono accent">${fmtDur(pos)}</b></div>
      <div class="pc-field-label">${esc(L(s, 'Note', '笔记'))}</div>
      <input type="text" id="bookmark-note-input" class="${isAndroid(s) ? 'm3-tf' : 'pc-field-input'}" value="${esc(m.note || '')}" placeholder="${esc(L(s, 'Note (optional)', '备注（可选）'))}" data-act="modal-text-input" data-field="note" style="width:100%;height:34px">`;
    const foot = isAndroid(s)
      ? `<button type="button" class="m3-sel-text-btn" data-act="close-modal" style="color:var(--accent)">${esc(L(s, 'Cancel', '取消'))}</button><button type="button" class="m3-sel-text-btn" data-act="save-bookmark" style="color:var(--accent)">${esc(L(s, 'Save', '保存'))}</button>`
      : `${btnPlain(s, L(s, 'Save', '保存'), 'save-bookmark', true, 'primary')}${cancelBtn(s)}`;
    return frame(s, { title: isAndroid(s) ? L(s, `Add bookmark at ${fmtDur(pos)}`, `在 ${fmtDur(pos)} 添加书签`) : L(s, 'Bookmark or note', '书签或笔记'), body, footer: foot, size: 'S', dialogStyle: isAndroid(s) && !isR1(s), sheet: isAndroid(s) && isR1(s) && !!m.forceSheet });
  }

  function renderColorPickerModal(s, m) {
    const hex = m.colorHex || '#7CFC00';
    const rgb = D.hexRgb(hex);
    const swatches = ['#7CFC00', '#EAA574', '#FFFFFF', '#87CEEB', '#E8323C', '#DEBB6E', '#B4A4F4', '#8ECDB4'];
    const body = `<div style="display:flex;flex-direction:column;align-items:center;gap:12px;padding:6px 0">
      <div style="width:100%;border-radius:14px;background:#16120F;padding:14px;text-align:center;font-weight:700;font-size:20px;color:${esc(hex)}">晚风穿过空荡的站台</div>
      <input type="color" value="${esc(hex)}" data-act="color-native-pick" style="width:80px;height:42px;border:none;background:transparent;cursor:pointer">
      <div class="row gap8 wrap" style="justify-content:center">${swatches.map((c) => `<button type="button" data-act="color-preset-pick" data-val="${c}" style="width:30px;height:30px;border-radius:50%;background:${c};border:2px solid ${c.toLowerCase() === hex.toLowerCase() ? '#fff' : 'transparent'}" aria-label="${c}"></button>`).join('')}</div>
      <div class="mono muted b12">${esc(hex.toUpperCase())}</div>
    </div>`;
    return frame(s, {
      title: L(s, 'Lyric color', '歌词颜色'), body,
      footer: `${cancelBtn(s)}<button type="button" class="${isAndroid(s) ? 'm3-cpill selected' : 'btn btn-primary'}" data-act="color-save" style="${isAndroid(s) ? 'height:36px;padding:0 20px' : ''}">${esc(L(s, 'Use color', '使用此颜色'))}</button>`,
      size: 'S', dialogStyle: isAndroid(s),
    });
  }

  // ---- Generic Modal Dispatcher ----
  function renderModal(s, m) {
    switch (m.kind) {
      case 'new-playlist': case 'rename-playlist': case 'new-queue': case 'rename-queue': case 'save-queue':
        return renderNamePrompt(s, m);
      case 'add-to-playlist': return renderAddToPlaylistModal(s, m);
      case 'add-songs-to-playlist': return renderAddSongsToPlaylist(s, m, false);
      case 'lyrics-search': return renderLyricsSearch(s, m);
      case 'sleep-timer': return renderSleepModal(s, m);
      case 'speed': return renderSpeedModal(s, m);
      case 'delete-song': return renderDeleteSong(s, m);
      case 'quark-link': return renderQuarkModal(s, m);
      case 'duplicates': return renderDuplicatesModal(s);
      case 'missing': return renderMissingModal(s);
      case 'relink-missing': return renderRelinkModal(s, m);
      case 'about': return renderAboutModal(s);
      case 'shortcuts': return renderShortcutsModal(s);
      case 'tag-editor': return renderTagEditorModal(s, m);
      case 'lyrics-editor': return renderLyricsEditorModal(s, m);
      case 'bookmark': return renderBookmarkModal(s, m);
      case 'color-picker': return renderColorPickerModal(s, m);
      case 'load-queue-from-playlist': {
        const items = s.playlists.map((p) => `<div class="${isAndroid(s) ? 'm3-alert-list-item' : 'pc-modal-list-item'}" data-act="load-playlist-into-queue-confirm" data-pid="${p.id}" data-val="${p.id}" style="cursor:pointer;padding:9px 10px"><span class="grow">${esc(p.name)} · ${esc(D.tracksLabel(p.songs.length, s.lang))}</span></div>`).join('') || `<div class="muted b12" style="padding:10px">${esc(L(s, 'No playlists to load.', '没有可装载的歌单。'))}</div>`;
        return frame(s, {
          title: L(s, 'Load a playlist', '装载歌单'),
          body: `<div class="muted" style="font-size:11.5px;margin-bottom:8px">${esc(L(s, "The queue's current name-conflict setting decides merge or replace.", '按设置中的同名策略合并或替换。'))}</div><div class="pc-modal-list" style="border:none;background:transparent">${items}</div>`,
          footer: cancelBtn(s), size: 'M', dialogStyle: isAndroid(s) && !isR1(s), sheet: isAndroid(s) && isR1(s),
        });
      }
      case 'confirm': {
        const body = `<div style="white-space:pre-line;line-height:1.6;font-size:${isAndroid(s) ? '14px' : '12px'};color:${isAndroid(s) ? 'var(--text)' : 'var(--muted)'}">${esc(m.body || '')}</div>`;
        const foot = isAndroid(s)
          ? `<button type="button" class="m3-sel-text-btn" data-act="close-modal" style="color:var(--accent)">${esc(L(s, 'Cancel', '取消'))}</button><button type="button" class="m3-sel-text-btn" data-act="run-confirmed-action" style="color:${m.confirmKind === 'danger' ? 'var(--danger)' : 'var(--accent)'}">${esc(m.confirmLabel || L(s, 'Confirm', '确定'))}</button>`
          : `${btnPlain(s, m.confirmLabel || L(s, 'Confirm', '确认'), 'run-confirmed-action', true, m.confirmKind === 'danger' ? 'danger' : 'primary')}${cancelBtn(s)}`;
        return frame(s, { title: m.title || L(s, 'Confirm', '确认'), body, footer: foot, size: 'S', dialogStyle: isAndroid(s) && !isR1(s) });
      }
      case 'overlay-permission-hint': {
        return frame(s, {
          title: L(s, 'Allow display over other apps', '需要悬浮窗权限'),
          body: `<div style="font-size:13px;line-height:1.6">${esc(L(s, 'To show floating lyrics, allow Lilt to display over other apps in system settings. Your music never leaves this permission scope.', '要在其他应用上层显示悬浮歌词，请在系统设置中允许 Lilt 显示在其他应用上层。'))}</div>`,
          footer: `${cancelBtn(s)}${primaryBtn(L(s, 'Grant', '去授权'), 'grant-overlay-permission', { kind: 'primary' })}`,
          dialogStyle: isAndroid(s) && !isR1(s), size: 'S',
        });
      }
      default:
        return frame(s, { title: m.kind, body: `<div class="muted">Unknown modal kind: ${esc(m.kind)}</div>`, footer: cancelBtn(s), size: 'S' });
    }
  }

  // ---- Bottom Sheets ----
  function renderQueueSheetBody(s, st) {
    const editing = !!st.editing;
    const qIds = s.queueIds;
    const tr = Store.currentTrack();
    const rows = qIds.map((id, i) => {
      const t = Store.track(id);
      if (!t) return '';
      const isCur = t.id === s.currentId;
      return `<div class="m3-sheet-qrow ${isCur ? 'cur' : ''}">
        ${U.coverHtml(t, { size: 40, radius: 8, mode: 'android' })}
        <div class="grow" style="min-width:0" data-act="${editing ? '' : 'qs-play-index'}" data-idx="${i}" style="cursor:${editing ? 'default' : 'pointer'}">
          <div class="ellip" style="font-size:14.5px;font-weight:${isCur ? 600 : 500};color:${isCur ? 'var(--accent)' : 'var(--text)'}">${esc(t.title)}</div>
          <div class="muted ellip" style="font-size:12px;margin-top:1px">${esc(t.artist)}</div>
        </div>
        ${editing
          ? `<div class="row">
              <button type="button" class="m3-icon-btn" style="width:38px;height:38px" data-act="qs-move" data-idx="${i}" data-dir="-1" ${i === 0 ? 'disabled' : ''} aria-label="${esc(L(s, 'Move up', '上移'))}">${icon('arrowUp', { style: 'm3', px: 20 })}</button>
              <button type="button" class="m3-icon-btn" style="width:38px;height:38px" data-act="qs-move" data-idx="${i}" data-dir="1" ${i === qIds.length - 1 ? 'disabled' : ''} aria-label="${esc(L(s, 'Move down', '下移'))}">${icon('arrowDown', { style: 'm3', px: 20 })}</button>
              <button type="button" class="m3-icon-btn" style="width:38px;height:38px" data-act="qs-remove" data-idx="${i}" aria-label="${esc(L(s, 'Remove from queue', '从队列移除'))}">${icon('close', { style: 'm3', px: 20, color: 'var(--muted)' })}</button>
            </div>`
          : `${isCur ? `<span class="tag">${esc(L(s, 'Playing', '当前'))}</span>` : ''}<button type="button" class="m3-icon-btn" style="width:40px;height:40px" data-act="qs-remove" data-idx="${i}" aria-label="${esc(L(s, 'Remove from queue', '从队列移除'))}">${icon('trash', { style: 'm3', px: 19, color: 'var(--muted)' })}</button>`}
      </div>`;
    }).join('');

    const empty = !qIds.length ? U.emptyState({ android: true, title: L(s, 'The queue is empty', '队列为空'), body: L(s, 'Play a song to build a queue.', '播放一首歌来建立队列。') }) : '';
    return {
      body: `<div style="max-height:48vh;overflow-y:auto">${rows || empty}</div>`,
      footLeft: `<div class="row gap4 wrap">${m3TextBtn(s, L(s, 'Save as queue', '保存为队列'), 'open-save-queue-prompt')}${m3TextBtn(s, L(s, 'Manage queues', '管理队列'), 'qs-open-queues')}</div>`,
      editLabel: editing ? L(s, 'Done', '完成') : L(s, 'Edit', '编辑'),
    };
  }

  function m3TextBtn(s, label, act, data = {}) {
    return `<button type="button" class="m3-sel-text-btn" data-act="${esc(act)}"${U.dataAttrs(data)} style="font-size:13px;padding:8px 10px;color:var(--accent)">${esc(label)}</button>`;
  }

  // R1 Tools bottom sheet — aggregates ALL baseline PlayerScreen overflow items + quick actions.
  function renderToolsSheet(s, st) {
    const tr = Store.currentTrack();
    const abA = s.abA != null, abB = s.abB != null;
    const item = (iconName, label, act, opts = {}) => `<div class="r1-tool-row" data-act="${act}"${U.dataAttrs(opts.data || {})} role="button" style="display:flex;align-items:center;gap:14px;padding:11px 4px;min-height:48px;cursor:${opts.disabled ? 'default' : 'pointer'};border-bottom:1px solid var(--border);${opts.disabled ? 'opacity:.4;' : ''}">
      <span style="width:26px;display:flex;justify-content:center;color:${opts.danger ? 'var(--danger)' : (opts.active ? 'var(--accent)' : 'var(--muted)')}">${icon(iconName, { style: 'm3', px: 22 })}</span>
      <div class="grow" style="min-width:0"><div style="font-size:14.5px;color:${opts.danger ? 'var(--danger)' : 'var(--text)'}">${esc(label)}</div>${opts.sub ? `<div class="muted" style="font-size:11.5px;margin-top:2px">${esc(opts.sub)}</div>` : ''}</div>
      ${opts.trailing != null ? `<span class="accent" style="font-size:12.5px;font-weight:600">${esc(opts.trailing)}</span>` : icon('chevronRight', { style: 'm3', px: 20, color: 'var(--muted)' })}
    </div>`;
    const switchItem = (iconName, label, on, act, sub) => `<div class="r1-tool-row" style="display:flex;align-items:center;gap:14px;padding:10px 4px;min-height:48px;border-bottom:1px solid var(--border)">
      <span style="width:26px;display:flex;justify-content:center;color:${on ? 'var(--accent)' : 'var(--muted)'}">${icon(iconName, { style: 'm3', px: 22 })}</span>
      <div class="grow" style="min-width:0"><div style="font-size:14.5px">${esc(label)}</div>${sub ? `<div class="muted" style="font-size:11.5px;margin-top:2px">${esc(sub)}</div>` : ''}</div>
      ${U.switchHtml(on, act)}
    </div>`;

    const has = !!tr;
    const hasQ = s.queueIds.length > 0;
    const abSummary = abA && abB ? `A-B ${fmtDur(s.abA)} – ${fmtDur(s.abB)}` : abA ? `A ${fmtDur(s.abA)} · ${L(s, 'set B', '待设 B')}` : '';

    return frame(s, {
      title: L(s, 'Playback tools', '音效与工具'), sheet: true,
      subtitle: tr ? tr.title : '',
      body: `
        <div class="m3-section-title" style="padding-left:0;padding-top:2px"><span>${esc(L(s, 'Sound & playback', '声音与播放'))}</span></div>
        ${item('equalizer', L(s, 'Equalizer', '均衡器'), 'close-sheet-then-eq', { active: s.eq.enabled, trailing: s.eq.enabled ? L(s, 'On', '开') : L(s, 'Off', '关') })}
        ${item('speed', L(s, 'Playback speed', '播放速度'), 'tools-open-speed', { trailing: `${Number(s.speed).toFixed(2)}×` })}
        ${item('timer', L(s, 'Sleep timer', '睡眠定时'), 'tools-open-sleep', { active: s.sleep.active, trailing: s.sleep.active ? (s.sleep.mode === 'tracks' ? `${s.sleep.tracksLeft}${L(s, ' songs', ' 首')}` : fmtDur(Math.max(0, s.sleep.remainingSec))) : '' })}

        <div class="m3-section-title" style="padding-left:0"><span>${esc(L(s, 'Loops & stops', '循环与停止'))}</span></div>
        ${item('repeat', abA ? L(s, 'Move A to here', '将 A 移到当前位置') : L(s, 'Set A for A-B loop', '设置 A-B 循环的 A 点'), 'ab-mark-a-close', { disabled: !has, active: abA, trailing: abSummary })}
        ${item('locate', L(s, 'Set B for A-B loop', '设置 A-B 循环的 B 点'), 'ab-mark-b-close', { disabled: !abA, active: abA && !abB })}
        ${abA ? item('close', L(s, 'Clear A-B loop', '清除 A-B 循环'), 'ab-clear-close', { active: true }) : ''}
        ${switchItem('stopCircle', L(s, 'Stop after this song', '本曲结束后停止'), s.stopAfter, 'tools-toggle-stop-after', s.stopAfter ? L(s, 'Pause when current track ends', '当前曲目播完后暂停') : '')}

        <div class="m3-section-title" style="padding-left:0"><span>${esc(L(s, 'Lyrics & bookmarks', '歌词与书签'))}</span></div>
        ${item('lyrics', L(s, 'Lyrics', '歌词'), 'close-sheet-then-lyrics-view', { disabled: !has })}
        ${item('edit', L(s, 'Edit lyrics', '编辑歌词'), 'close-sheet-then-lyrics-edit', { disabled: !has })}
        ${item('search', L(s, 'Lyrics search', '歌词搜索'), 'close-sheet-then-lyrics-search', { disabled: !has })}
        ${item('bookmark', L(s, 'Add bookmark', '添加书签'), 'tools-add-bookmark', { disabled: !has, sub: fmtDur(s.position) })}
        ${switchItem('desktopLyrics', L(s, 'Floating lyrics', '悬浮歌词'), s.floatingLyrics, 'toggle-floating-lyrics', s.floatingLyricsLocked ? L(s, 'Locked', '已锁定') : '')}

        <div class="m3-section-title" style="padding-left:0"><span>${esc(L(s, 'Queues, playlists & tags', '队列、歌单与标签'))}</span></div>
        ${item('queue', L(s, 'Save as named queue', '存为命名队列'), 'tools-save-queue', { disabled: !hasQ, sub: hasQ ? `${s.queueIds.length} ${L(s, 'tracks', '首')}` : '' })}
        ${item('playlistAdd', L(s, 'Add to playlist', '加入歌单'), 'tools-add-to-playlist', { disabled: !has })}
        ${item('tag', L(s, 'Edit tags', '编辑标签'), 'close-sheet-then-tags', { disabled: !has })}
        ${item('link', L(s, 'Get Quark netdisk link', '夸克网盘链接'), 'tools-quark-link', { disabled: false })}

        <div class="m3-section-title" style="padding-left:0"><span>${esc(L(s, 'Danger zone', '危险操作'))}</span></div>
        ${item('trash', L(s, 'Delete', '删除歌曲'), 'close-sheet-then-delete-song', { danger: true, disabled: !has })}
        <div style="height:10px"></div>
      `,
      footer: `<button type="button" class="m3-cpill" style="height:38px;padding:0 20px;margin-left:auto" data-act="close-sheet">${esc(L(s, 'Close', '关闭'))}</button>`,
    });
  }

  function renderSheet(s, st) {
    if (st.kind === 'queue') {
      const { body, footLeft, editLabel } = renderQueueSheetBody(s, st);
      return `<div class="sheet-scrim" data-act="scrim-click" data-scrim="close">
        <div class="sheet-card" role="dialog" aria-modal="true" aria-label="${esc(L(s, 'Playback queue', '播放队列'))}">
          <div class="sheet-handle" data-act="close-sheet"></div>
          <div class="sheet-head">
            <div class="grow"><div>${esc(L(s, 'Playback queue', '播放队列'))}</div><div class="muted" style="font-size:12px;font-weight:400;margin-top:2px">${s.queueIds.length === 1 ? L(s, '1 track', '1 首') : L(s, `${s.queueIds.length} tracks`, `${s.queueIds.length} 首`)}</div></div>
            <button type="button" class="m3-sel-text-btn" data-act="queue-sheet-toggle-edit" ${s.queueIds.length ? '' : 'disabled'} style="font-size:14px;color:var(--accent);margin-right:4px">${esc(editLabel)}</button>
            <button type="button" class="m3-icon-btn" style="width:36px;height:36px" data-act="close-sheet" aria-label="${esc(L(s, 'Close', '关闭'))}">${icon('close', { style: 'm3', px: 20 })}</button>
          </div>
          <div class="sheet-body">${body}</div>
          <div class="sheet-foot" style="justify-content:space-between;padding-bottom:calc(14px + 0px)">${footLeft}<button type="button" class="m3-icon-btn" style="width:36px;height:36px" data-act="close-sheet" aria-label="Close">${icon('chevronDown', { style: 'm3', px: 20, color: 'var(--muted)' })}</button></div>
        </div>
      </div>`;
    }
    if (st.kind === 'add-to-playlist') {
      const { body, footer } = renderAddToPlaylistBody(s, st, true);
      return frame(s, { title: st.keys && st.keys.length > 1 ? L(s, `Add ${st.keys.length} songs to`, `将 ${st.keys.length} 首歌曲添加到`) : L(s, 'Add to', '添加到'), body, footer, size: 'M', sheet: true });
    }
    if (st.kind === 'add-songs') return renderAddSongsToPlaylist(s, st, true);
    if (st.kind === 'tools') return renderToolsSheet(s, st);
    if (st.kind === 'lyrics-search') {
      const pseudo = Object.assign({ kind: 'lyrics-search' }, st);
      const html = renderLyricsSearch(s, pseudo);
      return html;
    }
    if (st.kind === 'quark-link') {
      return renderQuarkModal(s, Object.assign({ kind: 'quark-link' }, st));
    }
    if (st.kind === 'sleep-timer') return renderSleepModal(s, Object.assign({ kind: 'sleep-timer' }, st));
    if (st.kind === 'speed') return renderSpeedModal(s, Object.assign({ kind: 'speed' }, st));
    return renderModal(s, st);
  }

  // ---- Menus ----
  function menuItem(label, act, o = {}) {
    const dis = o.disabled ? ' disabled' : '';
    return `<button type="button" class="menu-item ${o.danger ? 'danger' : ''}" data-act="${esc(act)}"${U.dataAttrs(o.data || {})} ${dis} style="${o.disabled ? 'opacity:.4;' : ''}${o.color ? 'color:' + o.color + ';' : ''}">
      ${o.icon ? `<span style="width:20px;display:flex;justify-content:center">${icon(o.icon, { style: o.android ? 'm3' : 'line', px: 18, filled: o.filled })}</span>` : ''}
      <span class="grow ellip">${esc(label)}</span>
      ${o.trailing ? `<span class="muted" style="font-size:11px;margin-left:auto">${esc(o.trailing)}</span>` : ''}
    </button>`;
  }
  const sep = () => `<div class="menu-sep divider" style="margin:4px 6px"></div>`;

  function renderMenu(s, m) {
    let items = '';
    const android = isAndroid(s), r1 = isR1(s);

    if (m.kind === 'song-row') {
      const tr = Store.track(m.key);
      if (!tr) return '';
      const inPlaylist = (m.ctx || '').startsWith('playlist') || m.ctx === 'playlist';
      const inQueue = m.ctx === 'queue-detail' || m.ctx === 'live-queue' || m.ctx === 'queue';
      if (android && !r1) {
        // Exact Components.kt DropdownMenu item set & order.
        items = menuItem(L(s, 'Play next', '下一首播放'), 'play-next-key', { data: { key: tr.id } })
          + menuItem(L(s, 'Add to queue', '加入队列'), 'add-to-queue', { data: { keys: tr.id } })
          + menuItem(L(s, 'Add to playlist', '加入歌单'), 'open-add-to-playlist', { data: { keys: tr.id } })
          + menuItem(L(s, 'Edit tags', '编辑标签'), 'open-tag-editor', { icon: 'edit', android: true, data: { key: tr.id } })
          + menuItem(L(s, 'Delete', '删除'), 'delete-song-prompt', { icon: 'trash', android: true, danger: true, data: { key: tr.id } });
        if (inPlaylist || inQueue) {
          items += menuItem(L(s, 'Remove', '移除'), inPlaylist ? 'remove-from-playlist-item' : 'remove-from-queue-item', { icon: 'trash', android: true, data: { key: tr.id, pid: m.ctxId, ctxid: m.ctxId, qid: m.ctxId, idx: 0 } });
        }
      } else {
        items = menuItem(L(s, 'Play now', '立即播放'), 'menu-play-now', { icon: 'play', data: { key: tr.id } })
          + menuItem(L(s, 'Play next', '下一首播放'), 'play-next-key', { icon: 'playlistPlay', data: { key: tr.id } })
          + menuItem(L(s, 'Add to queue', '加入队列'), 'add-to-queue', { icon: 'queue', data: { keys: tr.id } })
          + sep()
          + menuItem(L(s, 'Add to playlist', '加入歌单'), 'open-add-to-playlist', { icon: 'listMusic', data: { keys: tr.id } })
          + menuItem(tr.favorite ? L(s, 'Remove favorite', '取消收藏') : L(s, 'Favorite', '收藏'), 'toggle-favorite', { icon: 'heart', filled: tr.favorite, color: tr.favorite ? D.FAV_RED : '', data: { key: tr.id } })
          + menuItem(L(s, 'Edit tags', '编辑标签'), 'open-tag-editor', { icon: 'tag', data: { key: tr.id } })
          + menuItem(L(s, 'Add bookmark', '添加书签'), 'open-bookmark-modal', { icon: 'bookmark', data: { key: tr.id } })
          + sep()
          + menuItem(L(s, 'Go to album', '查看专辑'), 'menu-go-album', { icon: 'disc', data: { album: tr.album, artist: tr.artist } })
          + menuItem(L(s, 'Go to folder', '查看文件夹'), 'menu-go-folder', { icon: 'folder', data: { path: tr.folder } });
        if (inPlaylist) items += menuItem(L(s, 'Remove from playlist', '从歌单移除'), 'remove-from-playlist-item', { icon: 'close', data: { key: tr.id, pid: m.ctxId } });
        if (inQueue && r1) items += menuItem(L(s, 'Remove from queue', '从队列移除'), 'menu-remove-live-queue-key', { icon: 'close', data: { key: tr.id } });
        items += sep() + menuItem(L(s, 'Delete', '删除'), 'delete-song-prompt', { icon: 'trash', danger: true, data: { key: tr.id } });
      }
    } else if (m.kind === 'sort') {
      const fav = s.platform === 'pc' ? (s.route === 'favorites' || s.navParams.favoritesSort) : (s.libraryTabAndroid === 'favorites' || s.homeSectionAndroid === 'Favorites');
      const curSort = android ? (fav ? s.favoriteSortAndroid : s.librarySortAndroid) : (fav ? s.pcFavSort : s.pcSort);
      const curDesc = android ? (fav ? s.favoriteSortDescAndroid : s.librarySortDescAndroid) : (fav ? s.pcFavSortDesc : s.pcSortDesc);
      items = D.SORT_MODES.map((sm) => {
        const on = curSort === sm;
        const label = D.sortLabel(sm, s.lang, fav);
        const arrow = on ? (curDesc ? '↓' : '↑') : '';
        return `<button type="button" class="menu-item" data-act="sort-menu-pick" data-val="${sm}" style="font-weight:${on ? 600 : 400};color:${on ? 'var(--accent)' : 'var(--text)'}">
          <span style="width:18px;display:flex">${on ? icon('check', { px: 15, color: 'var(--accent)' }) : ''}</span>
          <span class="grow">${esc(label)}</span>
          ${arrow ? `<span class="mono accent" style="margin-left:12px">${arrow}</span>` : ''}
        </button>`;
      }).join('');
      items += sep() + menuItem(curDesc ? L(s, 'Descending', '降序') : L(s, 'Ascending', '升序'), 'toggle-sort-dir', { icon: curDesc ? 'arrowDown' : 'arrowUp' });
    } else if (m.kind === 'theme') {
      const packs = D.THEME_PACKS;
      items = packs.map((p) => `<button type="button" class="menu-item" data-act="set-pack" data-val="${p.id}" style="color:${s.pack === p.id ? 'var(--accent)' : 'var(--text)'}"><span style="width:18px;display:flex">${s.pack === p.id ? icon('check', { px: 14, color: 'var(--accent)' }) : ''}</span><span>${esc(D.packLabel(p.id, s.lang))}</span></button>`).join('');
      items += sep() + `<div style="font-size:10px;color:var(--faint);padding:3px 10px">${esc(L(s, 'Classic light / dark', '原味明暗模式'))}</div>`;
      const modes = [['light', 'Light', '浅色'], ['dark', 'Dark', '深色'], ['black', 'Black', '纯黑'], ['day_night', 'Day/Night', '昼夜'], ['system', 'System', '跟随系统']];
      items += modes.map(([id, en, zh]) => {
        const on = s.pack === 'classic' && s.theme === id;
        return `<button type="button" class="menu-item" data-act="set-theme-mode" data-val="${id}" style="color:${on ? 'var(--accent)' : 'var(--text)'}"><span style="width:18px;display:flex">${on ? icon('check', { px: 14, color: 'var(--accent)' }) : ''}</span><span>${esc(L(s, en, zh))}</span></button>`;
      }).join('');
    } else if (m.kind === 'player-overflow') {
      // Exact 14-item PlayerScreen overflow list on Android Baseline; R1 uses Tools sheet (also support opening menu).
      const tr = Store.currentTrack();
      const has = !!tr, hasQ = s.queueIds.length > 0;
      items = menuItem(L(s, 'Add bookmark', '添加书签'), 'menu-close-then-open-bookmark', { icon: 'bookmark', android: true, disabled: !has })
        + menuItem(L(s, 'Lyrics', '歌词'), 'menu-close-then-lyrics-view', { icon: 'lyrics', android: true, disabled: !has })
        + menuItem(L(s, 'Edit lyrics', '编辑歌词'), 'menu-close-then-lyrics-edit', { icon: 'edit', android: true, disabled: !has })
        + menuItem(L(s, 'Delete', '删除'), 'delete-song-prompt', { icon: 'trash', android: true, danger: true, disabled: !has, data: { key: s.currentId } })
        + sep()
        + menuItem(s.abA != null ? L(s, 'Move A to here', '将 A 移到当前位置') : L(s, 'Set A for A-B loop', '设置 A-B 循环的 A 点'), 'ab-mark-a', { disabled: !has })
        + menuItem(L(s, 'Set B for A-B loop', '设置 A-B 循环的 B 点'), 'ab-mark-b', { disabled: s.abA == null })
        + (s.abA != null && s.abB != null ? menuItem(L(s, 'Clear A-B loop', '清除 A-B 循环'), 'ab-clear', { danger: false }) : '')
        + menuItem(s.stopAfter ? L(s, 'Stop after this song: on', '本曲结束后停止：开') : L(s, 'Stop after this song', '本曲结束后停止'), 'toggle-stop-after', { icon: 'stopCircle', android: true })
        + sep()
        + menuItem(L(s, 'Sleep timer', '睡眠定时'), 'menu-close-then-sleep', { icon: 'timer', android: true })
        + menuItem(L(s, 'Playback speed', '播放速度'), 'menu-close-then-speed', { icon: 'speed', android: true })
        + menuItem(L(s, 'Equalizer', '均衡器'), 'menu-close-then-eq', { icon: 'equalizer', android: true })
        + menuItem(L(s, 'Save as named queue', '存为命名队列'), 'menu-close-then-save-queue', { icon: 'queue', android: true, disabled: !hasQ })
        + menuItem(L(s, 'Add to playlist', '加入歌单'), 'menu-close-then-add-to-pl', { icon: 'playlistAdd', android: true, disabled: !has, data: { keys: s.currentId } })
        + menuItem(L(s, 'Edit tags', '编辑标签'), 'menu-close-then-tags', { icon: 'edit', android: true, disabled: !has });
    } else if (m.kind === 'playlist-overflow') {
      items = menuItem(L(s, 'Rename', '重命名'), 'open-rename-playlist', { icon: 'edit', android: true, data: { id: m.id } })
        + menuItem(L(s, 'Export M3U', '导出 M3U'), 'export-m3u-toast', { icon: 'download', android: true })
        + menuItem(L(s, 'Delete', '删除'), 'delete-playlist-confirm', { icon: 'trash', android: true, danger: true, data: { val: m.id, id: m.id } });
      if (m.id) items = menuItem(L(s, 'Add songs', '添加歌曲'), 'open-add-songs', { icon: 'playlistAdd', android: true, data: { pid: m.id } }) + items;
    } else if (m.kind === 'queue-card' || m.kind === 'queue-overflow') {
      items = menuItem(L(s, 'Rename queue', '重命名队列'), 'open-rename-queue', { icon: 'edit', android: android, data: { id: m.id, qid: m.id } })
        + (!android || r1 ? menuItem(L(s, 'Load a playlist', '装载歌单'), 'load-playlist-into-queue-prompt', { icon: 'playlists', data: { qid: m.id } }) : '')
        + menuItem(L(s, 'Export M3U', '导出 M3U'), 'export-m3u-toast', { icon: 'download', android: android })
        + menuItem(L(s, 'Delete queue', '删除队列'), 'delete-queue-confirm', { icon: 'trash', danger: true, data: { val: m.id, id: m.id } });
    }

    return `<div class="ctx-menu ${android ? 'm3-menu' : ''}" role="menu" data-menu-kind="${esc(m.kind)}" data-rect-right="${m.rect ? m.rect.right : ''}">${items}</div>`;
  }

  // Popovers (lyrics offset calibration & PC volume popup)
  function renderPopovers(s) {
    let html = '';
    const tr = Store.currentTrack();
    if (s.lyricsOffsetPopover && tr) {
      const off = tr.lyricsOffsetMs || 0;
      html += `<div class="popover-float" style="position:absolute;left:50%;bottom:${s.platform === 'android' ? '208px' : '124px'};transform:translateX(-50%);z-index:230;width:340px;max-width:92vw;background:var(--surface);border:1px solid var(--border-strong);border-radius:14px;padding:14px 16px;box-shadow:0 16px 40px rgba(0,0,0,.45)" role="dialog" aria-label="歌词偏移校准">
        <div class="row-between"><b class="b13">${esc(L(s, 'Lyrics offset', '歌词偏移校准'))}</b><button type="button" class="icon-btn" data-act="close-popovers" style="width:26px;height:26px">${icon('close', { px: 15 })}</button></div>
        <div class="muted b11" style="margin:4px 0 8px">${esc(L(s, 'Positive delays lyrics; negative advances them. Saved per song.', '正值延后歌词，负值提前；每首歌单独保存。'))}</div>
        <div class="row gap8"><input type="range" class="lilt-range grow" min="-1000" max="1000" step="10" value="${off}" style="--fill:${((off + 1000) / 20).toFixed(1)}%" data-act="lrc-offset-slider" data-key="${esc(tr.id)}"><b class="mono accent js-offset-label" style="width:66px;text-align:right">${off > 0 ? '+' : ''}${off} ms</b></div>
        <div class="row gap6 wrap" style="margin-top:8px;justify-content:center">${[-500, -100, -10, 10, 100, 500].map((v) => `<button type="button" class="chip" style="height:26px;padding:0 9px;font-size:11px" data-act="lyrics-offset-keep-open" data-val="${v}" data-key="${esc(tr.id)}">${v > 0 ? '+' : ''}${v}</button>`).join('')}<button type="button" class="btn btn-tonal btn-sm" data-act="lyrics-offset-reset" data-key="${esc(tr.id)}">${esc(L(s, 'Reset', '重置'))}</button></div>
      </div>`;
    }
    if (s.volumePopup && s.platform === 'pc') {
      const pct = Math.round((s.muted ? 0 : s.volume) * 100);
      html += `<div class="popover-float" style="position:absolute;right:14px;bottom:70px;z-index:230;width:210px;background:var(--surface);border:1px solid var(--border-strong);border-radius:10px;padding:12px 14px;box-shadow:0 12px 32px rgba(0,0,0,.4)">
        <div class="row-between b11" style="margin-bottom:6px"><span>${esc(L(s, 'Volume', '音量'))}</span><b class="mono accent js-vol-label">${pct}%</b></div>
        <div class="row gap8">${icon('volume', { px: 16, color: 'var(--muted)' })}<input type="range" class="lilt-range grow" min="0" max="100" value="${pct}" style="--fill:${pct}%" data-act="volume-change"></div>
      </div>`;
    }
    return html;
  }

  function renderOverlay(s) {
    // sheet content inside #overlay already has .sheet-scrim; modal has .modal-scrim; menu has .ctx-menu
    const out = [];
    if (s.sheet) out.push(renderSheet(s, s.sheet));
    if (s.modal) out.push(renderModal(s, s.modal));
    if (s.menu) {
      const mh = renderMenu(s, s.menu);
      out.push(`<div style="position:absolute;inset:0;pointer-events:none"><div style="pointer-events:auto;position:absolute;inset:0" data-act="menu-backdrop" style="background:transparent">${''}</div>${mh}</div>`);
    }
    const pop = renderPopovers(s);
    if (pop) out.push(pop);
    return out.join('');
  }

  // Ensure .ctx-menu is directly positionable (positionMenus sets left/top on .ctx-menu)
  function renderOverlayClean(s) {
    const out = [];
    if (s.sheet) out.push(renderSheet(s, s.sheet));
    if (s.modal) out.push(renderModal(s, s.modal));
    if (s.menu) out.push(renderMenu(s, s.menu));
    const pop = renderPopovers(s);
    if (pop) out.push(pop);
    return out.join('');
  }

  Store.setOverlayRenderer(renderOverlayClean);

  // Patch align right handling for menus anchored via rect (positionMenus reads s.menu.rect and align)
  // Also allow 'menu-backdrop' invisible click catcher behind menus via wrapper (added below in click handling).
  const origRenderOverlayClean = renderOverlayClean;
  Store.setOverlayRenderer(function (s) {
    if (!s.menu) return origRenderOverlayClean(s);
    const mh = renderMenu(s, s.menu);
    const rest = [];
    if (s.sheet) rest.push(renderSheet(s, s.sheet));
    if (s.modal) rest.push(renderModal(s, s.modal));
    const pop = renderPopovers(s);
    if (pop) rest.push(pop);
    // Wrap menu + transparent click catcher so clicking outside closes menu without hitting underlying controls.
    return `<div class="menu-layer-wrap" style="position:absolute;inset:0;z-index:240">
      <div data-act="close-menu" style="position:absolute;inset:0;background:transparent"></div>
      <div class="menu-pos-anchor" style="position:static">${mh}</div>
      ${rest.join('')}
    </div>`;
  });

  // Extra menu handling in store.positionMenus: make sure .ctx-menu inside .menu-pos-anchor is position:absolute.
  // (CSS .ctx-menu already position:absolute.)

  // ---- Dialog & menu action handlers (registered as core so both designs/platforms use them) ----
  Store.registerActions({
    'open-add-songs-modal-generic': (el, ev, s) => {
      const pid = Number(el.dataset.pid || el.dataset.id || s.navParams.detailId);
      if (s.design === 'r1' && s.platform === 'android') Store.openSheet('add-songs', { playlistId: pid, query: '', selected: [] });
      else { s.modal = { kind: 'add-songs-to-playlist', playlistId: pid, query: '', selected: [] }; Store.render({ overlayOnly: true }); }
    },
    'open-add-songs': (el, ev, s) => {
      const pid = Number(el.dataset.pid || el.dataset.id || s.navParams.detailId);
      if (s.design === 'r1' && s.platform === 'android') Store.openSheet('add-songs', { playlistId: pid, query: '', selected: [] });
      else { s.modal = { kind: 'add-songs-to-playlist', playlistId: pid, query: '', selected: [] }; Store.render({ overlayOnly: true }); }
    },
    'open-save-queue-prompt': (el, ev, s) => {
      s.sheet = null; s.menu = null;
      Store.openModal('save-queue', { name: L(s, 'Queue', '队列') });
    },
    'queue-sheet-toggle-edit': (el, ev, s) => {
      if (s.sheet) s.sheet.editing = !s.sheet.editing;
      Store.render({ overlayOnly: true });
    },
    'submit-name-prompt': (el, ev, s) => {
      const kind = el.dataset.kind || (s.modal && s.modal.kind);
      const c = (s.sheet && s.sheet.kind === kind) ? s.sheet : (s.modal || {});
      const name = String(c.name || '').trim();
      if (!name) { Store.toast(L(s, 'Give the playlist a name', '请给歌单起个名字')); return; }
      let ok = true;
      if (kind === 'new-playlist') ok = Store.createPlaylist(name, c.keys || s.selected || []);
      else if (kind === 'rename-playlist') { const p = Store.findPlaylist(c.id); if (p) { p.name = name; Store.toast(L(s, 'Playlist renamed', '歌单已重命名')); } }
      else if (kind === 'new-queue') ok = Store.createNamedQueue(name, (c.keys && c.keys.length ? c.keys : s.selected) || []);
      else if (kind === 'rename-queue') { const q = Store.findQueue(c.id); if (q) { q.name = name; Store.toast(L(s, 'Queue renamed', '队列已重命名')); } }
      else if (kind === 'save-queue') ok = Store.saveCurrentAsQueue(name);
      if (ok !== false) { s.modal = null; s.sheet = null; Store.render({ full: true }); }
    },
    'atp-toggle-pl': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'add-to-playlist') ? s.sheet : (s.modal || {});
      const val = Number(el.dataset.val);
      c.selected = c.selected || [];
      if (c.selected.map(Number).includes(val)) c.selected = c.selected.filter((x) => Number(x) !== val);
      else c.selected.push(val);
      Store.render({ overlayOnly: true });
    },
    'atp-toggle-fav': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'add-to-playlist') ? s.sheet : (s.modal || {});
      c.favorite = !c.favorite;
      Store.render({ overlayOnly: true });
    },
    'atp-confirm': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'add-to-playlist') ? s.sheet : (s.modal || {});
      const keys = c.keys || [];
      const pids = c.selected || [];
      const fav = !!c.favorite;
      const newName = String(c.new_name || '').trim();
      if (!pids.length && !fav && !newName) { Store.toast(L(s, 'Select a playlist or Favorites first', '请先选择歌单或“我喜欢”')); return; }
      s.modal = null; s.sheet = null; s.selectionMode = false; s.selected = [];
      Store.render({ overlayOnly: true });
      if (pids.length || fav) Store.addToPlaylist(pids, keys, fav);
      if (newName) { Store.createPlaylist(newName, keys); Store.render({ full: true }); }
    },
    'atp-create-and-add': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'add-to-playlist') ? s.sheet : (s.modal || {});
      const newName = String(c.new_name || '').trim();
      if (!newName) { Store.toast(L(s, 'Please enter a playlist name', '请给歌单起个名字')); return; }
      Store.createPlaylist(newName, c.keys || []);
      s.modal = null; s.sheet = null; s.selectionMode = false; s.selected = [];
      Store.render({ full: true });
    },
    'addsongs-toggle': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'add-songs') ? s.sheet : (s.modal || {});
      const k = String(el.dataset.val);
      c.selected = c.selected || [];
      if (c.selected.map(String).includes(k)) c.selected = c.selected.filter((x) => String(x) !== k);
      else c.selected.push(k);
      Store.render({ overlayOnly: true });
    },
    'addsongs-confirm': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'add-songs') ? s.sheet : (s.modal || {});
      const p = Store.findPlaylist(c.playlistId);
      const sel = c.selected || [];
      if (!sel.length || !p) { Store.toast(L(s, 'Select at least one song', '请至少选择一首歌曲')); return; }
      for (const k of sel) if (!p.songs.includes(k)) p.songs.push(k);
      s.modal = null; s.sheet = null;
      Store.toast(sel.length === 1 ? L(s, 'Added 1 song', '已添加 1 首歌曲') : L(s, `Added ${sel.length} songs`, `已添加 ${sel.length} 首歌曲`));
      Store.render({ full: true });
    },
    'load-playlist-into-queue-confirm': (el, ev, s) => {
      const m = s.modal || {};
      const qid = Number(m.queueId || s.activeQueueId);
      const p = Store.findPlaylist(Number(el.dataset.pid || el.dataset.val));
      if (!p) return;
      let q = Store.findQueue(qid);
      if (!q) { Store.createNamedQueue(p.name, p.songs); q = s.namedQueues[0]; }
      else {
        q.songs = s.queueConflict === 'merge' ? [...q.songs, ...p.songs.filter((k) => !q.songs.includes(k))] : p.songs.slice();
        q.index = 0; q.positionSec = 0;
      }
      s.activeQueueId = q.id;
      // Also update live queue to reflect loaded songs.
      s.queueIds = q.songs.slice(); s.queueIndex = 0;
      if (s.queueIds.length && (!s.currentId || !s.queueIds.includes(s.currentId))) { s.currentId = s.queueIds[0]; s.position = 0; s.duration = Store.track(s.currentId)?.duration || 0; }
      s.modal = null;
      Store.toast(`${L(s, 'Queue ready', '队列已就绪')} · ${q.songs.length} ${L(s, 'songs added', '首歌曲已加入')}`);
      Store.render({ full: true });
    },
    'lyrics-toggle-offline-fail': (el, ev, s) => {
      const box = s.modal || s.sheet;
      if (box) { box.offlineFailed = !box.offlineFailed; Store.render({ overlayOnly: true }); }
    },
    'lyrics-do-search': (el, ev, s) => {
      const box = (s.sheet && s.sheet.kind === 'lyrics-search') ? s.sheet : s.modal;
      if (!box) return;
      box.loading = true;
      Store.render({ overlayOnly: true });
      setTimeout(() => {
        if (box !== s.sheet && box !== s.modal) return;
        if (box.kind !== 'lyrics-search') return;
        box.loading = false; box.searched = true; box.selectedIdx = 0;
        Store.render({ overlayOnly: true });
      }, 220);
    },
    'lyrics-pick-candidate': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'lyrics-search') ? s.sheet : (s.modal || {});
      const tr = Store.track(c.key || s.currentId) || Store.currentTrack();
      const hits = filterCandidates(buildLyricsCandidates(s, tr), c.keyword || '');
      const idx = hits.findIndex((h) => h.id === el.dataset.val);
      if (idx >= 0) {
        c.selectedIdx = idx;
        if (isAndroid(s) && isR1(s) && el.dataset.from === 'sheet' && window.innerWidth < 640) c.previewTab = 'preview';
      }
      Store.render({ overlayOnly: true });
    },
    'lyrics-ls-tab': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'lyrics-search') ? s.sheet : (s.modal || {});
      c.previewTab = el.dataset.val || 'candidates';
      Store.render({ overlayOnly: true });
    },
    'lyrics-apply-candidate': (el, ev, s) => {
      const c = (s.sheet && s.sheet.kind === 'lyrics-search') ? s.sheet : (s.modal || {});
      const tr = Store.track(c.key || s.currentId) || Store.currentTrack();
      const candId = el.dataset.val || 'c0';
      const allCands = buildLyricsCandidates(s, tr);
      const cand = allCands.find((x) => x.id === candId) || allCands[0];
      if (tr && cand) {
        tr.lyrics = cand.lyric;
        tr.lyricsSource = cand.plain ? 'local' : 'net';
        tr.lyricsProvider = cand.provider;
        tr.fetchStatus = 'idle'; tr.fetchError = ''; tr.lyricsDraft = undefined;
        Store.toast(L(s, 'Lyrics applied', '已应用该版本歌词'));
      }
      s.modal = null; s.sheet = null;
      Store.render({ full: true });
    },
    'sleep-mode': (el, ev, s) => { if (s.modal) { s.modal.mode = el.dataset.val; Store.render({ overlayOnly: true }); } },
    'sleep-step-num': (el, ev, s) => {
      if (!s.modal) return;
      const f = el.dataset.field, d = Number(el.dataset.delta || 0);
      if (f === 'hours') s.modal.hours = Math.max(0, Math.min(23, (s.modal.hours || 0) + d));
      if (f === 'minutes') s.modal.minutes = Math.max(0, Math.min(59, (s.modal.minutes || 0) + d));
      if (f === 'songs') s.modal.songs = Math.max(1, Math.min(999, (s.modal.songs || 15) + d));
      Store.render({ overlayOnly: true });
    },
    'sleep-field-change': (el, ev, s) => {
      if (!s.modal) return;
      const f = el.dataset.field;
      s.modal[f] = Math.max(0, Number(el.value) || 0);
    },
    'sleep-preset-time': (el, ev, s) => { if (s.modal) { s.modal.hours = Number(el.dataset.h || 0); s.modal.minutes = Number(el.dataset.m || 0); Store.render({ overlayOnly: true }); } },
    'sleep-preset-tracks': (el, ev, s) => { if (s.modal) { s.modal.songs = Number(el.dataset.val || 10); Store.render({ overlayOnly: true }); } },
    'sleep-toggle-opt': (el, ev, s) => { if (s.modal) { const k = el.dataset.opt; s.modal[k] = !s.modal[k]; Store.render({ overlayOnly: true }); } },
    'sleep-start': (el, ev, s) => {
      const m = s.modal || {};
      const h = m.hours || 0, mm = m.minutes || 0, songs = m.songs || 10;
      s.sleep.hours = h; s.sleep.minutes = mm; s.sleep.tracks = songs;
      s.sleep.mode = m.mode || 'time';
      s.sleep.waitEnd = !!m.waitEnd; s.sleep.fade = m.fade !== false;
      if (s.sleep.mode === 'time') { s.sleep.remainingSec = Math.max(1, h * 3600 + mm * 60 + 1); if (s.sleep.remainingSec < 60 && h === 0 && mm === 0) s.sleep.remainingSec = 60; }
      else s.sleep.tracksLeft = Math.max(1, songs);
      s.sleep.active = true;
      if (s.sleep.mode === 'time') {
        const entry = { h, m: mm };
        s.sleep.lastPresets = [entry, ...(s.sleep.lastPresets || []).filter((p) => !(p.h === h && p.m === mm))].slice(0, 5);
      }
      s.modal = null; s.sheet = null;
      Store.toast(L(s, 'Sleep timer started', '睡眠定时已开始'));
      Store.render({ full: true });
    },
    'sleep-stop': (el, ev, s) => {
      s.sleep.active = false;
      s.modal = null; s.sheet = null;
      Store.toast(L(s, 'Sleep timer stopped', '睡眠定时已停止'));
      Store.render({ full: true });
    },
    'apply-speed': (el, ev, s) => {
      const inp = document.querySelector('.modal-body input.lilt-range[data-act="speed-draft"], .sheet-body input.lilt-range[data-act="speed-draft"]');
      const v = inp ? Number(inp.value) : (s.modal && s.modal.value != null ? s.modal.value : s.speed);
      s.speed = Math.round(Math.max(0.5, Math.min(3, v)) * 100) / 100;
      s.modal = null; s.sheet = null;
      Store.render({ full: true });
      Store.toast(`${s.speed.toFixed(2)}×`);
    },
    'quark-modal-sample': (el, ev, s) => {
      const targetUrl = 'https://pan.quark.cn/s/abc123DEF?pwd=x7k2';
      const b64 = btoa(unescape(encodeURIComponent(targetUrl)));
      if (s.modal) { s.modal.input = 'https://www.gequbao.com/dp/' + b64; Store.render({ overlayOnly: true }); }
      else if (s.sheet) { s.sheet.input = 'https://www.gequbao.com/dp/' + b64; Store.render({ overlayOnly: true }); }
    },
    'check-updates-modal': (el, ev, s) => {
      s.updateState = 'checking'; Store.render({ overlayOnly: true });
      setTimeout(() => { if (!Store.S) return; Store.S.updateState = 'latest'; Store.render({ overlayOnly: true }); }, 900);
    },
    'sort-menu-pick': (el, ev, s) => {
      const val = el.dataset.val;
      if (s.platform === 'android') {
        const isFav = s.libraryTabAndroid === 'favorites' || s.homeSectionAndroid === 'Favorites' || s.navParams.onlyFavorites;
        if (isFav) {
          if (s.favoriteSortAndroid === val) { s.favoriteSortDescAndroid = !s.favoriteSortDescAndroid; Store.render({ full: true }); return; }
          s.favoriteSortAndroid = val; s.favoriteSortDescAndroid = D.defaultDesc(val);
        } else {
          if (s.librarySortAndroid === val) { s.librarySortDescAndroid = !s.librarySortDescAndroid; Store.render({ full: true }); return; }
          s.librarySortAndroid = val; s.librarySortDescAndroid = D.defaultDesc(val);
        }
      } else {
        const isFav = s.route === 'favorites';
        if (isFav) {
          if (s.pcFavSort === val) { s.pcFavSortDesc = !s.pcFavSortDesc; Store.render({ full: true }); return; }
          s.pcFavSort = val; s.pcFavSortDesc = D.defaultDesc(val);
        } else {
          if (s.pcSort === val) { s.pcSortDesc = !s.pcSortDesc; Store.render({ full: true }); return; }
          s.pcSort = val; s.pcSortDesc = D.defaultDesc(val);
        }
      }
      s.menu = null;
      Store.render({ full: true });
    },
    'close-popovers': (el, ev, s) => { s.lyricsOffsetPopover = s.volumePopup = false; Store.render({ overlayOnly: true }); },
    'lyrics-offset-keep-open': (el, ev, s) => {
      const tr = Store.track(el.dataset.key || s.currentId);
      if (tr) tr.lyricsOffsetMs = (tr.lyricsOffsetMs || 0) + Number(el.dataset.val || 0);
      Store.render({ full: true });
    },
    'lyrics-offset-reset': (el, ev, s) => {
      const tr = Store.track(el.dataset.key || s.currentId);
      if (tr) tr.lyricsOffsetMs = 0;
      if (s.lyricsOffsetPopover) Store.render({ full: true });
      else Store.render({ full: true });
    },
    'toggle-volume-popup': (el, ev, s) => { s.volumePopup = !s.volumePopup; Store.render({ overlayOnly: true }); },
    'qs-play-index': (el, ev, s) => {
      const idx = Number(el.dataset.idx || 0);
      const q = Store.liveQueueIds();
      if (idx >= 0 && idx < q.length) { s.queueIndex = idx; Store.playTrack(q[idx], q, { autoPlay: true }); }
      s.sheet = null; Store.render({ full: true });
    },
    'qs-move': (el, ev, s) => {
      const i = Number(el.dataset.idx), dir = Number(el.dataset.dir), j = i + dir;
      if (j < 0 || j >= s.queueIds.length) return;
      const tmp = s.queueIds[i]; s.queueIds[i] = s.queueIds[j]; s.queueIds[j] = tmp;
      Store.render({ overlayOnly: true });
    },
    'qs-remove': (el, ev, s) => { Store.removeFromLiveQueue(Number(el.dataset.idx)); Store.render({ overlayOnly: true }); },
    'qs-open-queues': (el, ev, s) => { s.sheet = null; Store.navigate('queues'); },
    'menu-close-then-eq': (el, ev, s) => { s.menu = null; s.sheet = null; Store.navigate('equalizer'); },
    'close-sheet-then-eq': (el, ev, s) => { s.sheet = null; Store.navigate('equalizer'); },
    'menu-close-then-open-bookmark': (el, ev, s) => { s.menu = null; Store.openModal('bookmark', { key: s.currentId, position: Math.round(s.position * 10) / 10, note: '' }); },
    'tools-add-bookmark': (el, ev, s) => { s.sheet = null; Store.openModal('bookmark', { key: s.currentId, position: Math.round(s.position * 10) / 10, note: '' }); },
    'menu-close-then-lyrics-view': (el, ev, s) => { s.menu = null; Store.navigate('lyrics-view', { key: s.currentId }); },
    'close-sheet-then-lyrics-view': (el, ev, s) => { s.sheet = null; Store.navigate('lyrics-view', { key: s.currentId }); },
    'menu-close-then-lyrics-edit': (el, ev, s) => { s.menu = null; if (s.platform === 'pc') Store.openModal('lyrics-editor', { key: s.currentId }); else Store.navigate('lyrics-edit', { key: s.currentId }); },
    'close-sheet-then-lyrics-edit': (el, ev, s) => { s.sheet = null; Store.navigate('lyrics-edit', { key: s.currentId }); },
    'close-sheet-then-lyrics-search': (el, ev, s) => { s.sheet = null; Store.openModal('lyrics-search', { key: s.currentId }); },
    'menu-close-then-sleep': (el, ev, s) => { s.menu = null; Store.openModal('sleep-timer', {}); },
    'tools-open-sleep': (el, ev, s) => { s.sheet = null; Store.openModal('sleep-timer', {}); },
    'menu-close-then-speed': (el, ev, s) => { s.menu = null; Store.openModal('speed', { value: s.speed }); },
    'tools-open-speed': (el, ev, s) => { s.sheet = null; Store.openModal('speed', { value: s.speed }); },
    'tools-toggle-stop-after': (el, ev, s) => { s.stopAfter = !s.stopAfter; Store.render({ overlayOnly: true }); Store.render({ full: true }); },
    'ab-mark-a-close': (el, ev, s) => { s.abA = Math.round(s.position * 10) / 10; s.abB = null; s.sheet = null; Store.render({ full: true }); },
    'ab-mark-b-close': (el, ev, s) => { if (s.abA != null) s.abB = Math.max(s.abA + 1, Math.round(s.position * 10) / 10); s.sheet = null; Store.render({ full: true }); },
    'ab-clear-close': (el, ev, s) => { s.abA = null; s.abB = null; s.sheet = null; Store.render({ full: true }); },
    'menu-close-then-save-queue': (el, ev, s) => { s.menu = null; s.modal = { kind: 'save-queue', name: L(s, 'Queue', '队列') }; Store.render({ overlayOnly: true }); },
    'tools-save-queue': (el, ev, s) => { s.sheet = null; Store.openModal('save-queue', { name: L(s, 'Queue', '队列') }); },
    'menu-close-then-add-to-pl': (el, ev, s) => { s.menu = null; Store.openAddToPlaylistSmart([s.currentId]); },
    'tools-add-to-playlist': (el, ev, s) => { s.sheet = null; Store.openAddToPlaylistSmart([s.currentId]); },
    'menu-close-then-tags': (el, ev, s) => { s.menu = null; Store.openTagEditorSmart([s.currentId]); },
    'close-sheet-then-tags': (el, ev, s) => { s.sheet = null; Store.openTagEditorSmart([s.currentId]); },
    'close-sheet-then-delete-song': (el, ev, s) => { s.sheet = null; Store.openModal('delete-song', { key: s.currentId, deleteFile: false }); },
    'tools-quark-link': (el, ev, s) => { s.sheet = null; Store.openModal('quark-link', { keyword: Store.currentTrack()?.title || '' }); },
    'menu-play-now': (el, ev, s) => { s.menu = null; Store.playTrack(el.dataset.key, [el.dataset.key]); },
    'menu-go-album': (el, ev, s) => {
      s.menu = null;
      if (s.platform === 'pc') Store.navigate('album-detail', { detailId: el.dataset.album, albumName: el.dataset.album, artist: el.dataset.artist });
      else Store.navigate('album-detail', { albumName: el.dataset.album, artist: el.dataset.artist });
    },
    'menu-go-folder': (el, ev, s) => { s.menu = null; Store.navigate('folders', { folderPath: el.dataset.path || '' }); s.folderPath = el.dataset.path || ''; if (s.platform === 'android' && s.design === 'baseline') { s.homeSectionAndroid = 'Folders'; Store.render({ full: true }); } },
    'menu-remove-live-queue-key': (el, ev, s) => { s.menu = null; const idx = s.queueIds.indexOf(el.dataset.key); if (idx >= 0) Store.removeFromLiveQueue(idx); },
    'relink-choose': (el, ev, s) => {
      const mid = el.dataset.mid, key = el.dataset.key;
      const idx = s.missingEntries.findIndex((x) => x.id === mid);
      if (idx >= 0) {
        const item = s.missingEntries[idx];
        if (item.playlistId) { const p = Store.findPlaylist(item.playlistId); if (p && !p.songs.includes(key)) p.songs.push(key); }
        s.missingEntries.splice(idx, 1);
      }
      s.modal = null;
      Store.toast(L(s, 'Relinked to replacement file', '已重新关联替代文件'));
      Store.render({ full: true });
    },
    'restore-removed-songs': () => Store.restoreRemoved(),
    'tag-cover-demo': (el) => Store.toast(L(Store.S, 'Cover picker simulated locally', '封面选择器（本地模拟）')),
    'tag-cover-clear': () => Store.toast(L(Store.S, 'Cover cleared in draft (UI only)', '已在草稿中清除封面（仅 UI）')),
    'locate-file-demo': () => Store.toast(L(Store.S, 'Opening containing folder (simulated)', '打开所在文件夹（模拟）')),
    'color-preset-pick': (el, ev, s) => { if (s.modal && s.modal.kind === 'color-picker') { s.modal.colorHex = el.dataset.val; Store.render({ overlayOnly: true }); } },
    'color-native-pick': (el, ev, s) => { if (s.modal && s.modal.kind === 'color-picker') { s.modal.colorHex = el.value; Store.render({ overlayOnly: true }); } },
    'color-save': (el, ev, s) => {
      if (s.modal && s.modal.kind === 'color-picker') {
        const col = s.modal.colorHex || '#7CFC00';
        if ((s.modal.target || s.lyricsColorTarget) === 'played') { s.floatingPlayedColor = col; s.floatingPlayedCustom = true; }
        else { s.floatingUnplayedColor = col; s.floatingUnplayedCustom = true; }
      }
      s.modal = null;
      Store.render({ full: true });
    },
  }, 'core');

  // Live modal-dependent DOM updates without losing input focus
  const origUpdateDependent = Store._updateDependentHook;
  // Monkey patch hook via wrapping Store.render? Instead handle input update in store via registered callback:
  Store.modalDependentUpdate = function (s, field, value) {
    if (field === 'query') {
      const slot = document.getElementById('add-songs-list-slot');
      if (slot) { slot.innerHTML = Store.renderAddSongsListFn(s); }
    } else if (field === 'relinkQuery') {
      const slot = document.getElementById('relink-list-slot');
      const item = s.missingEntries.find((x) => x.id === s.modal?.missingId) || s.missingEntries[0];
      if (slot && item) {
        const q = String(value || '').trim().toLowerCase();
        const list = Store.visibleTracks().filter((t) => !q || (t.title + t.artist + t.displayName).toLowerCase().includes(q)).slice(0, 30);
        slot.innerHTML = relinkListHtml(s, item, list);
      }
    } else if (field === 'search') {
      // Pure DOM visibility filtering: never re-render input so caret & IME composition stay intact.
      const q = String(value || '').trim().toLowerCase();
      document.querySelectorAll('.atp-r1-row[data-pl-row-name]').forEach((row) => {
        row.style.display = (!q || (row.dataset.plRowName || '').includes(q)) ? '' : 'none';
      });
    } else if (field === 'keyword') {
      // Filter candidate rows in place; input keeps focus and selection untouched.
      const q = String(value || '').trim().toLowerCase();
      document.querySelectorAll('[data-cand-key]').forEach((row) => {
        row.style.display = (!q || (row.dataset.candKey || '').includes(q)) ? '' : 'none';
      });
      const box = s.modal || s.sheet;
      if (box) { box.selectedIdx = 0; }
    }
  };

  // Update search query or other Store helpers exposed for pages
  Store.L = L;
})();
