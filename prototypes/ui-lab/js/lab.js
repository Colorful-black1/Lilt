/* Lilt UI Lab — frame bootstrap, URL params, standalone harness strip, keyboard
 * shortcuts, public LiltFrame API and postMessage bridge for index.html workbench. */
(function () {
  'use strict';
  const D = window.LiltData, U = window.LiltUI, Store = window.LiltStore;
  const platform = document.body.dataset.platform === 'android' ? 'android' : 'pc';
  Store.platform = platform;

  const qp = new URLSearchParams(location.search);
  const has = (k) => qp.has(k);
  const boolParam = (k, def = false) => has(k) ? (qp.get(k) === '1' || qp.get(k) === 'true') : def;

  function buildHarness(stageEl) {
    const bar = document.createElement('div');
    bar.id = 'frame-harness-bar';
    bar.className = 'fh-bar';
    bar.innerHTML = `
      <span class="fh-badge">UI Lab</span>
      <div class="fh-seg" role="group">
        <button type="button" data-fh="design" data-val="baseline" class="fh-btn">现状 Baseline</button>
        <button type="button" data-fh="design" data-val="r1" class="fh-btn">R1 声场</button>
      </div>
      <div class="fh-seg fh-ia" role="group" style="display:none">
        <button type="button" data-fh="ia" data-val="new" class="fh-btn">新 IA</button>
        <button type="button" data-fh="ia" data-val="legacy" class="fh-btn">旧 IA</button>
      </div>
      <select class="fh-sel" data-fh-sel="pack" title="主题皮肤">
        ${D.THEME_PACKS.map((p) => `<option value="${p.id}">${p.zh}</option>`).join('')}
      </select>
      <select class="fh-sel" data-fh-sel="theme" title="明暗模式">
        <option value="dark">深色</option><option value="light">浅色</option><option value="black">纯黑</option><option value="day_night">昼夜</option><option value="system">跟随系统</option>
      </select>
      <select class="fh-sel" data-fh-sel="lang" title="语言"><option value="zh">中文</option><option value="en">English</option></select>
      <select class="fh-sel" data-fh-sel="route" title="快速跳转页面">${(window.LiltScenes ? window.LiltScenes.forPlatform(platform).slice(0, 70) : []).map((sc) => `<option value="${sc.id}">${sc.zh}</option>`).join('')}</select>
      <span class="fh-hint">Ctrl K 搜索 · Esc 返回 · 桌面 Ctrl+Alt+Space 播放</span>
      <span class="fh-grow"></span>
      <a class="fh-link" href="index.html" target="_self">打开评审台 index.html ↗</a>
      <button type="button" class="fh-btn" data-fh="hide-bar" title="快捷键 Ctrl+Shift+L">隐藏工具条</button>
    `;
    stageEl.parentElement.insertBefore(bar, stageEl);

    const style = document.createElement('style');
    style.textContent = `
      body.has-fh-bar { display: flex; flex-direction: column; }
      body.has-fh-bar #stage-wrap { flex: 1 1 auto; min-height: 0; height: auto !important; position: relative; }
      #stage-wrap { position: relative; width: 100%; height: 100%; overflow: hidden; background: var(--bg); }
      .fh-bar { height: 34px; flex: none; background: #171B22; color: #E6E9EF; display: flex; align-items: center; gap: 6px; padding: 0 8px; font: 11.5px/1 system-ui, "Microsoft YaHei", sans-serif; border-bottom: 1px solid rgba(255,255,255,.1); z-index: 9999; position: relative; white-space: nowrap; overflow-x: auto; }
      .fh-badge { font-weight: 700; color: #EAA574; margin-right: 4px; font-size: 11px; }
      .fh-seg { display: inline-flex; background: #0F1217; border-radius: 6px; padding: 2px; gap: 2px; flex: none; }
      .fh-btn { background: transparent; color: #C8CEDA; border: none; border-radius: 4px; padding: 4px 8px; font-size: 11px; cursor: pointer; height: 24px; flex: none; }
      .fh-btn:hover { background: rgba(255,255,255,.1); color: #fff; }
      .fh-btn.active { background: #EAA574; color: #1C1410; font-weight: 600; }
      .fh-sel { background: #232834; color: #E6E9EF; border: 1px solid rgba(255,255,255,.14); border-radius: 5px; height: 24px; font-size: 11px; padding: 0 4px; flex: none; max-width: 165px; }
      .fh-hint { color: #8B94A7; font-size: 10.5px; margin-left: 4px; flex: none; }
      .fh-grow { flex: 1; min-width: 8px; }
      .fh-link { color: #9EC5FF; text-decoration: none; font-size: 11px; flex: none; }
    `;
    document.head.appendChild(style);

    function syncBar() {
      const s = Store.S;
      if (!s) return;
      bar.querySelectorAll('[data-fh="design"]').forEach((b) => b.classList.toggle('active', b.dataset.val === s.design));
      bar.querySelectorAll('[data-fh="ia"]').forEach((b) => b.classList.toggle('active', b.dataset.val === s.iaMode));
      const iaWrap = bar.querySelector('.fh-ia');
      if (iaWrap) iaWrap.style.display = s.design === 'r1' ? 'inline-flex' : 'none';
      bar.querySelectorAll('[data-fh-sel]').forEach((sel) => {
        const k = sel.dataset.fhSel;
        if (k === 'pack') sel.value = s.pack;
        if (k === 'theme') sel.value = s.theme;
        if (k === 'lang') sel.value = s.lang;
      });
    }
    Store.onAfterRenderCallbacks = Store.onAfterRenderCallbacks || [];
    Store.onAfterRenderCallbacks.push(syncBar);

    bar.addEventListener('click', (ev) => {
      const b = ev.target.closest('[data-fh]');
      if (!b) return;
      const k = b.dataset.fh, v = b.dataset.val;
      if (k === 'design') {
        Store.switchDesign(v);
      } else if (k === 'ia') {
        Store.S.iaMode = v;
        if (v === 'legacy' && Store.S.platform === 'android') { Store.S.homeSectionAndroid = 'Home'; Store.S.route = 'home'; }
        Store.render({ full: true });
      } else if (k === 'hide-bar') {
        document.body.classList.remove('has-fh-bar');
        bar.style.display = 'none';
      }
    });
    bar.addEventListener('change', (ev) => {
      const sel = ev.target.closest('[data-fh-sel]');
      if (!sel) return;
      const k = sel.dataset.fhSel;
      const s = Store.S;
      if (k === 'route') {
        if (window.LiltScenes) window.LiltScenes.apply(sel.value);
      } else if (k === 'pack') { s.pack = sel.value; Store.render({ full: true }); }
      else if (k === 'theme') { s.theme = sel.value; Store.render({ full: true }); }
      else if (k === 'lang') { s.lang = sel.value; Store.render({ full: true }); }
      syncBar();
    });
    Store._syncHarnessBar = syncBar;
  }

  // Hook render to refresh standalone harness bar active states
  const origRender = Store.render.bind(Store);
  Store.render = function (opts) {
    origRender(opts);
    if (Store.onAfterRenderCallbacks) for (const cb of Store.onAfterRenderCallbacks) { try { cb(); } catch (e) {} }
  };

  function boot() {
    const design = qp.get('design') === 'r1' ? 'r1' : 'baseline';
    const overrides = {
      platform, design,
      iaMode: qp.get('ia') || (design === 'r1' ? 'new' : 'legacy'),
      clean: boolParam('clean', false),
      embed: boolParam('embed', false),
      freeze: boolParam('freeze', false),
      reduceMotion: boolParam('reduceMotion', false),
      rawBugs: boolParam('rawBugs', false),
      miniNativeCaption: boolParam('miniNativeCaption', true),
      debugAlign: boolParam('debugAlign', false),
      audit: boolParam('audit', false),
      lang: qp.get('lang') || 'zh',
      pack: qp.get('pack') || 'classic',
      theme: qp.get('theme') || 'dark',
      accent: qp.get('accent') || 'ember',
      fontScale: Number(qp.get('fontScale') || 1),
      navStyle: qp.get('nav') || 'gesture',
      perm: qp.get('perm') || 'granted',
      overlayPerm: has('overlayPerm') ? boolParam('overlayPerm', true) : true,
      playing: has('playing') ? boolParam('playing', false) : false,
    };
    if (qp.get('theme') === 'daynight') overrides.theme = 'day_night';
    const s = Store.buildInitialState(overrides);
    Store.S = s;
    if (Store.bindEvents) Store.bindEvents();
    Store._defaultCurrentId = s.currentId;
    s.route = platform === 'pc' ? (design === 'r1' ? 'home' : 'folders') : 'home';
    s.libraryTabR1PC = 'songs';
    s.libraryTabR1M = 'songs';

    document.body.dataset.platform = platform;
    document.body.style.margin = '0';

    // Stage container wraps #app, #overlay, #toast-layer, #audit-layer so they share exact box
    const stageWrap = document.createElement('div');
    stageWrap.id = 'stage-wrap';
    document.body.innerHTML = '';
    stageWrap.innerHTML = `<div id="app" style="position:absolute;inset:0;overflow:hidden"></div><div id="overlay"></div><div id="toast-layer"></div><div id="audit-layer"></div>`;
    document.body.appendChild(stageWrap);

    if (!s.clean && !s.embed) {
      document.body.classList.add('has-fh-bar');
      buildHarness(stageWrap);
    }

    // Apply optional explicit route from URL
    if (qp.get('route')) {
      const r = qp.get('route');
      const navP = {};
      if (qp.get('libTab')) navP.libTab = qp.get('libTab');
      if (qp.get('detailId')) navP.detailId = qp.get('detailId');
      Store.navigate(r, navP, { recordHistory: false });
      if (platform === 'android' && design === 'baseline' && ['songs', 'favorites', 'albums', 'artists', 'recent', 'leaderboard', 'history', 'bookmarks', 'playlists', 'folders'].includes(r)) {
        const map = { songs: ['Library', 'songs'], favorites: ['Favorites', 'favorites'], albums: ['Library', 'albums'], artists: ['Library', 'artists'], recent: ['Library', 'recent'], leaderboard: ['Library', 'leaderboard'], history: ['Library', 'history'], bookmarks: ['Library', 'bookmarks'], playlists: ['Playlists', 'playlists'], folders: ['Folders', 'folders'] };
        s.homeSectionAndroid = map[r][0]; s.libraryTabAndroid = map[r][1]; s.route = 'home';
      }
      if (platform === 'pc' && design === 'r1' && r === 'library' && qp.get('libTab')) {
        s.libraryTabR1PC = qp.get('libTab');
      }
    }
    if (qp.get('scene') && window.LiltScenes) {
      window.LiltScenes.apply(qp.get('scene'));
    } else {
      Store.render({ full: true });
    }

    // Clock loop
    Store._lastTick = performance.now();
    function raf(now) {
      Store.tick(now);
      requestAnimationFrame(raf);
    }
    requestAnimationFrame(raf);

    // Keyboard shortcuts (PC native + Lab)
    document.addEventListener('keydown', (ev) => {
      const st = Store.S;
      if (!st) return;
      const inInput = ev.target && (ev.target.tagName === 'INPUT' || ev.target.tagName === 'TEXTAREA' || ev.target.isContentEditable);

      // Global hotkeys Ctrl+Alt (work even while typing, mirroring global OS hotkeys)
      if (st.globalHotkeys && ev.ctrlKey && ev.altKey) {
        if (ev.code === 'Space') { ev.preventDefault(); Store.togglePlay(); return; }
        if (ev.key === 'ArrowRight') { ev.preventDefault(); Store.nextTrack(); return; }
        if (ev.key === 'ArrowLeft') { ev.preventDefault(); Store.prevTrack(); return; }
        if (ev.key === 'ArrowUp') { ev.preventDefault(); st.volume = Math.min(1, st.volume + 0.05); st.muted = false; Store.render({ full: true }); return; }
        if (ev.key === 'ArrowDown') { ev.preventDefault(); st.volume = Math.max(0, st.volume - 0.05); Store.render({ full: true }); return; }
        if (ev.key.toLowerCase() === 'l') { ev.preventDefault(); st.desktopLyrics = !st.desktopLyrics; Store.render({ full: true }); return; }
      }

      if (ev.key === 'Escape') {
        ev.preventDefault();
        if (st.platform === 'pc') Store.pcEscape(); else Store.back();
        return;
      }
      if (ev.ctrlKey && ev.shiftKey && ev.key.toLowerCase() === 'l') {
        ev.preventDefault();
        const bar = document.getElementById('frame-harness-bar');
        if (bar) { const hidden = bar.style.display === 'none'; bar.style.display = hidden ? 'flex' : 'none'; document.body.classList.toggle('has-fh-bar', hidden); }
        return;
      }
      if ((ev.ctrlKey && ev.key.toLowerCase() === 'k') || (ev.ctrlKey && ev.key.toLowerCase() === 'f') || (!inInput && st.platform === 'pc' && ev.key === '/')) {
        ev.preventDefault();
        const inp = document.getElementById('pc-top-search-input') || document.getElementById('r1-pc-cmd-input');
        if (inp) { inp.focus(); inp.select(); }
        return;
      }
      if (st.platform === 'pc' && !inInput && ev.code === 'Space' && !(ev.target && ev.target.tagName === 'BUTTON') && !st.modal) {
        ev.preventDefault(); Store.togglePlay(); return;
      }
      if (st.platform === 'pc' && !inInput && ev.ctrlKey && ev.key === 'ArrowRight') { ev.preventDefault(); Store.nextTrack(); return; }
      if (st.platform === 'pc' && !inInput && ev.ctrlKey && ev.key === 'ArrowLeft') { ev.preventDefault(); Store.prevTrack(); return; }
      // Enter inside modal text input submits primary prompt
      if (ev.key === 'Enter' && st.modal && (st.modal.kind === 'new-playlist' || st.modal.kind === 'rename-playlist' || st.modal.kind === 'new-queue' || st.modal.kind === 'rename-queue' || st.modal.kind === 'save-queue') && inInput) {
        ev.preventDefault();
        const b = document.querySelector('[data-confirm-name]');
        if (b && !b.disabled) b.click();
        return;
      }
      if (ev.key === 'Enter' && inInput && ev.target && (ev.target.id === 'r1-pc-cmd-input' || ev.target.id === 'pc-top-search-input' || ev.target.id === 'r1-search-input')) {
        const q = ev.target.value.trim();
        if (q) { st.searchHistory = [q, ...st.searchHistory.filter((x) => x !== q)].slice(0, 12); Store.render({ full: true }); }
      }
    });

    // Host postMessage bridge (works under file:// cross-origin isolation via postMessage only)
    window.addEventListener('message', (ev) => {
      const msg = ev.data;
      if (!msg || typeof msg !== 'object' || msg.target === 'ignore') return;
      if (msg.source === 'lilt-lab-host') {
        if (msg.cmd === 'patch') {
          Store.applyHostCommand({ state: msg.state || msg.patch || {} });
        } else if (msg.cmd === 'applyScene') {
          Store.suppressBroadcast = true;
          try { if (window.LiltScenes) window.LiltScenes.apply(msg.sceneId); } finally { Store.suppressBroadcast = false; }
          Store.postToHost('sceneApplied', { sceneId: msg.sceneId, snapshot: Store.snapshot() });
        } else if (msg.cmd === 'exec') {
          const prevSup = Store.suppressBroadcast, prevSync = Store._syncing;
          Store.suppressBroadcast = true; Store._syncing = true;
          try { Store.execAction(msg.act, msg.data || {}, true); } finally { Store.suppressBroadcast = prevSup; Store._syncing = prevSync; }
        } else if (msg.cmd === 'audit') {
          st_setAudit(!!msg.on);
          const res = Store.runAudit(!!msg.on);
          Store.postToHost('auditResult', { report: Object.assign({ design: Store.S.design, route: Store.S.route, width: window.innerWidth, height: window.innerHeight }, res) });
        } else if (msg.cmd === 'navigate') {
          Store.navigate(msg.route, msg.navParams || {}, { recordHistory: false });
        } else if (msg.cmd === 'escape') {
          if (Store.S.platform === 'pc') Store.pcEscape(); else Store.back();
        } else if (msg.cmd === 'back') {
          Store.back();
        } else if (msg.cmd === 'ping') {
          Store.postToHost('pong', { snapshot: Store.snapshot(), innerWidth: window.innerWidth, innerHeight: window.innerHeight });
        }
      }
    });

    function st_setAudit(on) { Store.S.audit = on; }

    // Patch store's action broadcast to respect _syncing flag
    Store._ready = true;
    window.LiltFrame = {
      get ready() { return !!Store._ready; },
      get state() { return Store.S; },
      snapshot: () => Store.snapshot(),
      navigate: (r, p) => Store.navigate(r, p || {}),
      back: () => Store.back(),
      escape: () => Store.S.platform === 'pc' ? Store.pcEscape() : Store.back(),
      setDesign: (d) => Store.switchDesign(d),
      setIA: (ia) => { Store.S.iaMode = ia; Store.render({ full: true }); },
      set: (patch) => Store.applyHostCommand({ state: patch || {} }),
      openModal: (kind, data) => Store.openModal(kind, data || {}),
      openSheet: (kind, data) => Store.openSheet(kind, data || {}),
      openMenu: (kind, data) => {
        const k = kind || 'song-row', d = data || {};
        Store.openMenu(k, Store.findMenuAnchorRect ? Store.findMenuAnchorRect(k, d) : null, d);
      },
      closeOverlays: () => { const s = Store.S; s.modal = null; s.sheet = null; s.menu = null; s.r1ToolsPop = false; s.lyricsOffsetPopover = false; Store.render({ full: true }); },
      execAction: (act, data) => Store.execAction(act, data || {}, true),
      applyScene: (id) => window.LiltScenes && window.LiltScenes.apply(id),
      audit: (on) => { Store.S.audit = on == null ? !Store.S.audit : !!on; return Store.runAudit(Store.S.audit); },
      scenes: () => (window.LiltScenes ? window.LiltScenes.forPlatform(Store.S.platform) : []),
    };
    window.dispatchEvent(new CustomEvent('lilt-ready'));
    Store.postToHost('ready', { snapshot: Store.snapshot(), innerWidth: window.innerWidth, innerHeight: window.innerHeight });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot);
  else boot();
})();
