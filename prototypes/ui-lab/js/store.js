/* Lilt UI Lab — canonical state machine, navigation/IA mapping, playback model,
 * event delegation, pointer gestures, local clock sync and host postMessage bridge. */
(function () {
  'use strict';
  const D = window.LiltData;
  const U = window.LiltUI;
  const { esc, clamp, fmtDur } = D;

  const FIX = window.LILT_FIXTURE || { tracks: [], playlists: [], queues: [] };
  const deepClone = (v) => JSON.parse(JSON.stringify(v));

  const Store = {
    S: null,
    byId: new Map(),
    byPcKey: new Map(),
    byMediaId: new Map(),
    renderers: new Map(),
    overlayRenderer: null,
    actions: {},
    actionOwnerDesign: null,
    suppressBroadcast: false,
    _clockTimer: null,
    _lastTick: 0,
    _lastFrameTs: 0,
    _lyricIndexCache: -999,
    _toastSeq: 0,
    _renderScheduled: false,

    registerRenderer(design, platform, fn) {
      this.renderers.set(`${platform}:${design}`, fn);
    },
    setOverlayRenderer(fn) { this.overlayRenderer = fn; },
    actionRegistry: {},

    // scope: 'core' (default fallback), 'pc', 'android' (cross-design per platform),
    // or 'pc:baseline' | 'android:baseline' | 'pc:r1' | 'android:r1' (design+platform exact).
    registerActions(map, scope = 'core') {
      if (!this.actionRegistry) this.actionRegistry = {};
      for (const [name, fn] of Object.entries(map)) {
        const entry = this.actionRegistry[name] || (this.actionRegistry[name] = { core: null, platforms: {}, exact: {} });
        if (scope === 'core' || !scope) {
          entry.core = fn;
        } else if (scope === 'pc' || scope === 'android') {
          entry.platforms[scope] = fn;
        } else if (scope.includes(':')) {
          entry.exact[scope] = fn;
        }
        this.actions[name] = fn;
      }
    },

    getActionFn(name) {
      const e = this.actionRegistry && this.actionRegistry[name];
      const s = this.S;
      if (!e || !s) return this.actions[name] || null;
      const exactKey = `${s.platform}:${s.design}`;
      const primary = (s._forceExactScope ? (e.exact[s._forceExactScope] || e.exact[exactKey]) : e.exact[exactKey])
        || e.platforms[s.platform]
        || e.core;
      if (primary) return primary;
      // Fallback to platform baseline handlers ONLY when primary resolution found nothing.
      // Never changes resolution of any currently-working handler; heals dead buttons on shared R1 / legacy-IA surfaces.
      return e.exact[`${s.platform}:baseline`] || null;
    },

    dispatchAction(name, el, ev, fromSync = false) {
      const fn = this.getActionFn(name);
      if (fn) return fn(el, ev || { preventDefault() {}, stopPropagation() {} }, this.S, fromSync);
    },

    t(en, zh) { return this.S.lang === 'zh' ? zh : en; },
    L(en, zh) { return this.S.lang === 'zh' ? zh : en; },

    buildInitialState(overrides = {}) {
      const tracks = deepClone(FIX.tracks);
      // Ensure lyricsSource/provider defaults.
      for (const t of tracks) {
        t.baseTitle = t.title; t.baseArtist = t.artist; t.baseAlbum = t.album; t.baseYear = t.year; t.baseTrack = t.track;
        t.customTags = false;
      }
      const self = this;
      self.byId = new Map(tracks.map((t) => [t.id, t]));
      self.byPcKey = new Map(tracks.map((t) => [t.pcKey.toLowerCase(), t]));
      self.byMediaId = new Map(tracks.map((t) => [t.androidMediaId, t]));

      const resolveKey = (k) => {
        const found = self.byPcKey.get(String(k).toLowerCase());
        return found ? found.id : null;
      };
      const missingEntries = [];
      const playlists = FIX.playlists.map((p) => {
        const ids = [], missing = [];
        for (const k of p.songs) {
          const id = resolveKey(k);
          if (id) ids.push(id); else missing.push(k);
        }
        for (const mk of missing) {
          const ref = (FIX.missingRefs || []).find((r) => String(r.key).toLowerCase() === String(mk).toLowerCase());
          missingEntries.push({
            id: `ms-${missingEntries.length + 1}`, key: mk, playlistId: p.id, queueId: null,
            title: ref ? ref.title : '已移动的音频文件', artist: ref ? ref.artist : '未知艺术家', album: ref ? ref.album : '—',
            path: ref ? ref.path : mk, favorite: true, playCount: 8, hasLyrics: true, bookmarks: 1, duration: 231,
          });
        }
        return { id: p.id, name: p.name, songs: ids, missing, created: p.created, updated: p.updated };
      });
      // Deduplicate missing list by key
      const seenMiss = new Set();
      const dedupMissing = missingEntries.filter((m) => { if (seenMiss.has(m.key)) return false; seenMiss.add(m.key); return true; });

      const queues = FIX.queues.map((q) => ({
        id: q.id, name: q.name,
        songs: q.songs.map(resolveKey).filter(Boolean),
        index: q.index || 0, positionSec: q.position || 0, updated: q.updated,
      }));
      const q201 = queues.find((q) => q.id === (FIX.activeQueueId || 201)) || queues[0] || { id: 201, name: '当前播放', songs: tracks.map((t) => t.id), index: 0 };
      const curId = FIX.currentTrackId || (tracks[0] && tracks[0].id) || '';
      let qIdx = q201.songs.indexOf(curId);
      if (qIdx < 0) qIdx = 0;

      const pcLike = this.platform === 'pc';
      const S = {
        platform: this.platform, design: (overrides && overrides.design) || 'baseline',
        iaMode: (overrides && (overrides.iaMode || (overrides.design === 'r1' && 'new'))) || 'legacy',
        lang: 'zh', pack: 'classic', theme: 'dark', accent: 'ember',
        customWallpaper: 'assets/wallpaper-default.svg', customWallpaperName: 'wallpaper-default.png',
        fontScale: 1, reduceMotion: false, freeze: false, rawBugs: false,
        miniNativeCaption: true, debugAlign: false, audit: false, clean: false, embed: false,
        navStyle: 'gesture', perm: 'granted', sysPermDialog: false, overlayPerm: true, notificationPerm: true,
        systemDark: true, daylight: false,
        exitToLauncher: false,

        route: this.platform === 'pc' ? 'folders' : 'home',
        navStack: [],
        navParams: {},
        folderPath: '',
        pcHomeTab: 'folders', // Folders | Playlists (HomeTab)
        libraryTabAndroid: 'songs', // songs, albums, artists, favorites, recent, leaderboard, history, bookmarks
        homeSectionAndroid: 'Home', // Home, Library, Favorites, Playlists, Folders
        folderLayoutAndroid: 'grid',
        pcFolderLayout: 'grid',
        pcSort: 'title', pcSortDesc: false, pcFavSort: 'date_added', pcFavSortDesc: true,
        librarySortAndroid: 'title', librarySortDescAndroid: false,
        favoriteSortAndroid: 'date_added', favoriteSortDescAndroid: true,
        searchQuery: '', searchFocused: false, searchGroup: 'all', searchHistory: [...(FIX.recentSearches || [])],
        settingsTabPC: 'General',
        settingsCategoryAndroid: 'Home',
        settingsCatR1: 'appearance',
        settingsSearch: '',
        playerTabPC: 'lyrics', // lyrics | details (R1 also queue)
        playerBottomSheetTab: '',
        queueDrawer: false,
        contextDockOpen: true, contextDockTab: 'now', // R1 PC dock: now | queue | detail
        volumePopup: false, speedPopup: false,
        lyricsOffsetPopover: false,
        lyricsPreviewLine: 0,
        eqLayoutAndroid: 'faders',
        quarkWebCollapsed: false, quarkQuery: '', quarkInput: '', quarkBusy: false, quarkSelectedMock: null,
        updateState: 'idle', // idle | checking | latest | error | downloaded
        updateSimulated: true,
        lockDragOffset: 0, lockRevealed: false, floatingHover: false,
        companionHoverUnlock: true, companionPage: 0,

        currentId: curId, playing: false, position: FIX.currentPositionSec != null ? FIX.currentPositionSec : 23.4,
        duration: 252, volume: 0.8, muted: false, mode: 'sequential', speed: 1.0,
        stopAfter: false, stopAfterNotice: false,
        abA: null, abB: null,
        sleep: { active: false, mode: 'time', hours: 0, minutes: 30, tracks: 15, remainingSec: 1800, tracksLeft: 15, waitEnd: false, fade: true, lastPresets: [{ h: 1, m: 30 }, { h: 0, m: 15 }] },
        queueIds: [...q201.songs],
        queueIndex: qIdx,
        namedQueues: queues, activeQueueId: q201.id || 201, queuesMax: 20,
        rememberQueuePositions: true, queueConflict: 'replace',

        tracks,
        removedSongs: [], // {key, title, folder, displayName}
        playlists,
        listenDays: deepClone(FIX.listenDays || {}),
        recentSearches: [...(FIX.recentSearches || [])],
        historyKeys: tracks.filter((t) => t.lastPlayed).sort((a, b) => b.lastPlayed - a.lastPlayed).slice(0, 36).map((t) => t.id),
        missingEntries: dedupMissing,
        excluded: [], included: [],
        libraryRoots: [{ name: 'music', path: FIX.musicRootPC || 'C:\\Users\\abcd\\Music' }],

        // Settings flags
        gapless: true, previousAlways: false, fadeInMs: 0, fadeOutMs: 0, normalize: true, eqPerDevice: true, visualizer: true,
        minPlayPercent: 30, jumpQueues: false,
        scanHidden: false, scanOnStart: true, folderHierarchical: false, onlyScanChosen: false, includeOnly: false,
        minDurationSec: 0, developerMode: false,
        closeToTray: true, minimizeToTray: false, globalHotkeys: true,
        desktopLyrics: false, desktopLyricsLocked: false, desktopLyricSize: 34,
        desktopLyricPlayedColor: '#7CFC00', desktopLyricUnplayedColor: '#87CEEB',
        desktopLyricCustomPlayed: false, desktopLyricCustomUnplayed: false, miniPlayerSetting: false,
        lyricsFontSize: this.platform === 'pc' ? 14 : 15, lyricsOpacity: 100, // stored % (Baseline PC 14.0px in screenshot 26)
        onlineLyrics: this.platform === 'pc' ? false : true,
        lyricsProvider: 'auto', lyricsSimplified: true, lyricsTranslation: true, lyricsCacheCount: 6,
        floatingLyrics: false, floatingLyricsLocked: false, floatingFontSize: 26, floatingWidthDp: 320,
        floatingPlayedColor: '#7CFC00', floatingUnplayedColor: '#87CEEB', floatingPlayedCustom: false, floatingUnplayedCustom: false,
        lockScreenPlayer: true, lyricsColorTarget: 'played', lyricsColorDraft: { h: 100, s: 100, v: 100 },

        eq: { enabled: false, preset: 'Flat', gains: [...D.EQ_PRESETS.Flat], preampMode: 'off', headroomDb: 6, boostDb: 3, bass: 0, virtualizer: 0, balance: 100, deviceId: 'speakers', perDevice: true, suggestHeadroom: null },

        selectionMode: false, selected: [], // array of track ids; default EMPTY (never preselected!)
        playlistEditMode: false, reorderMode: false,
        undoBuffer: null,
        modal: null, sheet: null, menu: null, toastList: [],
        scanState: 'done', scanSeen: 47, onboardState: 'fresh', showDebugAlign: false,
        mobileFullscreenSurface: null,
      };

      S.duration = (self.byId.get(S.currentId) || {}).duration || 252;
      return Object.assign(S, overrides);
    },

    // ---- Lookups & derived collections ----
    track(id) { return this.byId.get(id) || this.S.tracks.find((t) => t.id === id) || null; },
    currentTrack() { return this.S.playing !== undefined ? (this.track(this.S.currentId) || null) : null; },
    isRemoved(id) { return !this.S.tracks.some((t) => t.id === id); },
    visibleTracks(includeHidden = false) {
      const s = this.S;
      return s.tracks.filter((t) => {
        if (s.excluded.some((p) => t.folder.toLowerCase().startsWith(p.toLowerCase()))) return false;
        if (s.minDurationSec > 0 && t.duration < s.minDurationSec) return false;
        const inc = s.included.length > 0 && s.included.some((p) => t.folder.toLowerCase().startsWith(p.toLowerCase()));
        const only = s.platform === 'pc' ? s.onlyScanChosen : s.includeOnly;
        if (only && !inc) return false;
        return true;
      });
    },
    activeSort(favorites) {
      const s = this.S;
      if (s.platform === 'pc') return favorites ? { sort: s.pcFavSort, desc: s.pcFavSortDesc } : { sort: s.pcSort, desc: s.pcSortDesc };
      return favorites ? { sort: s.favoriteSortAndroid, desc: s.favoriteSortDescAndroid } : { sort: s.librarySortAndroid, desc: s.librarySortDescAndroid };
    },
    sortedTracks(list, favorites = false, explicitSort = null) {
      const a = this.activeSort(favorites);
      return D.sortTracks(list, explicitSort ? explicitSort.sort : a.sort, explicitSort ? explicitSort.desc : a.desc, favorites);
    },
    getAlbums(sourceTracks) {
      const list = sourceTracks || this.visibleTracks();
      const map = new Map();
      for (const t of list) {
        const k = `${t.album}||${t.artist}`;
        if (!map.has(k)) map.set(k, { key: k, name: t.album, artist: t.artist, songs: [], duration: 0, year: t.year, coverSeed: t.album, albumId: t.androidAlbumId });
        const a = map.get(k); a.songs.push(t.id); a.duration += t.duration;
      }
      return [...map.values()];
    },
    getArtists(sourceTracks) {
      const list = sourceTracks || this.visibleTracks();
      const map = new Map();
      for (const t of list) {
        if (!map.has(t.artist)) map.set(t.artist, { name: t.artist, songs: [], albums: new Set(), duration: 0 });
        const a = map.get(t.artist); a.songs.push(t.id); a.albums.add(t.album); a.duration += t.duration;
      }
      return [...map.values()].map((a) => ({ name: a.name, songs: a.songs, albumCount: a.albums.size, duration: a.duration }))
        .sort((x, y) => D.cmpText(x.name, y.name));
    },
    getFolderTree(sourceTracks) {
      const list = sourceTracks || this.visibleTracks();
      // Nodes keyed by folder path string ('' = root). Each node has name, path, parentPath, direct (track ids), children paths, totalCount, totalDur.
      const nodes = new Map();
      const ensure = (p) => {
        if (nodes.has(p)) return nodes.get(p);
        const norm = p.replace(/\\/g, '/').replace(/\/+$/, '');
        const idx = norm.lastIndexOf('/');
        const parent = idx >= 0 ? norm.slice(0, idx) : '';
        const name = norm ? (idx >= 0 ? norm.slice(idx + 1) : norm) : tRootName(this.S);
        const n = { path: norm, name, parentPath: norm ? parent : null, direct: [], children: [], totalCount: 0, totalDur: 0 };
        nodes.set(norm, n);
        return n;
      };
      function tRootName(s) { return s.platform === 'pc' ? 'music' : 'Music'; }
      const root = ensure('');
      for (const t of list) {
        const parts = String(t.folder || 'Music').split('/').filter(Boolean);
        // Skip leading 'Music' wrapper folder in Android display if all share it.
        let acc = '';
        let prev = root;
        parts.forEach((segName, i) => {
          acc = acc ? `${acc}/${segName}` : segName;
          const n = ensure(acc);
          if (!prev.children.includes(n.path) && n.path !== prev.path) prev.children.push(n.path);
          prev = n;
        });
        prev.direct.push(t.id);
      }
      // Compute aggregates bottom-up
      const all = [...nodes.values()].sort((a, b) => b.path.length - a.path.length);
      for (const n of all) {
        n.totalCount += n.direct.length;
        n.totalDur += n.direct.reduce((acc, id) => acc + (this.track(id)?.duration || 0), 0);
        if (n.path && nodes.has(n.parentPath)) {
          const p = nodes.get(n.parentPath);
          p.totalCount += n.totalCount; p.totalDur += n.totalDur;
        }
      }
      for (const n of all) n.children.sort((a, b) => D.cmpText(nodes.get(a).name, nodes.get(b).name));
      return { nodes, root };
    },
    tracksInFolder(folderPath) {
      const norm = String(folderPath || '').replace(/\\/g, '/').replace(/\/+$/, '');
      const list = this.visibleTracks();
      if (!norm) return list;
      return list.filter((t) => {
        const f = t.folder.replace(/\\/g, '/');
        return f === norm || f.startsWith(norm + '/');
      });
    },
    currentLyricsDoc() {
      const tr = this.currentTrack();
      if (!tr) return { lines: [], empty: true, timed: false };
      if (tr.instrumental) return { lines: [{ time: 0, text: '纯音乐，请欣赏', translation: '' }], timed: false, empty: false, isInstrumentalOnly: true };
      return D.parseLyrics(tr.lyrics || '');
    },
    currentLyricOffset() {
      const tr = this.currentTrack();
      return tr ? (tr.lyricsOffsetMs || 0) : 0;
    },

    // ---- Navigation & IA canonical mapping ----
    canPopHistory() { return this.S.navStack.length > 0; },

    navigate(route, params = {}, opts = {}) {
      const s = this.S;
      this.closeTransientMenus();
      if (!opts.keepModal) s.modal = null;
      if (!opts.keepSheet) s.sheet = null;
      s.menu = null;
      s.lyricsOffsetPopover = false; s.volumePopup = false;
      s.selectionMode = false; s.selected = [];
      s.exitToLauncher = false;
      s.contextDockForceOpen = false;
      s.lockRevealed = route === 'lockscreen' ? false : s.lockRevealed;
      if (route === 'lockscreen') { s.kgPinDraft = ''; s.kgUnlockedDemo = false; }
      s.reorderMode = false;

      // Map 'about' canonical to settings about tab where appropriate (Baseline PC & R1 both).
      if (route === 'about') {
        params = Object.assign({}, params, { settingsCatR1: 'about', settingsTab: 'About' });
      }
      let target = route;
      if (route === 'about' && s.platform === 'pc' && s.design === 'baseline') target = 'settings';
      if (route === 'home' && s.platform === 'pc' && s.design === 'baseline') {
        target = 'folders';
        if (opts.recordHistory !== false) params._noteHomeFallback = true;
      }
      if (route === 'library' && s.platform === 'pc') {
        target = params.libTab || 'songs';
      }
      if (route === 'about' && (s.platform === 'pc' || s.design === 'r1')) {
        // Keep canonical 'about' route and let renderers open Settings About section.
      }

      if (opts.recordHistory !== false && s.route !== target) {
        s.navStack.push({ route: s.route, params: deepClone(s.navParams || {}), homeSection: s.homeSectionAndroid, libTab: s.libraryTabAndroid, folderPath: s.folderPath });
        if (s.navStack.length > 60) s.navStack.shift();
      }

      if (target === 'player' && s.platform === 'pc' && s.design === 'r1' && s.route !== 'player') s.playerTabPC = 'lyrics';
      s.route = target;
      s.navParams = Object.assign({}, params);
      if (params.folderPath != null) s.folderPath = params.folderPath;

      // Sync platform-specific substate so switchers / back handlers read consistent values.
      if (target === 'settings') {
        if (params.settingsTab) s.settingsTabPC = params.settingsTab;
        if (params.settingsCategory) s.settingsCategoryAndroid = params.settingsCategory;
        if (params.settingsCatR1) s.settingsCatR1 = params.settingsCatR1;
        if (params._r1cat) s.settingsCatR1 = params._r1cat;
      }
      if (params.libTab && s.platform === 'android') {
        s.libraryTabAndroid = params.libTab;
        if (params.libTab === 'favorites') s.homeSectionAndroid = s.design === 'baseline' ? 'Favorites' : s.homeSectionAndroid;
        else s.homeSectionAndroid = s.design === 'baseline' ? 'Library' : s.homeSectionAndroid;
      }
      if (s.platform === 'android' && (s.design === 'baseline' || s.iaMode === 'legacy')) {
        if (['songs', 'albums', 'artists', 'recent', 'leaderboard', 'history', 'bookmarks'].includes(target)) {
          s.homeSectionAndroid = 'Library';
          s.libraryTabAndroid = target === 'leaderboard' ? 'leaderboard' : target;
        } else if (target === 'favorites') {
          s.homeSectionAndroid = 'Favorites'; s.libraryTabAndroid = 'favorites';
        } else if (target === 'playlists') {
          s.homeSectionAndroid = 'Playlists';
        } else if (target === 'folders') {
          s.homeSectionAndroid = 'Folders';
        } else if (target === 'home') {
          s.homeSectionAndroid = 'Home';
        }
      }
      if (s.platform === 'android' && s.design === 'r1' && s.iaMode === 'legacy') {
        if (target === 'library') { s.homeSectionAndroid = 'Library'; s.libraryTabAndroid = params.libTab || s.libraryTabAndroid || 'songs'; }
        if (target === 'favorites') { s.homeSectionAndroid = 'Favorites'; s.libraryTabAndroid = 'favorites'; }
        if (target === 'playlists') s.homeSectionAndroid = 'Playlists';
        if (target === 'folders') s.homeSectionAndroid = 'Folders';
        if (target === 'home') s.homeSectionAndroid = 'Home';
      }

      // Android non-route home-section targets for Baseline Favorites etc.
      if (s.platform === 'android' && (s.design === 'baseline' || s.iaMode === 'legacy')) {
        const submap = {
          songs: ['Library', 'songs'], albums: ['Library', 'albums'], artists: ['Library', 'artists'],
          recent: ['Library', 'recent'], leaderboard: ['Library', 'leaderboard'], history: ['Library', 'history'],
          bookmarks: ['Library', 'bookmarks'], favorites: ['Favorites', 'favorites'],
          playlists: ['Playlists', 'playlists'], folders: ['Folders', 'folders'], library: ['Library', s.libraryTabAndroid || 'songs'],
        };
        if (submap[target]) {
          s.homeSectionAndroid = submap[target][0];
          s.libraryTabAndroid = submap[target][1];
          s.route = 'home';
        }
      }
      if (s.platform === 'android' && s.design === 'r1' && s.iaMode === 'legacy') {
        const submap = { songs: ['Library', 'songs'], albums: ['Library', 'albums'], artists: ['Library', 'artists'], recent: ['Library', 'recent'], leaderboard: ['Library', 'leaderboard'], history: ['Library', 'history'], bookmarks: ['Library', 'bookmarks'], favorites: ['Favorites', 'favorites'], playlists: ['Playlists', 'playlists'], folders: ['Folders', 'folders'], library: ['Library', params.libTab || s.libraryTabAndroid || 'songs'] };
        if (submap[target]) { s.homeSectionAndroid = submap[target][0]; s.libraryTabAndroid = submap[target][1]; s.route = 'home'; }
      }

      if (params.recordSearch && s.searchQuery && s.searchQuery.trim()) {
        const q = s.searchQuery.trim();
        s.searchHistory = [q, ...s.searchHistory.filter((x) => x !== q)].slice(0, 12);
      }

      this.render({ full: true });
      this.broadcastState();
    },

    // Android hardware/gesture Back + PC back button.
    back() {
      const s = this.S;
      // Esc-like layer dismissal (also used by Android Back).
      if (s.menu) { s.menu = null; this.render({ overlayOnly: true }); return true; }
      if (s.lyricsOffsetPopover || s.volumePopup || s.speedPopup) { s.lyricsOffsetPopover = s.volumePopup = s.speedPopup = false; this.render({ overlayOnly: true }); return true; }
      if (s.modal) { s.modal = null; this.render({ overlayOnly: true }); return true; }
      if (s.sheet) { s.sheet = null; this.render({ overlayOnly: true }); return true; }
      if (s.queueDrawer) { s.queueDrawer = false; this.render({ full: true }); return true; }
      if (s.selectionMode || s.selected.length || s.reorderMode) {
        s.selectionMode = false; s.selected = []; s.reorderMode = false; this.render({ full: true }); return true;
      }
      if (s.exitToLauncher) { s.exitToLauncher = false; this.render({ full: true }); return true; }
      if (s.route === 'lockscreen' && s.lockRevealed) { s.lockRevealed = false; this.render({ full: true }); return true; }

      if (s.platform === 'android') {
        if (s.route === 'settings' && (s.design === 'baseline' || s.iaMode === 'legacy') && s.settingsCategoryAndroid !== 'Home') {
          s.settingsCategoryAndroid = 'Home'; this.render({ full: true }); return true;
        }
        if (s.route === 'home' && s.homeSectionAndroid !== 'Home') {
          s.homeSectionAndroid = 'Home'; s.folderPath = ''; this.render({ full: true }); return true;
        }
        // Player / lyrics viewer / sheets: pop stack
        if (s.navStack.length > 0) {
          const prev = s.navStack.pop();
          s.route = prev.route; s.navParams = prev.params || {};
          if (prev.homeSection != null) s.homeSectionAndroid = prev.homeSection;
          if (prev.libTab != null) s.libraryTabAndroid = prev.libTab;
          if (prev.folderPath != null) s.folderPath = prev.folderPath;
          this.render({ full: true }); this.broadcastState();
          return true;
        }
        const tabRoots = s.design === 'r1' && s.iaMode !== 'legacy' ? ['home', 'library', 'search', 'queues-hub'] : ['home'];
        if (!tabRoots.includes(s.route) || (s.route === 'queues-hub' && s.iaMode !== 'legacy')) {
          s.route = 'home'; s.homeSectionAndroid = 'Home'; this.render({ full: true }); this.broadcastState(); return true;
        }
        if (s.route === 'library' || s.route === 'search') { s.route = 'home'; this.render({ full: true }); this.broadcastState(); return true; }
        // Root back exits to simulated Android launcher.
        s.exitToLauncher = true; this.render({ full: true }); return true;
      }

      // PC Back (breadcrumb back / Escape / back arrow)
      if (s.folderPath) { s.folderPath = ''; this.render({ full: true }); return true; }
      if (s.route === 'player') { s.route = s.lastNonPlayerRoute || 'folders'; if (s.design === 'r1') s.playerTabPC = 'lyrics'; s.r1ToolsPop = false; this.render({ full: true }); return true; }
      if (s.navStack.length > 0) {
        const prev = s.navStack.pop();
        s.route = prev.route; s.navParams = prev.params || {};
        this.render({ full: true }); this.broadcastState(); return true;
      }
      if (s.searchQuery) { s.searchQuery = ''; this.render({ full: true }); return true; }
      return false;
    },

    pcEscape() {
      const s = this.S;
      const hadR1Tools = !!s.r1ToolsPop;
      if (s.menu || hadR1Tools || s.lyricsOffsetPopover || s.volumePopup || s.speedPopup) {
        s.menu = null; s.r1ToolsPop = false; s.lyricsOffsetPopover = s.volumePopup = s.speedPopup = false;
        this.render({ full: hadR1Tools });
        return;
      }
      if (s.modal) { s.modal = null; this.render({ overlayOnly: true }); return; }
      if (s.queueDrawer) { s.queueDrawer = false; this.render({ full: true }); return; }
      if (s.route === 'player') { s.route = s.lastNonPlayerRoute || 'folders'; if (s.design === 'r1') s.playerTabPC = 'lyrics'; s.r1ToolsPop = false; this.render({ full: true }); return; }
      if (s.selected.length || s.selectionMode) { s.selected = []; s.selectionMode = false; this.render({ full: true }); return; }
      if (s.searchQuery) { s.searchQuery = ''; this.render({ full: true }); return; }
      this.back();
    },

    closeTransientMenus() {
      this.S.menu = null; this.S.lyricsOffsetPopover = false; this.S.volumePopup = false; this.S.speedPopup = false;
    },

    switchDesign(design, opts = {}) {
      const s = this.S;
      if (design === s.design) return;
      const from = s.design;
      // Map settings category across designs so same content is shown.
      const pcTabToR1 = { General: 'appearance', Library: 'library-scan', Lyrics: 'lyrics', Desktop: 'system', Data: 'data', About: 'about', Playback: 'playback-audio' };
      const r1ToPcTab = { appearance: 'General', 'playback-audio': 'General', 'library-scan': 'Library', lyrics: 'Lyrics', system: 'Desktop', data: 'Data', about: 'About' };
      const anCatToR1 = { Home: 'appearance', General: 'appearance', Playback: 'playback-audio', Library: 'library-scan', Lyrics: 'lyrics', Data: 'data', About: 'about' };
      const r1ToAnCat = { appearance: 'General', 'playback-audio': 'Playback', 'library-scan': 'Library', lyrics: 'Lyrics', system: 'Playback', data: 'Data', about: 'Home' };

      if (s.route === 'settings') {
        if (design === 'r1') {
          if (s.platform === 'pc') s.settingsCatR1 = s.settingsTabPC === 'General' && s.navParams.r1Cat ? s.navParams.r1Cat : pcTabToR1[s.settingsTabPC] || 'appearance';
          else s.settingsCatR1 = anCatToR1[s.settingsCategoryAndroid] || 'appearance';
        } else {
          s.settingsTabPC = r1ToPcTab[s.settingsCatR1] || 'General';
          s.settingsCategoryAndroid = r1ToAnCat[s.settingsCatR1] || 'Home';
          if (s.settingsCatR1 === 'playback-audio' && s.platform === 'android') s.settingsCategoryAndroid = 'Playback';
        }
      }
      if (design === 'baseline') s.iaMode = 'legacy';
      else if (from === 'baseline') s.iaMode = 'new';
      s.design = design;
      s.modal = null; s.sheet = null; s.menu = null; s.selectionMode = false; s.selected = [];

      // Route canonical reconciliation so both frames show the same logical screen.
      let r = s.route;
      if (s.platform === 'android' && r === 'home') {
        if (design === 'baseline') {
          if (s.homeSectionAndroid === 'Library') r = 'home';
        } else if (s.iaMode !== 'legacy') {
          s.route = s.homeSectionAndroid === 'Library' ? 'library' : 'home';
        }
      }
      // Accent compatibility: Baseline Android has no gold/cobalt/violet same id (sky instead of cobalt; no gold).
      if (design === 'baseline' && s.platform === 'android') {
        if (s.accent === 'gold') s.accent = 'ember';
        if (s.accent === 'cobalt') s.accent = 'sky';
        if (s.accent === 'violet') s.accent = 'violet';
      }
      if (design === 'baseline' && s.platform === 'pc') {
        if (s.accent === 'violet') s.accent = 'rose';
        if (s.accent === 'cobalt') s.accent = 'cobalt';
      }
      if (design === 'r1' && s.accent === 'sky') s.accent = 'cobalt';

      this.render({ full: true });
      this.broadcastState();
    },

    // ---- Playback ----
    liveQueueIds() { return this.S.queueIds.filter((id) => this.track(id)); },

    playTrack(id, listIds = null, opts = {}) {
      const s = this.S, tr = this.track(id);
      if (!tr) return;
      const list = (listIds && listIds.length ? listIds.slice() : (this.liveQueueIds().includes(id) ? this.liveQueueIds() : [id])).filter((x) => this.track(x));
      if (!list.includes(id)) list.push(id);
      s.queueIds = list;
      s.queueIndex = Math.max(0, list.indexOf(id));
      s.currentId = id;
      s.position = opts.resumeSec != null ? opts.resumeSec : 0;
      s.duration = tr.duration;
      s.stopAfterNotice = false;
      s.playing = opts.autoPlay !== false;
      s.lastNonPlayerRoute = s.route === 'player' ? s.lastNonPlayerRoute : s.route;
      tr.lastPlayed = Math.floor(Date.now() / 1000);
      if (!s.historyKeys.includes(id)) s.historyKeys.unshift(id); else { s.historyKeys = [id, ...s.historyKeys.filter((k) => k !== id)]; }
      if (s.design === 'baseline' || opts.renderFull) this.render({ full: true });
      else { this.render({ full: true }); }
      this.broadcastState();
    },

    playContext(listIds, startPos = 0, shuffle = false) {
      if (!listIds || !listIds.length) return;
      let ids = listIds.filter((id) => this.track(id));
      if (!ids.length) return;
      if (shuffle) {
        // Deterministic rotate/shuffle order seeded by first item so no Math.random layout jitter.
        const offset = Math.abs(D.javaHash(ids[0] + ':' + ids.length)) % ids.length;
        ids = ids.slice(offset).concat(ids.slice(0, offset));
        this.S.mode = 'shuffle';
      }
      const target = ids[Math.min(startPos, ids.length - 1)];
      this.playTrack(target, ids, { autoPlay: true });
    },

    togglePlay() {
      const s = this.S;
      if (!this.track(s.currentId)) { const first = this.visibleTracks()[0]; if (first) { this.playTrack(first.id, this.visibleTracks().map((t) => t.id)); } return; }
      if (s.stopAfterNotice && !s.playing) { s.stopAfterNotice = false; s.playing = true; }
      else s.playing = !s.playing;
      this.render({ partialPlayback: true });
      this.syncPlaybackDom(true);
      this.broadcastState({ light: true });
    },

    nextTrack(user = true) {
      const s = this.S;
      const q = this.liveQueueIds();
      if (!q.length) return;
      let idx = q.indexOf(s.currentId);
      if (idx < 0) idx = s.queueIndex >= 0 && s.queueIndex < q.length ? s.queueIndex : 0;
      let nextIdx;
      if (s.mode === 'shuffle') nextIdx = (idx + 3) % q.length;
      else if (s.mode === 'one' && !user) nextIdx = idx;
      else nextIdx = idx + 1;
      if (nextIdx >= q.length) {
        if (s.mode === 'all' || s.mode === 'shuffle' || user) nextIdx = 0;
        else { s.playing = false; s.position = this.track(s.currentId).duration; this.syncPlaybackDom(true); return; }
      }
      const nextId = q[nextIdx];
      s.queueIndex = nextIdx; s.currentId = nextId; s.position = 0; s.duration = this.track(nextId).duration;
      s.stopAfter = false; s.stopAfterNotice = false;
      if (s.abA != null) { s.abA = null; s.abB = null; }
      this.track(nextId).lastPlayed = Math.floor(Date.now() / 1000);
      this.render({ full: true });
      this.broadcastState();
    },

    prevTrack() {
      const s = this.S;
      const tr = this.currentTrack();
      if (tr && s.position > 10 && !s.previousAlways) {
        s.position = 0; this.syncPlaybackDom(true); this.toast(this.t('Restarted from beginning', '已从头播放'));
        return;
      }
      const q = this.liveQueueIds();
      if (!q.length) return;
      let idx = q.indexOf(s.currentId);
      if (idx <= 0) idx = q.length - 1; else idx = idx - 1;
      const id = q[idx];
      s.queueIndex = idx; s.currentId = id; s.position = 0; s.duration = this.track(id).duration;
      this.render({ full: true });
      this.broadcastState();
    },

    cycleMode() {
      const order = ['sequential', 'all', 'one', 'shuffle'];
      const s = this.S;
      s.mode = order[(order.indexOf(s.mode) + 1) % order.length];
      this.toast(D.modeMeta(s.mode, s.lang).label);
      this.render({ full: true });
      this.broadcastState();
    },

    seekTo(sec) {
      const s = this.S, tr = this.currentTrack();
      const dur = tr ? tr.duration : 252;
      s.position = clamp(Number(sec) || 0, 0, dur);
      this.syncPlaybackDom(true);
      this.broadcastState({ light: true });
    },

    seekFraction(f) { this.seekTo((this.currentTrack()?.duration || 252) * clamp(f, 0, 1)); },

    toggleFavorite(id) {
      const s = this.S, tr = this.track(id);
      if (!tr) return;
      tr.favorite = !tr.favorite;
      tr.favoriteAt = Math.floor(Date.now() / 1000);
      // Patch heart buttons in place for crisp feedback without full page re-render (unless Favorites list).
      document.querySelectorAll(`[data-act="toggle-favorite"][data-key="${CSS.escape(id)}"], [data-act="toggle-favorite-current"][data-key="${CSS.escape(id)}"]`).forEach((btnEl) => {
        btnEl.classList.toggle('is-fav', tr.favorite);
        btnEl.classList.toggle('fav', tr.favorite);
        btnEl.style.color = tr.favorite ? D.FAV_RED : '';
        btnEl.innerHTML = U.heartSvg(tr.favorite, btnEl.classList.contains('m3-fav-btn') ? 24 : 22);
      });
      const row = document.querySelector(`.pc-srow[data-row-key="${CSS.escape(id)}"] .pc-srow-text`);
      if (row) {
        const has = row.parentElement.querySelector('.pc-inline-heart');
        if (tr.favorite && !has) row.insertAdjacentHTML('beforebegin', `<span class="pc-inline-heart">${window.LiltIcons.icon('heart', { filled: true })}</span>`);
        if (!tr.favorite && has) has.remove();
      }
      const inFavView = (s.platform === 'android' && ((s.route === 'home' && s.homeSectionAndroid === 'Favorites') || (s.route === 'library' && s.libraryTabAndroid === 'favorites') || (s.route === 'favorites')))
        || (s.platform === 'pc' && s.route === 'favorites') || s.navParams.onlyFavorites;
      if (inFavView) this.render({ full: true });
      this.broadcastState({ light: true });
    },

    toggleCurrentFavorite() {
      const s = this.S;
      if (s.currentId) this.toggleFavorite(s.currentId);
    },

    setFavoriteBatch(ids, fav) {
      for (const id of ids) { const t = this.track(id); if (t) { t.favorite = fav; t.favoriteAt = Math.floor(Date.now() / 1000); } }
      this.render({ full: true });
    },

    addToQueue(ids, next = false) {
      const s = this.S;
      const clean = ids.filter((id) => this.track(id));
      if (!clean.length) return;
      if (!s.queueIds.length || !this.track(s.currentId)) {
        s.queueIds = clean.slice(); s.queueIndex = 0; s.currentId = clean[0]; s.position = 0; s.duration = this.track(clean[0]).duration;
      } else if (next) {
        const curPos = s.queueIds.indexOf(s.currentId);
        const insertAt = curPos >= 0 ? curPos + 1 : s.queueIds.length;
        // Remove duplicates then insert next
        const without = s.queueIds.filter((id) => !clean.includes(id));
        const adjInsert = Math.min(insertAt, without.length);
        without.splice(adjInsert, 0, ...clean);
        s.queueIds = without;
      } else {
        s.queueIds = s.queueIds.concat(clean);
      }
      this.toast(s.platform === 'android' ? this.t('Added to queue', '已加入队列') : this.t(`Added ${clean.length} to queue`, `已加入 ${clean.length} 首到队列`));
      document.querySelectorAll('[data-swipe-row].swipe-open').forEach((el) => { el.classList.remove('swipe-open'); el.style.transform = ''; });
      this.render({ queueOnly: true });
    },

    removeFromLiveQueue(index) {
      const s = this.S;
      if (index < 0 || index >= s.queueIds.length) return;
      const curId = s.currentId;
      s.queueIds.splice(index, 1);
      s.queueIndex = Math.max(0, s.queueIds.indexOf(curId));
      this.render({ full: true });
    },

    // ---- Playlists & Queues CRUD ----
    findPlaylist(id) { return this.S.playlists.find((p) => String(p.id) === String(id)); },
    findQueue(id) { return this.S.namedQueues.find((q) => String(q.id) === String(id)); },

    createPlaylist(name, keys = []) {
      const s = this.S;
      const clean = String(name || '').trim();
      if (!clean) return false;
      const exists = s.playlists.find((p) => p.name === clean);
      if (exists) { this.addToPlaylist([exists.id], keys, true); return true; }
      const id = Math.max(100, ...s.playlists.map((p) => Number(p.id) || 100)) + 1;
      s.playlists.push({ id, name: clean, songs: [...new Set(keys.filter((k) => this.track(k)))], missing: [], created: Math.floor(Date.now() / 1000), updated: Math.floor(Date.now() / 1000) });
      this.toast(this.t('Playlist created', '歌单已创建'));
      return true;
    },

    addToPlaylist(playlistIds, keys, includeFavorites = false) {
      const s = this.S;
      let addedTotal = 0;
      const keyList = [...new Set(keys.filter((k) => this.track(k)))];
      for (const pid of playlistIds) {
        const p = this.findPlaylist(pid);
        if (!p) continue;
        for (const k of keyList) if (!p.songs.includes(k)) { p.songs.push(k); addedTotal++; }
      }
      if (includeFavorites) this.setFavoriteBatchSilent(keyList, true);
      if (includeFavorites) this.toast(this.t('Added to favorites', '已加入收藏'));
      else if (addedTotal > 0) this.toast(this.t(`Added ${addedTotal} song(s)`, `已添加 ${addedTotal} 首歌曲`));
      else this.toast(this.t('Already in the selected playlists', '已在所选歌单中'));
      this.render({ full: true });
      this.broadcastState();
    },

    setFavoriteBatchSilent(ids, fav) {
      for (const id of ids) { const t = this.track(id); if (t) { t.favorite = fav; t.favoriteAt = Math.floor(Date.now() / 1000); } }
    },

    removeFromPlaylist(playlistId, keys, withUndo = true) {
      const s = this.S, p = this.findPlaylist(playlistId);
      if (!p) return;
      const removed = [];
      p.songs.forEach((k, idx) => { if (keys.includes(k)) removed.push({ key: k, pos: idx }); });
      p.songs = p.songs.filter((k) => !keys.includes(k));
      if (withUndo && removed.length) {
        s.undoBuffer = { type: 'playlist-remove', playlistId, removed };
        this.toast(s.lang === 'zh' ? `已移除 ${removed.length} 首歌曲` : (removed.length === 1 ? 'Removed 1 song' : `Removed ${removed.length} songs`), { undo: true });
      }
      s.selectionMode = false; s.selected = [];
      this.render({ full: true });
    },

    undoLast() {
      const s = this.S, u = s.undoBuffer;
      if (!u) return;
      s.toastList = [];
      if (u.type === 'playlist-remove') {
        const p = this.findPlaylist(u.playlistId);
        if (p) {
          removedSort(u.removed).forEach(({ key, pos }) => { if (!p.songs.includes(key)) p.songs.splice(Math.min(pos, p.songs.length), 0, key); });
          this.toast(this.t('Restored removed songs', '已恢复移除的歌曲'));
        }
      }
      s.undoBuffer = null;
      document.querySelectorAll('.toast').forEach((el) => el.remove());
      this.render({ full: true });
    },

    saveCurrentAsQueue(name) {
      const s = this.S;
      const clean = String(name || '').trim() || this.t('Queue', '队列');
      const existing = s.namedQueues.find((q) => q.name === clean);
      if (existing) {
        if (s.queueConflict === 'merge') {
          existing.songs = [...existing.songs, ...s.queueIds.filter((id) => !existing.songs.includes(id))];
        } else {
          existing.songs = [...s.queueIds]; existing.index = s.queueIndex; existing.positionSec = s.position;
        }
        existing.updated = Math.floor(Date.now() / 1000);
      } else {
        if (s.namedQueues.length >= s.queuesMax) { this.toast(this.t('Queue limit reached (20)', '最多保存 20 个命名队列')); return false; }
        const id = Math.max(200, ...s.namedQueues.map((q) => Number(q.id) || 200)) + 1;
        s.namedQueues.unshift({ id, name: clean, songs: [...s.queueIds], index: s.queueIndex, positionSec: s.position, updated: Math.floor(Date.now() / 1000) });
      }
      this.toast(this.t('Queue ready', `队列已就绪`));
      this.render({ full: true });
      return true;
    },

    createNamedQueue(name, keys = []) {
      const s = this.S;
      const clean = String(name || '').trim() || this.t('Queue', '队列');
      return this.saveQueueWithSongs(clean, keys);
    },
    saveQueueWithSongs(clean, keys) {
      const s = this.S;
      const existing = s.namedQueues.find((q) => q.name === clean);
      if (existing) {
        if (s.queueConflict === 'merge') existing.songs = [...existing.songs, ...keys.filter((k) => !existing.songs.includes(k))];
        else existing.songs = [...keys];
        this.toast(this.t('Queue updated', '队列已更新'));
      } else {
        if (s.namedQueues.length >= s.queuesMax) { this.toast(this.t('Up to 20 named queues', '最多 20 个命名队列')); return false; }
        const id = Math.max(200, ...s.namedQueues.map((q) => Number(q.id) || 200)) + 1;
        s.namedQueues.unshift({ id, name: clean, songs: [...keys], index: 0, positionSec: 0, updated: Math.floor(Date.now() / 1000) });
        this.toast(this.t('Queue ready', '队列已就绪'));
      }
      this.render({ full: true });
      return true;
    },

    playNamedQueue(qid, shuffle = false) {
      const s = this.S, q = this.findQueue(qid);
      if (!q || !q.songs.length) { this.toast(this.t('This queue is empty', '这个队列是空的')); return; }
      const ids = q.songs.filter((id) => this.track(id));
      if (!ids.length) return;
      const resumeIdx = s.rememberQueuePositions ? clamp(q.index || 0, 0, ids.length - 1) : 0;
      const resumePos = s.rememberQueuePositions ? (q.positionSec || 0) : 0;
      const pickIdx = shuffle ? Math.abs(D.javaHash(q.name)) % ids.length : resumeIdx;
      s.activeQueueId = q.id;
      this.playTrack(ids[pickIdx], ids, { resumeSec: shuffle ? 0 : resumePos });
      this.toast(this.t('Playing queue', '正在播放队列') + ' · ' + q.name);
    },

    deleteQueue(qid) {
      const s = this.S;
      s.namedQueues = s.namedQueues.filter((q) => String(q.id) !== String(qid));
      if (String(s.activeQueueId) === String(qid)) s.activeQueueId = s.namedQueues[0]?.id || -1;
      this.toast(this.t('Queue deleted', '已删除队列'));
      this.render({ full: true });
    },

    deletePlaylist(pid) {
      const s = this.S;
      s.playlists = s.playlists.filter((p) => String(p.id) !== String(pid));
      this.toast(this.t('Playlist deleted', '已删除歌单'));
      this.render({ full: true });
    },

    deleteSong(id, alsoFile) {
      const s = this.S, tr = this.track(id);
      if (!tr) return;
      s.removedSongs.push({ key: tr.pcKey, title: tr.title, folder: tr.folder, displayName: tr.displayName });
      s.tracks = s.tracks.filter((t) => t.id !== id);
      this.byId.delete(id);
      s.queueIds = s.queueIds.filter((k) => k !== id);
      for (const p of s.playlists) p.songs = p.songs.filter((k) => k !== id);
      for (const q of s.namedQueues) q.songs = q.songs.filter((k) => k !== id);
      s.missingEntries = s.missingEntries.filter((m) => m.key !== tr.pcKey);
      s.selected = s.selected.filter((k) => k !== id);
      if (s.currentId === id) {
        if (s.queueIds.length) { const nx = s.queueIds[Math.min(s.queueIndex, s.queueIds.length - 1)]; s.currentId = nx; s.position = 0; s.duration = this.track(nx)?.duration || 0; }
        else { s.currentId = s.tracks[0]?.id || ''; s.position = 0; }
      }
      s.modal = null;
      if (s.route === 'tags' || s.route === 'lyrics-edit' || s.route === 'lyrics-view') s.route = s.platform === 'android' ? 'home' : 'songs';
      this.toast(alsoFile ? this.t('Removed from library & deleted local file (simulated)', '已从曲库移除并删除本地文件（模拟）') : this.t('Removed from library. File stays on disk.', '已从曲库移除，文件保留在磁盘'));
      this.render({ full: true });
    },

    restoreRemoved() {
      const s = this.S;
      let restored = 0;
      for (const r of s.removedSongs) {
        const orig = FIX.tracks.find((t) => t.pcKey === r.key);
        if (orig && !this.track(orig.id)) { s.tracks.push(Object.assign(deepClone(orig), { baseTitle: orig.title, baseArtist: orig.artist, baseAlbum: orig.album, baseYear: orig.year, baseTrack: orig.track })); this.byId.set(orig.id, s.tracks[s.tracks.length - 1]); restored++; }
      }
      s.removedSongs = [];
      s.tracks.sort((a, b) => String(a.id).localeCompare(String(b.id)));
      this.toast(restored ? this.t(`Restored ${restored} song(s)`, `已恢复 ${restored} 首歌曲`) : this.t('Restored removed songs list', '已恢复已移除列表'));
      this.render({ full: true });
    },

    // ---- Modals / Sheets / Menus helpers ----
    openModal(kind, data = {}) {
      this.S.menu = null;
      const s = this.S;
      // R1 Android selection & lyrics-search surfaces are true BottomSheets: route state into s.sheet
      // so close-sheet, Back and sheet state handlers always act on the right object.
      if (s.platform === 'android' && s.design === 'r1') {
        if (kind === 'lyrics-search') return this.openSheet('lyrics-search', data);
        if (kind === 'add-to-playlist') return this.openSheet('add-to-playlist', data);
        if (kind === 'add-songs' || kind === 'add-songs-to-playlist') return this.openSheet('add-songs', data);
      }
      s.modal = Object.assign({ kind }, data);
      // Initialize drafts if needed
      if (kind === 'lyrics-search' && !s.modal.keyword) {
        const tr = this.track(data.key || s.currentId);
        s.modal.keyword = tr ? `${tr.title} ${tr.artist}` : '';
        s.modal.selectedIdx = 0;
        s.modal.searched = data.searched !== false;
        s.modal.previewTab = 'candidates';
        s.modal.previewLoading = false;
      }
      if (kind === 'quark-link') {
        if (!s.modal.input) s.modal.input = data.input || '';
      }
      if (kind === 'sleep-timer') {
        if (s.modal.hours == null) { s.modal.hours = s.sleep.hours || 0; s.modal.minutes = s.sleep.minutes != null ? s.sleep.minutes : 15; s.modal.songs = s.sleep.tracks || 10; s.modal.mode = s.sleep.mode || 'time'; s.modal.waitEnd = s.sleep.waitEnd; s.modal.fade = s.sleep.fade; }
      }
      if (kind === 'speed' && s.modal.value == null) s.modal.value = s.speed;
      if (kind === 'delete-song' && s.modal.deleteFile == null) s.modal.deleteFile = false;
      if (kind === 'color-picker') {
        const col = s.lyricsColorTarget === 'played' ? s.floatingPlayedColor : s.floatingUnplayedColor;
        s.modal.colorHex = col;
      }
      this.render({ overlayOnly: true });
    },

    openSheet(kind, data = {}) {
      const s = this.S;
      s.menu = null;
      const sh = Object.assign({ kind }, data);
      if (kind === 'lyrics-search') {
        if (sh.keyword == null) {
          const tr = this.track(sh.key || s.currentId);
          sh.keyword = tr ? `${tr.title} ${tr.artist}` : '';
        }
        if (sh.selectedIdx == null) sh.selectedIdx = 0;
        if (sh.previewTab == null) sh.previewTab = 'candidates';
        sh.loading = false; sh.previewLoading = false;
      } else if (kind === 'add-to-playlist') {
        if (!sh.keys && sh.key) sh.keys = String(sh.key).split(',').filter(Boolean);
        sh.selected = sh.selected || [];
        sh.favorite = !!sh.favorite;
        sh.new_name = sh.new_name || sh.newName || '';
      } else if (kind === 'add-songs') {
        sh.query = sh.query || '';
        sh.selected = sh.selected || [];
      }
      s.sheet = sh;
      this.render({ overlayOnly: true });
    },

    openMenu(kind, anchorRect = null, data = {}) {
      const s = this.S;
      let rect = null;
      if (anchorRect && typeof anchorRect === 'object') {
        const l = Number(anchorRect.left) || 0, t = Number(anchorRect.top) || 0;
        rect = {
          left: l, top: t,
          right: anchorRect.right != null ? Number(anchorRect.right) : l + (Number(anchorRect.width) || 0),
          bottom: anchorRect.bottom != null ? Number(anchorRect.bottom) : t + (Number(anchorRect.height) || 0),
          width: Number(anchorRect.width) || 0, height: Number(anchorRect.height) || 0,
        };
      }
      s.menu = Object.assign({ kind, rect }, data);
      if (!s.menu.rect) s.menu.rect = rect;
      this.render({ overlayOnly: true });
    },

    // Locate a visible on-screen trigger button rect for a given menu kind (used by scenes & LiltFrame.openMenu).
    findMenuAnchorRect(kind, data = {}) {
      const vh = window.innerHeight || document.documentElement.clientHeight || 800;
      const vis = (sel) => Array.from(document.querySelectorAll('#app ' + sel)).filter((el) => {
        const r = el.getBoundingClientRect();
        return r.width > 0 && r.height > 0 && r.bottom > 0 && r.top < vh;
      });
      const byDs = (list, attr, val) => val == null ? [] : list.filter((el) => String(el.dataset[attr]) === String(val));
      let cands = [];
      if (kind === 'sort') {
        cands = vis('[data-act="open-sort-menu-r1"], [data-act="open-sort-menu"], [data-act="pc-open-sort-menu"]');
        if (cands.length) cands.sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top);
      } else if (kind === 'song-row') {
        const allRows = vis('[data-act="row-menu"]');
        cands = byDs(allRows, 'key', data.key);
        if (!cands.length) cands = allRows;
      } else if (kind === 'player-overflow') {
        cands = vis('[data-act="player-overflow-menu"]');
      } else if (kind === 'playlist-overflow') {
        const pool = vis('[data-act="playlist-overflow"], [data-act="pc-pl-more-r1"]');
        cands = byDs(pool, 'id', data.id);
        if (!cands.length) cands = pool;
      } else if (kind === 'queue-overflow') {
        const pool = vis('[data-act="queue-overflow"]');
        cands = byDs(pool, 'id', data.id);
        if (!cands.length) cands = pool;
      } else if (kind === 'queue-card') {
        const pool = vis('[data-act="queue-card-more"], [data-act="pc-queue-more"]');
        cands = byDs(pool, 'id', data.id);
        if (!cands.length) cands = pool;
      } else if (kind === 'theme') {
        cands = vis('[data-act="open-theme-menu"], [data-act="open-theme-menu-r1"]');
      }
      if (cands.length) {
        const r = cands[0].getBoundingClientRect();
        return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
      }
      // Fallback: below top-right toolbar area on Android, near top-right on PC (never screen-center on Android).
      const overlay = document.getElementById('overlay');
      const hr = overlay ? overlay.getBoundingClientRect() : { left: 0, right: window.innerWidth || 411, top: 0 };
      const rightX = Store.S && Store.S.platform === 'android' ? hr.right - 12 : hr.right - 24;
      return { left: rightX - 44, right: rightX, top: hr.top + 88, bottom: hr.top + 124, width: 44, height: 36 };
    },

    toast(text, opts = {}) {
      const s = this.S;
      if (!s.toastList) s.toastList = [];
      const id = ++this._toastSeq;
      s.toastList.push({ id, text, undo: !!opts.undo });
      if (s.toastList.length > 2) s.toastList = s.toastList.slice(-2);
      this.renderToasts();
      if (!s.freeze) {
        setTimeout(() => {
          if (!this.S) return;
          this.S.toastList = (this.S.toastList || []).filter((t) => t.id !== id);
          this.renderToasts();
        }, opts.duration || 3400);
      }
    },

    renderToasts() {
      const host = document.getElementById('toast-layer');
      if (!host) return;
      const list = this.S.toastList || [];
      host.innerHTML = list.map((t) => `<div class="toast"><span>${esc(t.text)}</span>${t.undo ? `<span class="toast-undo" data-act="undo-last">${esc(this.t('Undo', '撤销'))}</span>` : ''}</div>`).join('');
    },

    // ---- Rendering ----
    applyTheme() {
      const s = this.S;
      const root = document.getElementById('app') || document.body;
      const accentId = s.design === 'r1' ? (s.accent === 'sky' ? 'cobalt' : s.accent) : s.accent;
      D.applyThemeVars(document.documentElement, {
        design: s.design, platform: s.platform, pack: s.pack, mode: s.theme, accentId,
        lang: s.lang, fontScale: s.fontScale, customWallpaper: s.customWallpaper,
        systemDark: s.systemDark, daylight: s.daylight, hasWallpaper: true,
        wallpaperScrim: s.pack === 'custom' ? 0.56 : 0.42,
      });
      // Also mirror onto #app for strict scoping in previews.
      D.applyThemeVars(root, {
        design: s.design, platform: s.platform, pack: s.pack, mode: s.theme, accentId,
        lang: s.lang, fontScale: s.fontScale, customWallpaper: s.customWallpaper,
        systemDark: s.systemDark, daylight: s.daylight, hasWallpaper: true,
        wallpaperScrim: s.pack === 'custom' ? 0.56 : 0.42,
      });
      document.documentElement.style.setProperty('--status-h', '49px');
      document.documentElement.style.setProperty('--nav-h', s.navStyle === '3btn' ? '48px' : '22px');
      document.body.dataset.design = s.design;
      document.body.dataset.platform = s.platform;
      document.body.dataset.reduceMotion = s.reduceMotion || s.freeze ? '1' : '0';
      document.body.dataset.debugAlign = s.debugAlign ? '1' : '0';
      document.body.dataset.lang = s.lang;
      document.body.dataset.pack = s.pack;
      document.body.classList.toggle('clean-mode', !!s.clean);
      if (s.debugAlign) {
        document.querySelectorAll('#app .cover, #app .btn, #app .pc-srow, #app .m3-srow, #app .card, #app .icon-btn').forEach((el) => el.classList.add('dbg-rect'));
      }
    },

    render(opts = {}) {
      const s = this.S;
      if (!s) return;
      if (s.debugAlign) {
        setTimeout(() => { if (this.S.debugAlign) document.querySelectorAll('#app .cover, #app .btn, #app .pc-srow, #app .m3-srow, #app .card').forEach((el) => el.classList.add('dbg-rect')); }, 0);
      }
      this.applyTheme();
      const key = `${s.platform}:${s.design}`;
      const fn = this.renderers.get(key);
      if (!fn) return;

      // Preserve scroll positions across full innerHTML swaps on containers marked data-scroll-keep or main scroll areas.
      const savedScrolls = [];
      if (!opts.forceTop) {
        document.querySelectorAll('[data-scroll-id]:not(.lyrics-scroll-pane)').forEach((el) => savedScrolls.push([el.getAttribute('data-scroll-id'), el.scrollTop, el.scrollLeft]));
      }

      if (opts.partialPlayback || opts.queueOnly) {
        this.syncPlaybackDom(true);
        if (opts.partialPlayback) return;
      }
      if (opts.overlayOnly) {
        this.renderOverlay();
        this.renderToasts();
        return;
      }

      const appEl = document.getElementById('app');
      appEl.innerHTML = fn(s);
      // Focus/typing safety: only restore focus if an element had data-autofocus and no input is focused.
      this.renderOverlay();
      this.renderToasts();
      this.syncPlaybackDom(true);
      this._lyricIndexCache = -999;
      this._lastFrameTs = 0;
      // Restore scroll positions where same scroll id still exists.
      if (savedScrolls.length) {
        requestAnimationFrame(() => {
          for (const [id, top, left] of savedScrolls) {
            const el = document.querySelector(`[data-scroll-id="${CSS.escape(id)}"]`);
            if (el) { el.scrollTop = top; el.scrollLeft = left; }
          }
        });
      }
      if (s.audit) {
        clearTimeout(this._auditTimer);
        this._auditTimer = setTimeout(() => this.runAudit(true), 40);
      }
      this.postToHost('state', this.snapshot());
    },

    renderOverlay() {
      const host = document.getElementById('overlay');
      if (!host) return;
      host.innerHTML = this.overlayRenderer ? this.overlayRenderer(this.S) : '';
      this.positionMenus();
    },

    positionMenus() {
      const s = this.S;
      if (!s.menu) return;
      const el = document.querySelector('#overlay .ctx-menu');
      if (!el) return;
      if (s.platform === 'android' && !el.classList.contains('m3-menu')) el.classList.add('m3-menu');

      // Measure and position inside the real offsetParent box (handles harness bar / stage origin offsets).
      const overlay = document.getElementById('overlay');
      const host = el.offsetParent || overlay || document.body;
      const hr = host.getBoundingClientRect();
      const cs = getComputedStyle(host);
      const bx = parseFloat(cs.borderLeftWidth) || 0, by = parseFloat(cs.borderTopWidth) || 0;
      const originX = hr.left + bx, originY = hr.top + by;
      const availW = Math.max(120, host.clientWidth || hr.width || window.innerWidth || 411);
      const availH = Math.max(120, host.clientHeight || hr.height || window.innerHeight || 800);

      let r = s.menu.rect || null;
      if (!r && s.menu.anchorSel) {
        const target = document.querySelector(s.menu.anchorSel);
        if (target) { const br = target.getBoundingClientRect(); r = { left: br.left, top: br.top, right: br.right, bottom: br.bottom, width: br.width, height: br.height }; }
      }
      const mw = el.offsetWidth || 224, mh = el.offsetHeight || 260, pad = 8;

      let localX = null;
      if (s.menu.x != null) localX = s.menu.x - originX;
      else if (s.platform === 'android' && s.menu.align !== 'left') localX = (availW - 12) - mw; // Android menus hug right screen margin (12px)
      else if (s.menu.align === 'right' && r) localX = (r.right - originX) - mw;
      else if (r) localX = r.left - originX;
      if (localX == null) localX = Math.round((availW - mw) / 2);
      localX = clamp(Math.round(localX), pad, Math.max(pad, availW - mw - pad));

      let localY;
      if (s.menu.y != null) localY = s.menu.y - originY;
      else if (r) {
        const below = (r.bottom - originY) + 4;
        if (below + mh <= availH - pad) localY = below;
        else {
          const above = (r.top - originY) - mh - 4;
          localY = above >= pad ? above : Math.max(pad, Math.min(below, availH - mh - pad));
        }
      } else {
        localY = s.platform === 'android' ? Math.min(132, Math.round(availH * 0.18)) : Math.round(availH * 0.3);
      }
      localY = clamp(Math.round(localY), pad, Math.max(pad, availH - mh - pad));

      el.style.maxHeight = `${Math.max(120, availH - 16)}px`;
      el.style.overflowY = 'auto';
      el.style.left = `${localX}px`;
      el.style.top = `${localY}px`;
    },

    syncPlaybackDom(force = false) {
      const s = this.S, tr = this.currentTrack();
      const dur = tr ? tr.duration : 252;
      const pos = clamp(s.position, 0, dur);
      document.querySelectorAll('.js-pos-text').forEach((el) => { el.textContent = fmtDur(pos); });
      document.querySelectorAll('.js-dur-text').forEach((el) => { el.textContent = fmtDur(dur); });
      document.querySelectorAll('.js-seek-range').forEach((el) => {
        if (document.activeElement !== el) {
          el.value = dur > 0 ? pos : 0;
          el.style.setProperty('--fill', `${(pos / (dur || 1) * 100).toFixed(2)}%`);
        }
      });
      document.querySelectorAll('.js-progress-fill').forEach((el) => { el.style.width = `${(pos / (dur || 1) * 100).toFixed(2)}%`; });
      document.querySelectorAll('.js-remaining-text').forEach((el) => {
        if (s.sleep.active && s.sleep.mode === 'time') el.textContent = fmtDur(Math.max(0, s.sleep.remainingSec));
      });

      // Lyrics highlight: update classes in place only when active line changes.
      const doc = this.currentLyricsDoc();
      const idx = D.activeLyricIndex(doc, pos, this.currentLyricOffset());
      const lines = document.querySelectorAll('.lyric-line[data-lyric-idx]');
      if (lines.length && (idx !== this._lyricIndexCache || force && this._lyricForceOnce !== true)) {
        this._lyricIndexCache = idx;
        lines.forEach((el) => {
          const i = Number(el.getAttribute('data-lyric-idx'));
          const rel = i - idx;
          el.classList.remove('active', 'past', 'future', 'rel--3', 'rel--2', 'rel--1', 'rel-0', 'rel-1', 'rel-2', 'rel-3');
          el.classList.add(i === idx ? 'active' : (i < idx ? 'past' : 'future'), `rel-${clamp(rel, -3, 3)}`);
        });
        if (idx >= 0) {
          const activeEl = document.querySelector(`.lyric-line[data-lyric-idx="${idx}"]`);
          const scroller = activeEl && activeEl.closest('.lyrics-scroll-pane');
          if (scroller && activeEl) {
            const rectA = activeEl.getBoundingClientRect(), rectS = scroller.getBoundingClientRect();
            const elTopInContent = rectA.top - rectS.top + scroller.scrollTop;
            const target = Math.max(0, elTopInContent - scroller.clientHeight * 0.36);
            if (Math.abs(scroller.scrollTop - target) > 12) {
              const smooth = !force && s.playing && !s.reduceMotion && !s.freeze;
              scroller.scrollTo({ top: target, behavior: smooth ? 'smooth' : 'auto' });
            }
          }
        }
      }
      // Update R1 3-line preview independently of .lyric-line nodes (player page has preview cells, not .lyric-line).
      const prevWrap = document.querySelector('.js-lyric-preview-3');
      if (prevWrap) {
        const pIdx = idx >= 0 ? idx : 0;
        if (prevWrap.dataset.idx !== String(pIdx)) {
          prevWrap.dataset.idx = String(pIdx);
          prevWrap.innerHTML = U.r1Preview3Html(doc, pIdx, tr, s.lang);
        }
      }

      // Spectrum canvases
      const draw = s.visualizer && s.route !== 'mini-player';
      const phase = s.visualPhase || (s.visualPhase = 6.2);
      const specColors = this.spectrumColors();
      document.querySelectorAll('canvas.js-spectrum-canvas').forEach((cv) => {
        D.drawSpectrum(cv, { active: draw && s.playing, phase, colors: specColors, pitch: s.platform === 'android' ? 4.6 : 5.0, hard: s.pack === 'zzz' });
      });
      document.querySelectorAll('.js-visual-badge').forEach((el) => { el.textContent = s.playing ? this.t('LIVE', '实时') : 'PAUSED'; });
    },

    spectrumColors() {
      const pack = this.S.pack;
      if (pack === 'genshin') return ['#2C7C78', '#63BDB7', '#C9A24A'];
      if (pack === 'zzz') return ['#C9B72E', '#F5E04A', '#FFF27A'];
      if (pack === 'neon') return ['#3EE8FF', '#9B5CFF', '#FF2F87'];
      if (pack === 'soft') return ['#A9C6B2', '#7FA88F', '#4F7A63'];
      const rootStyle = getComputedStyle(document.getElementById('app') || document.documentElement);
      const acc = rootStyle.getPropertyValue('--accent').trim() || '#EAA574';
      const hi = rootStyle.getPropertyValue('--accent-hi').trim() || acc;
      const lo = rootStyle.getPropertyValue('--accent-lo').trim() || acc;
      return [lo, acc, hi];
    },

    tick(nowMs) {
      const s = this.S;
      if (!s) return;
      const dt = this._lastTick ? Math.min(1, Math.max(0, (nowMs - this._lastTick) / 1000)) : 0.25;
      this._lastTick = nowMs;
      if (s.playing && !s.freeze) {
        s.position += dt * (s.speed || 1);
        if (s.sleep.active) {
          if (s.sleep.mode === 'time') {
            s.sleep.remainingSec = Math.max(0, s.sleep.remainingSec - dt * (s.speed || 1));
            if (s.sleep.remainingSec <= 0 && !s.sleep.waitEnd) { s.sleep.active = false; s.playing = false; }
          }
        }
        // A-B loop wrap
        if (s.abA != null && s.abB != null && s.abB > s.abA && s.position >= s.abB) {
          s.position = s.abA;
        }
        const tr = this.currentTrack();
        if (tr && s.position >= tr.duration) {
          if (s.stopAfter) { s.playing = false; s.position = tr.duration; s.stopAfter = false; s.stopAfterNotice = true; }
          else if (s.sleep.active && s.sleep.mode === 'tracks') {
            s.sleep.tracksLeft -= 1;
            if (s.sleep.tracksLeft <= 0) { s.sleep.active = false; s.playing = false; s.position = tr.duration; }
            else this.nextTrack(false);
          } else {
            this.nextTrack(false);
          }
        }
        if (s.playing && !s.reduceMotion) s.visualPhase = (s.visualPhase || 0) + dt * 2.1;
        this.syncPlaybackDom(false);
      } else if (!this._pausedDrawn) {
        this.syncPlaybackDom(false);
      }
      this._pausedDrawn = !s.playing;
    },

    // ---- Audit overlay (contrast / touch targets / overflow) ----
    runAudit(on) {
      const host = document.getElementById('audit-layer');
      if (!host) return null;
      document.querySelectorAll('[data-audit]').forEach((el) => { el.removeAttribute('data-audit'); el.classList.remove('dbg-rect'); });
      if (!on) { host.innerHTML = ''; return { contrast: 0, target: 0, clip: 0, issues: [] }; }
      const issues = [];
      const scope = document.getElementById('app') || document.body;
      const els = [...scope.querySelectorAll('button, .btn, .chip, .icon-btn, .m3-icon-btn, span, div, a')];
      let cCount = 0, tCount = 0, clipCount = 0;
      const vw = window.innerWidth, vh = window.innerHeight;
      for (const el of els) {
        if (issues.length > 180) break;
        const r = el.getBoundingClientRect();
        if (r.width < 2 || r.height < 2 || r.bottom <= 0 || r.right <= 0 || r.top >= vh || r.left >= vw) continue;
        const cs = getComputedStyle(el);
        if (cs.visibility === 'hidden' || Number(cs.opacity) < 0.15) continue;
        // Interactive target size (ignore inline text links inside settings text)
        const isBtn = el.matches('button, .btn, .chip, .icon-btn, [role="switch"]');
        if (isBtn) {
          const minSide = Math.min(r.width, r.height);
          const threshold = this.S.platform === 'android' && this.S.design === 'r1' ? 40 : 24;
          if (minSide > 0 && minSide < threshold) {
            el.setAttribute('data-audit', 'target'); tCount++;
            issues.push({ type: 'target', text: (el.getAttribute('aria-label') || el.textContent || '').trim().slice(0, 40), w: Math.round(r.width), h: Math.round(r.height) });
          }
        }
        // Direct text contrast check for leaf-ish nodes
        const hasDirectText = [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim().length > 0);
        if (hasDirectText && r.width > 12 && r.height > 6) {
          const bg = effectiveBg(el);
          const fg = cs.color;
          if (bg && fg) {
            const ratio = contrastCss(fg, bg);
            const fs = parseFloat(cs.fontSize) || 12;
            const need = (fs >= 18 || (fs >= 14 && Number(cs.fontWeight) >= 600)) ? 3 : 4.5;
            if (ratio < need) {
              el.setAttribute('data-audit', 'contrast'); cCount++;
              issues.push({ type: 'contrast', ratio: Number(ratio.toFixed(2)), need, text: el.textContent.trim().slice(0, 40) });
            }
          }
        }
        // Overflow / horizontal clip beyond viewport
        if (r.right > vw + 2 && !el.closest('.no-scrollbar') && cs.overflowX !== 'visible' && el.tagName !== 'HTML') {
          // checked below only on explicit rows
        }
      }
      // Also check PC narrow header 5-slot overlap specifically
      host.innerHTML = `<div class="audit-legend">
        <div><b>体检叠加层</b> · ${esc(this.t('UI-only geometry/contrast heuristics', '本地几何/对比度启发式检测'))}</div>
        <div class="row gap8" style="margin-top:4px"><span style="color:#FF5252">■ 对比度不足 ${cCount}</span><span style="color:#FFB300">▨ 小触控目标 ${tCount}</span></div>
      </div>`;
      return { contrast: cCount, target: tCount, clip: clipCount, issues: issues.slice(0, 40) };
    },

    // ---- Bridge to index.html workbench ----
    snapshot() {
      const s = this.S;
      return {
        platform: s.platform, design: s.design, iaMode: s.iaMode, route: s.route, navParams: deepClone(s.navParams || {}),
        lang: s.lang, pack: s.pack, theme: s.theme, accent: s.accent, fontScale: s.fontScale,
        playing: s.playing, position: Math.round(s.position * 10) / 10, currentId: s.currentId,
        mode: s.mode, volume: s.volume, reduceMotion: s.reduceMotion, freeze: s.freeze,
        settingsCatR1: s.settingsCatR1, settingsTabPC: s.settingsTabPC, settingsCategoryAndroid: s.settingsCategoryAndroid,
        libraryTabAndroid: s.libraryTabAndroid, homeSectionAndroid: s.homeSectionAndroid,
        hasModal: !!s.modal, modalKind: s.modal?.kind || null, hasSheet: !!s.sheet, sheetKind: s.sheet?.kind || null,
        menuKind: s.menu ? s.menu.kind : null,
      };
    },

    postToHost(type, payload) {
      if (!this.S || !this.S.embed) return;
      try { window.parent && window.parent.postMessage(Object.assign({ source: 'lilt-lab-frame', type }, payload || {}), '*'); } catch (e) {}
    },
    broadcastState(opts = {}) {
      if (!this.S || !this.S.embed || this.suppressBroadcast) return;
      this.postToHost('state', this.snapshot());
    },

    applyHostCommand(msg) {
      const s = this.S;
      if (!s) return;
      const p = msg.state || msg.patch || {};
      const routeChanged = (p.route && p.route !== s.route) || (p.navParams && JSON.stringify(p.navParams) !== JSON.stringify(s.navParams));
      const prevSuppress = this.suppressBroadcast;
      this.suppressBroadcast = true;
      try {
        for (const k of ['design', 'iaMode', 'lang', 'pack', 'theme', 'accent', 'fontScale', 'reduceMotion', 'freeze', 'rawBugs', 'miniNativeCaption', 'debugAlign', 'audit', 'perm', 'overlayPerm', 'navStyle', 'clean', 'navParams', 'settingsCatR1', 'settingsTabPC', 'settingsCategoryAndroid', 'libraryTabAndroid', 'homeSectionAndroid', 'desktopLyricsLocked', 'volume', 'speed', 'playing', 'position', 'mode', 'stopAfter', 'abA', 'abB', 'queueDrawer', 'contextDockOpen', 'contextDockTab', 'playerTabPC', 'lyricsFontSize', 'lyricsOpacity', 'floatingLyrics', 'floatingLyricsLocked', 'floatingFontSize', 'floatingWidthDp', 'lyricsTranslation', 'visualizer', 'onlineLyrics', 'lockRevealed', 'customWallpaper']) {
          if (k in p) {
            if (k === 'design' && p[k] !== s.design) this.switchDesign(p[k]);
            else s[k] = p[k];
          }
        }
        if ('eqEnabled' in p) s.eq.enabled = !!p.eqEnabled;
        if ('eqPreset' in p) this.applyEqPreset(p.eqPreset);
        if ('selectedCount' in p) {
          s.selected = s.tracks.slice(0, Number(p.selectedCount) || 0).map((t) => t.id);
          s.selectionMode = s.selected.length > 0 || !!p.selectionMode;
        }
        if ('position' in p || 'playing' in p) { /* sync below */ }
        if (p.modal !== undefined) {
          if (!p.modal) s.modal = null;
          else this.openModal(p.modal, p.modalData || {});
        }
        if (p.sheetKind !== undefined) {
          if (!p.sheetKind) s.sheet = null; else s.sheet = { kind: p.sheetKind, ...(p.sheetData || {}) };
        }
        if (p.menuKind !== undefined) {
          if (!p.menuKind) s.menu = null; else s.menu = { kind: p.menuKind, ...(p.menuData || {}) };
        }
        if (routeChanged && p.route && p.route !== s.route) {
          this.navigate(p.route, p.navParams || {}, { recordHistory: false, keepModal: p.modal !== undefined });
          if (p.navParams) s.navParams = p.navParams;
          if (p.modal !== undefined) {
            if (p.modal) { s.modal = Object.assign({ kind: p.modal }, p.modalData || {}); }
            else s.modal = null;
          }
        }
        this.applyTheme();
        this.render({ full: true });
        if (s.audit) this.runAudit(true);
      } finally {
        this.suppressBroadcast = prevSuppress;
      }
    },

    applyEqPreset(name) {
      const s = this.S;
      const gains = D.EQ_PRESETS[name];
      if (gains) { s.eq.gains = [...gains]; s.eq.preset = name; s.eq.suggestHeadroom = D.suggestedHeadroom(s.eq); }
    },

    execAction(act, data = {}, fromSync = false) {
      const fakeEl = makeSyntheticEl(act, data);
      this.dispatchAction(act, fakeEl, { preventDefault() {}, stopPropagation() {}, synthetic: true }, fromSync);
    },
  };

  function effectiveBg(el) {
    let cur = el;
    while (cur && cur !== document.documentElement) {
      const bg = getComputedStyle(cur).backgroundColor;
      if (bg && !/rgba?\(\s*0\s*,\s*0\s*,\s*0\s*,\s*0\s*\)/.test(bg) && bg !== 'transparent') return bg;
      cur = cur.parentElement;
    }
    return getComputedStyle(document.body).backgroundColor;
  }
  function parseRgb(s) {
    const m = String(s || '').match(/(\d+(?:\.\d+)?)[,\s]+(\d+(?:\.\d+)?)[,\s]+(\d+(?:\.\d+)?)/);
    return m ? [Number(m[1]) / 255, Number(m[2]) / 255, Number(m[3]) / 255] : [0, 0, 0];
  }
  function relLum(rgb) {
    const c = rgb.map((v) => (v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)));
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  }
  function contrastCss(a, b) {
    const la = relLum(parseRgb(a)), lb = relLum(parseRgb(b));
    return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
  }
  function removedSort(list) { return list.slice().sort((a, b) => a.pos - b.pos); }

  function makeSyntheticEl(act, data) {
    const map = {};
    for (const [k, v] of Object.entries(data || {})) map[k] = String(v);
    const x = data && data.x != null ? Number(data.x) : 180, y = data && data.y != null ? Number(data.y) : 160;
    return {
      dataset: map,
      value: data && data.value != null ? data.value : undefined,
      getAttribute: (k) => map[k.replace(/^data-/, '')] ?? null,
      closest: () => null,
      querySelector: () => null,
      getBoundingClientRect: () => ({ left: x, top: y, right: x + 40, bottom: y + 40, width: 40, height: 40, x, y }),
      style: { setProperty() {} },
      classList: { add() {}, remove() {}, toggle() {}, contains: () => false },
    };
  }

  // ---- Generic core actions shared across designs/platforms ----
  const coreActions = {
    'navigate': (el, ev, s) => {
      const ds = el.dataset;
      Store.navigate(ds.route || ds.val, { libTab: ds.libtab, detailId: ds.detailid, folderPath: ds.folderpath, _r1cat: ds.r1cat, settingsTab: ds.settingstab, settingsCategory: ds.settingscategory }, { recordHistory: ds.recordhistory !== '0' });
    },
    'back': () => Store.back(),
    'close-modal': () => { Store.S.modal = null; Store.S.sheet = null; Store.render({ overlayOnly: true }); },
    'close-sheet': () => { Store.S.sheet = null; Store.S.modal = null; Store.render({ overlayOnly: true }); },
    'close-menu': () => { Store.S.menu = null; Store.render({ overlayOnly: true }); },
    'scrim-click': (el, ev, s) => {
      if (ev.target && ev.target.dataset && ev.target.dataset.scrim === 'close') {
        s.modal = null; s.sheet = null; s.menu = null; Store.render({ overlayOnly: true });
      }
    },
    'undo-last': () => Store.undoLast(),
    'toggle-play': () => Store.togglePlay(),
    'prev-track': () => Store.prevTrack(),
    'next-track': () => Store.nextTrack(),
    'cycle-mode': () => Store.cycleMode(),
    'toggle-favorite': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); Store.toggleFavorite(el.dataset.key); },
    'toggle-favorite-current': () => Store.toggleCurrentFavorite(),
    'toggle-mute': () => { s_mute(); function s_mute() { Store.S.muted = !Store.S.muted; Store.render({ full: true }); } },
    'cycle-stats-unit': () => { const order = ['auto', 'minutes', 'hours']; Store.S.statsUnit = order[(order.indexOf(Store.S.statsUnit || 'auto') + 1) % 3]; Store.render({ full: true }); },
    'set-lang': (el, ev, s) => { s.lang = el.dataset.val || (s.lang === 'zh' ? 'en' : 'zh'); Store.render({ full: true }); },
    'set-pack': (el, ev, s) => { s.pack = el.dataset.val; if (s.pack !== 'classic') s.customWallpaper = s.customWallpaper || 'assets/wallpaper-default.svg'; Store.render({ full: true }); },
    'set-theme-mode': (el, ev, s) => { s.theme = el.dataset.val; Store.render({ full: true }); },
    'set-accent': (el, ev, s) => {
      let a = el.dataset.val;
      if (s.design === 'baseline' && s.platform === 'android') { if (a === 'cobalt') a = 'sky'; if (a === 'gold') a = 'ember'; }
      if (s.design === 'baseline' && s.platform === 'pc' && a === 'violet') a = 'rose';
      s.accent = a; Store.render({ full: true });
    },
    'seek-input': (el, ev, s) => { Store.seekFraction(Number(el.value) / Number(el.max || 1000)); },
    'seek-range-change': (el, ev, s) => {
      const pct = Number(el.value) / Number(el.max || 1000);
      Store.seekFraction(pct);
    },
    'volume-change': (el, ev, s) => { s.volume = clamp(Number(el.value) / 100, 0, 1); s.muted = false; el.style.setProperty('--fill', `${el.value}%`); document.querySelectorAll('.js-vol-label').forEach((l) => l.textContent = Math.round(s.volume * 100) + '%'); },
    'toggle-selection-mode': (el, ev, s) => {
      s.selectionMode = !s.selectionMode; if (!s.selectionMode) s.selected = [];
      Store.render({ full: true });
    },
    'cancel-selection': () => { Store.S.selectionMode = false; Store.S.selected = []; Store.S.reorderMode = false; Store.render({ full: true }); },
    'toggle-select': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const key = el.dataset.key;
      if (!key) return;
      s.selectionMode = true;
      if (s.selected.includes(key)) s.selected = s.selected.filter((x) => x !== key); else s.selected.push(key);
      Store.render({ full: true });
    },
    'select-all': (el, ev, s) => {
      const list = (el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : Store.visibleTracks().map((t) => t.id));
      const allSel = list.every((id) => s.selected.includes(id));
      s.selected = allSel ? [] : list.slice();
      s.selectionMode = !allSel;
      Store.render({ full: true });
    },
    'select-none': () => { Store.S.selected = []; Store.render({ full: true }); },
    'clear-selection': () => { Store.S.selected = []; Store.S.selectionMode = false; Store.render({ full: true }); },
    'sel-favorite': (el, ev, s) => { Store.setFavoriteBatch(s.selected, true); s.selected = []; s.selectionMode = false; Store.toast(Store.t('Added to favorites', '已加入收藏')); },
    'sel-unfavorite': (el, ev, s) => { Store.setFavoriteBatch(s.selected, false); s.selected = []; s.selectionMode = false; Store.toast(Store.t('Removed from favorites', '已取消收藏')); },
    'sel-add-queue': (el, ev, s) => { Store.addToQueue(s.selected); s.selected = []; s.selectionMode = false; Store.render({ full: true }); },
    'sel-play': (el, ev, s) => { if (s.selected.length) Store.playContext(s.selected, 0); },
    'sel-play-next': (el, ev, s) => { if (s.selected.length) { Store.addToQueue(s.selected, true); s.selected = []; s.selectionMode = false; Store.toast(Store.t('Will play next', '将下一首播放')); } },
    'play-context-all': (el, ev, s) => {
      const ids = (el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : Store.visibleTracks().map((t) => t.id));
      Store.playContext(ids, 0, false);
    },
    'shuffle-context': (el, ev, s) => {
      const ids = (el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : Store.visibleTracks().map((t) => t.id));
      Store.playContext(ids, 0, true);
    },
    'play-track-context': (el, ev, s) => {
      const list = el.dataset.list ? el.dataset.list.split(',').filter(Boolean) : [];
      const pos = Number(el.dataset.pos || 0);
      Store.playContext(list.length ? list : [el.dataset.key], list.length ? pos : 0, false);
    },
    'play-next-key': (el, ev, s) => { ev.stopPropagation && ev.stopPropagation(); Store.addToQueue([el.dataset.key], true); },
    'add-to-queue': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const keys = (el.dataset.keys || el.dataset.key || '').split(',').filter(Boolean);
      Store.addToQueue(keys, false);
    },
    'open-add-to-playlist': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const keys = (el.dataset.keys || el.dataset.key || '').split(',').filter(Boolean);
      openAddToPlaylistSmart(keys);
    },
    'open-add-to-playlist-sel': (el, ev, s) => { if (s.selected.length) openAddToPlaylistSmart(s.selected.slice()); },
    'open-tag-editor-sel': (el, ev, s) => { if (s.selected.length) openTagEditorSmart(s.selected.slice()); },
    'open-new-playlist': (el, ev, s) => {
      const keys = (el.dataset.keys || '').split(',').filter(Boolean);
      if (s.platform === 'android' && s.design === 'baseline') { Store.S.modal = { kind: 'new-playlist', name: '', keys }; Store.render({ overlayOnly: true }); }
      else Store.openModal('new-playlist', { name: '', keys });
    },
    'open-new-queue': (el, ev, s) => Store.openModal('new-queue', { name: '', keys: (el.dataset.keys || '').split(',').filter(Boolean) }),
    'open-rename-playlist': (el, ev, s) => {
      const p = Store.findPlaylist(el.dataset.id || el.dataset.pid);
      if (p) Store.openModal('rename-playlist', { id: p.id, name: p.name });
    },
    'open-rename-queue': (el, ev, s) => {
      const q = Store.findQueue(el.dataset.id || el.dataset.qid);
      if (q) Store.openModal('rename-queue', { id: q.id, name: q.name });
    },
    'open-speed-modal': () => Store.openModal('speed', { value: Store.S.speed }),
    'open-sleep-modal': () => Store.openModal('sleep-timer', {}),
    'open-bookmark-modal': (el, ev, s) => {
      const key = el.dataset.key || s.currentId;
      Store.openModal('bookmark', { key, position: key === s.currentId ? Math.round(s.position * 10) / 10 : 0, note: '' });
    },
    'open-quark-modal': (el, ev, s) => Store.openModal('quark-link', { keyword: el.dataset.keyword || '', input: '' }),
    'open-lyrics-search': (el, ev, s) => Store.openModal('lyrics-search', { key: el.dataset.key || s.currentId }),
    'open-about-modal': () => Store.openModal('about', {}),
    'open-shortcuts-modal': () => Store.openModal('shortcuts', {}),
    'open-missing': (el, ev, s) => {
      if (s.platform === 'pc' && s.design === 'baseline') Store.openModal('missing', {});
      else if (s.platform === 'pc') Store.openModal('missing', {});
      else Store.navigate('missing');
    },
    'open-duplicates': (el, ev, s) => {
      if (s.platform === 'android' && s.design === 'baseline') Store.navigate('duplicates');
      else if (s.platform === 'android') Store.navigate('duplicates');
      else Store.openModal('duplicates', {});
    },
    'open-equalizer': (el, ev, s) => {
      s.queueDrawer = false; s.lyricsOffsetPopover = false;
      Store.navigate('equalizer');
    },
    'confirm-generic': (el, ev, s) => {
      s.modal = Object.assign({ kind: 'confirm' }, {
        title: el.dataset.title || Store.t('Confirm', '确认'),
        body: el.dataset.body || '',
        confirmLabel: el.dataset.confirmlabel || Store.t('Delete', '删除'),
        confirmKind: el.dataset.danger === '1' ? 'danger' : 'primary',
        confirmAct: el.dataset.confirmact || '',
        confirmVal: el.dataset.confirmval || '',
      });
      Store.render({ overlayOnly: true });
    },
    'run-confirmed-action': (el, ev, s) => {
      const m = s.modal || {};
      const act = m.confirmAct, val = m.confirmVal || el.dataset.val || '';
      s.modal = null;
      Store.render({ overlayOnly: true });
      if (act) Store.dispatchAction(act, makeSyntheticEl(act, { val, id: val }), { preventDefault() {} });
    },
    'delete-song-prompt': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const key = el.dataset.key || s.currentId;
      if (s.platform === 'android' && s.design === 'baseline') { s.modal = { kind: 'delete-song', key, deleteFile: false }; Store.render({ overlayOnly: true }); }
      else Store.openModal('delete-song', { key, deleteFile: false });
    },
    'toggle-delete-file-flag': (el, ev, s) => {
      if (s.modal && s.modal.kind === 'delete-song') { s.modal.deleteFile = !s.modal.deleteFile; Store.render({ overlayOnly: true }); }
    },
    'pick-delete-mode': (el, ev, s) => {
      if (s.modal && s.modal.kind === 'delete-song') { s.modal.deleteFile = el.dataset.val === 'file'; Store.render({ overlayOnly: true }); }
    },
    'confirm-delete-song': (el, ev, s) => {
      const key = (s.modal && s.modal.key) || el.dataset.key;
      const df = s.modal ? !!s.modal.deleteFile : el.dataset.delfile === '1';
      Store.deleteSong(key, df);
    },
    'set-speed-quick': (el, ev, s) => {
      s.speed = Number(el.dataset.val || el.value || 1);
      if (s.modal && s.modal.kind === 'speed') s.modal.value = s.speed;
      Store.render({ overlayOnly: true });
      Store.render({ full: true });
    },
    'apply-speed': (el, ev, s) => {
      const inp = document.querySelector('#modal-speed-range');
      const val = inp ? Number(inp.value) : (s.modal?.value || 1);
      s.speed = Math.round(val * 100) / 100;
      s.modal = null; Store.render({ full: true }); Store.toast(`1.00× → ${s.speed.toFixed(2)}×`.replace('1.00× → ', ''));
    },
    'speed-draft': (el, ev, s) => {
      if (s.modal) s.modal.value = Number(el.value);
      el.style.setProperty('--fill', `${((Number(el.value) - 0.5) / 2.5) * 100}%`);
      document.querySelectorAll('.js-speed-draft-val').forEach((n) => n.textContent = Number(el.value).toFixed(2) + '×');
    },
    'speed-preset-chip': (el, ev, s) => {
      const v = Number(el.dataset.val);
      if (s.modal && s.modal.kind === 'speed') s.modal.value = v; else s.speed = v;
      Store.render({ overlayOnly: true }); if (!s.modal) Store.render({ full: true });
    },
    'ab-loop-toggle': (el, ev, s) => {
      const tr = Store.currentTrack();
      if (!tr) return;
      if (s.abA == null) { s.abA = Math.round(s.position * 10) / 10; s.abB = null; }
      else if (s.abB == null) { s.abB = Math.max(s.abA + 1, Math.round(s.position * 10) / 10); if (s.abB <= s.abA) s.abB = s.abA + 2; }
      else { s.abA = null; s.abB = null; }
      s.lyricsOffsetPopover = false; Store.closeTransientMenus();
      Store.render({ full: true });
    },
    'ab-mark-a': () => { Store.S.abA = Math.round(Store.S.position * 10) / 10; Store.S.abB = null; Store.S.menu = null; Store.render({ full: true }); },
    'ab-mark-b': (el, ev, s) => { if (s.abA != null) { s.abB = Math.max(s.abA + 1, Math.round(s.position * 10) / 10); s.menu = null; Store.render({ full: true }); } },
    'ab-clear': (el, ev, s) => { s.abA = null; s.abB = null; s.menu = null; s.modal = null; Store.render({ full: true }); },
    'toggle-stop-after': (el, ev, s) => { s.stopAfter = !s.stopAfter; s.stopAfterNotice = false; s.menu = null; Store.render({ full: true }); },
    'toggle-queue-drawer': (el, ev, s) => { s.queueDrawer = !s.queueDrawer; Store.render({ full: true }); },
    'close-queue-drawer': () => { Store.S.queueDrawer = false; Store.render({ full: true }); },
    'open-player': (el, ev, s) => {
      if (el._swipeSuppress) return;
      s.lastNonPlayerRoute = s.route;
      if (s.platform === 'android' && s.exitToLauncher) s.exitToLauncher = false;
      Store.navigate('player', {}, { recordHistory: false });
    },
    'close-player': () => {
      const s = Store.S;
      s.route = s.lastNonPlayerRoute || (s.platform === 'pc' ? 'folders' : 'home');
      s.navStack = s.navStack.filter((n) => n.route !== 'player');
      Store.render({ full: true });
    },
    'open-lyrics-view': (el, ev, s) => { Store.navigate('lyrics-view', { key: el.dataset.key || s.currentId }); },
    'open-lyrics-edit': (el, ev, s) => {
      const key = el.dataset.key || s.currentId;
      if (s.platform === 'pc') Store.openModal('lyrics-editor', { key });
      else Store.navigate('lyrics-edit', { key });
    },
    'lyric-seek': (el, ev, s) => { Store.seekTo(Number(el.dataset.time || 0)); },
    'lyrics-offset-step': (el, ev, s) => {
      const tr = Store.track(el.dataset.key || s.currentId);
      if (!tr) return;
      tr.lyricsOffsetMs = (tr.lyricsOffsetMs || 0) + Number(el.dataset.val || 0);
      Store.render({ full: true });
    },
    'lyrics-offset-reset': (el, ev, s) => { const tr = Store.track(el.dataset.key || s.currentId); if (tr) tr.lyricsOffsetMs = 0; Store.render({ full: true }); },
    'toggle-lyrics-offset-popover': (el, ev, s) => { s.lyricsOffsetPopover = !s.lyricsOffsetPopover; Store.render({ overlayOnly: true }); },
    'toggle-floating-lyrics': (el, ev, s) => {
      ev.stopPropagation && ev.stopPropagation();
      const enable = !s.floatingLyrics;
      if (enable && !s.overlayPerm) {
        if (s.platform === 'android') {
          if (s.route === 'player') { s.overlayPermHint = true; s.menu = null; Store.render({ full: true }); }
          else { s.overlayPermHint = true; s.menu = null; Store.render({ overlayOnly: true }); Store.render({ full: true }); }
        } else { s.overlayPermHint = true; s.menu = null; Store.render({ overlayOnly: true }); }
        return;
      }
      s.floatingLyrics = enable; s.menu = null;
      Store.toast(enable ? Store.t('Floating lyrics on', '悬浮歌词已开启') : Store.t('Floating lyrics off', '悬浮歌词已关闭'));
      Store.render({ full: true });
    },
    'set-sort': (el, ev, s) => {
      const val = el.dataset.val;
      s.menu = null;
      if (s.platform === 'pc') {
        const isFav = s.route === 'favorites' || s.navParams.favoritesSort;
        if (isFav) {
          if (s.pcFavSort === val) s.pcFavSortDesc = !s.pcFavSortDesc; else { s.pcFavSort = val; s.pcFavSortDesc = D.defaultDesc(val); }
        } else {
          if (s.pcSort === val) s.pcSortDesc = !s.pcSortDesc; else { s.pcSort = val; s.pcSortDesc = D.defaultDesc(val); }
        }
      } else {
        const isFav = s.libraryTabAndroid === 'favorites' || s.homeSectionAndroid === 'Favorites';
        if (isFav) {
          if (s.favoriteSortAndroid === val) s.favoriteSortAndroidDesc = !s.favoriteSortAndroidDesc; else { s.favoriteSortAndroid = val; s.favoriteSortAndroidDesc = D.defaultDesc(val); }
        } else {
          if (s.librarySortAndroid === val) s.librarySortDescAndroid = !s.librarySortDescAndroid; else { s.librarySortAndroid = val; s.librarySortDescAndroid = D.defaultDesc(val); }
        }
      }
      Store.render({ full: true });
    },
    'toggle-sort-dir': () => {
      const s = Store.S;
      if (s.platform === 'pc') { if (s.route === 'favorites') s.pcFavSortDesc = !s.pcFavSortDesc; else s.pcSortDesc = !s.pcSortDesc; }
      else { if (s.libraryTabAndroid === 'favorites' || s.homeSectionAndroid === 'Favorites') s.favoriteSortDescAndroid = !s.favoriteSortDescAndroid; else s.librarySortDescAndroid = !s.librarySortDescAndroid; }
      s.menu = null; Store.render({ full: true });
    },
    'az-jump': (el, ev, s) => {
      const letter = el.dataset.val;
      s.azActive = letter;
      Store.render({ full: true });
      requestAnimationFrame(() => {
        const target = [...document.querySelectorAll('[data-initial]')].find((n) => n.getAttribute('data-initial') === letter);
        if (target) target.scrollIntoView({ block: 'start', behavior: s.reduceMotion ? 'auto' : 'smooth' });
      });
    },
    'locate-current': (el, ev, s) => {
      const curId = s.currentId;
      s.menu = null; s.queueDrawer = false;
      Store.navigate('songs');
      requestAnimationFrame(() => {
        const row = document.querySelector(`[data-row-key="${CSS.escape(curId)}"]`);
        if (row) row.scrollIntoView({ block: 'center', behavior: s.reduceMotion ? 'auto' : 'smooth' });
      });
      Store.toast(Store.t('Located current song', '已定位到当前播放歌曲'));
    },
    'toggle-desktop-lyrics': () => {
      const s = Store.S;
      s.desktopLyrics = !s.desktopLyrics;
      if (!s.desktopLyrics) s.desktopLyricsLocked = false;
      Store.toast(s.desktopLyrics ? Store.t('Desktop lyrics on', '桌面歌词已开启') : Store.t('Desktop lyrics off', '桌面歌词已关闭'));
      Store.render({ full: true });
    },
    'toggle-lock-desktop-lyrics': () => { Store.S.desktopLyricsLocked = !Store.S.desktopLyricsLocked; Store.render({ full: true }); },
    'lock-desktop-lyrics-on': () => { Store.S.desktopLyricsLocked = true; Store.S.companionHoverUnlock = false; Store.render({ full: true }); },
    'unlock-desktop-lyrics': () => { Store.S.desktopLyricsLocked = false; Store.S.desktopLyrics = true; Store.render({ full: true }); },
    'toggle-mini-player': () => { Store.S.miniPlayerSetting = !Store.S.miniPlayerSetting; Store.navigate('mini-player'); },
    'open-companion-route': (el, ev, s) => { Store.navigate(el.dataset.val || el.dataset.route); },
    'desktop-lyric-font': (el, ev, s) => {
      const d = Number(el.dataset.val || 0);
      s.desktopLyricSize = clamp(s.desktopLyricSize + d, 18, 56);
      Store.render({ full: true });
    },
    'open-desktop-lyrics-view': () => { const s = Store.S; s.desktopLyrics = true; s.route = 'desktop-lyrics'; Store.render({ full: true }); },
    'eq-toggle': () => { Store.S.eq.enabled = !Store.S.eq.enabled; Store.render({ full: true }); },
    'eq-reset': () => { const s = Store.S; s.eq = { enabled: s.eq.enabled, preset: 'Flat', gains: [...D.EQ_PRESETS.Flat], preampMode: 'off', headroomDb: 6, boostDb: 3, bass: 0, virtualizer: 0, balance: 100, deviceId: s.eq.deviceId, perDevice: s.eq.perDevice, suggestHeadroom: null }; Store.render({ full: true }); },
    'eq-preset': (el, ev, s) => { Store.applyEqPreset(el.dataset.val); Store.render({ full: true }); },
    'eq-band': (el, ev, s) => {
      const i = Number(el.dataset.band || el.dataset.idx || 0);
      const v = Number(el.value);
      s.eq.gains[i] = v; s.eq.preset = 'Custom'; s.eq.suggestHeadroom = D.suggestedHeadroom(s.eq);
      el.style.setProperty('--fill', `${((v + 15) / 30) * 100}%`);
      refreshEqDom(s);
    },
    'eq-device': (el, ev, s) => { s.eq.deviceId = el.dataset.val; Store.render({ full: true }); },
    'eq-preamp-mode': (el, ev, s) => { s.eq.preampMode = el.dataset.val; Store.render({ full: true }); },
    'eq-bass': (el, ev, s) => { s.eq.bass = Number(el.value) / 100; el.style.setProperty('--fill', el.value + '%'); const n = el.closest('.eq-tone-item')?.querySelector('.mono.muted'); if (n) n.textContent = `${Math.round(s.eq.bass * 100)}%`; },
    'eq-virt': (el, ev, s) => { s.eq.virtualizer = Number(el.value) / 100; el.style.setProperty('--fill', el.value + '%'); const n = el.closest('.eq-tone-item')?.querySelector('.mono.muted'); if (n) n.textContent = `${Math.round(s.eq.virtualizer * 100)}%`; },
    'eq-balance': (el, ev, s) => { s.eq.balance = Number(el.value); el.style.setProperty('--fill', ((Number(el.value)) / 200 * 100) + '%'); const n = el.closest('.eq-tone-item')?.querySelector('.mono.muted'); if (n) n.textContent = s.eq.balance === 100 ? Store.t('Center', '居中') : (s.eq.balance < 100 ? `L ${s.eq.balance}` : `R ${200 - s.eq.balance}`); },
    'eq-per-device': () => { Store.S.eq.perDevice = !Store.S.eq.perDevice; Store.render({ full: true }); },
    'eq-apply-headroom': () => { Store.S.eq.preampMode = 'headroom'; Store.S.eq.headroomDb = Math.max(1, Math.round(Store.S.eq.suggestHeadroom || 6)); Store.render({ full: true }); Store.toast(Store.t('Applied to current output', '已应用到当前输出')); },
    'eq-layout-mode': (el, ev, s) => { s.eqLayoutAndroid = el.dataset.val; Store.render({ full: true }); },
    'lyrics-offset-preset': (el, ev, s) => { s.lyricsOffsetPopover = false; coreActions['lyrics-offset-step'](el, ev, s); },
    'toggle-tray': () => { Store.S.trayOpen = !Store.S.trayOpen; Store.S.smtcOpen = false; Store.render({ full: true }); },
    'toggle-smtc': () => { Store.S.smtcOpen = !Store.S.smtcOpen; Store.S.trayOpen = false; Store.render({ full: true }); },
  };

  function refreshEqDom(s) {
    const eq = s.eq;
    document.querySelectorAll('.eq-vert-range').forEach((inp) => {
      const i = Number(inp.dataset.band || 0);
      const v = Number(inp.value);
      inp.style.setProperty('--fill', `${((v + 15) / 30) * 100}%`);
      const col = inp.closest('.eq-fader-col');
      const lbl = col && col.querySelector('.eq-fader-val');
      if (lbl) lbl.textContent = (v > 0 ? '+' : '') + Math.round(v);
    });
    document.querySelectorAll('.eq-slider-val').forEach((span) => {
      const row = span.closest('.eq-slider-row');
      const inp = row && row.querySelector('input[type="range"]');
      if (inp) { span.textContent = `${Number(inp.value) > 0 ? '+' : ''}${Number(inp.value).toFixed(1)} dB`; inp.style.setProperty('--fill', `${((Number(inp.value) + 15) / 30) * 100}%`); }
    });
    document.querySelectorAll('.eq-preset-chip').forEach((c) => c.classList.toggle('selected', c.dataset.val === eq.preset));
    const svgWrap = document.querySelector('.eq-curve-wrap');
    if (svgWrap) svgWrap.innerHTML = D.eqCurveSVG(eq.gains, eq.enabled, s.design === 'r1' ? (getComputedStyle(document.documentElement).getPropertyValue('--accent').trim() || '#EAA574') : '#EAA574', 640, 76);
  }

  function openAddToPlaylistSmart(keys) {
    const s = Store.S;
    if (s.design === 'r1' && s.platform === 'android') {
      Store.openSheet('add-to-playlist', { keys, selected: [], favorite: false, new_name: '' });
    } else if (s.platform === 'android' && s.design === 'baseline') {
      // Native AddToPlaylistSheet is actually an AlertDialog!
      s.modal = { kind: 'add-to-playlist', keys, selected: [], favorite: false, new_name: '' };
      Store.render({ overlayOnly: true });
    } else {
      Store.openModal('add-to-playlist', { keys, selected: [], favorite: false, new_name: '' });
    }
  }
  function openTagEditorSmart(keys) {
    const s = Store.S;
    if (s.platform === 'pc') Store.openModal('tag-editor', { keys: keys.slice() });
    else Store.navigate('tags', { keys: keys.slice(), key: keys[0] });
  }

  // Generic tag editor save, remove-from-playlist, etc.
  coreActions['open-tag-editor'] = (el, ev, s) => {
    ev.stopPropagation && ev.stopPropagation();
    const keys = (el.dataset.keys || el.dataset.key || '').split(',').filter(Boolean);
    openTagEditorSmart(keys);
  };
  coreActions['remove-from-playlist-item'] = (el, ev, s) => {
    ev.stopPropagation && ev.stopPropagation();
    Store.removeFromPlaylist(Number(el.dataset.pid || el.dataset.ctxid || el.dataset.ctxId), [el.dataset.key], true);
  };
  coreActions['sel-remove-from-container'] = (el, ev, s) => {
    const pid = Number(el.dataset.pid || s.navParams.detailId || s.navParams.pid);
    if (pid) Store.removeFromPlaylist(pid, s.selected.slice(), true);
  };
  coreActions['remove-from-queue-item'] = (el, ev, s) => {
    ev.stopPropagation && ev.stopPropagation();
    if (el.dataset.idx != null && s.route === 'queue-detail' && s.navParams.detailId) {
      const q = Store.findQueue(el.dataset.qid || s.navParams.detailId);
      if (q) { q.songs.splice(Number(el.dataset.idx), 1); Store.render({ full: true }); return; }
    }
    Store.removeFromLiveQueue(Number(el.dataset.idx));
  };
  coreActions['move-item-up'] = (el, ev, s) => { moveItemByAction(el.dataset, -1, s); };
  coreActions['move-item-down'] = (el, ev, s) => { moveItemByAction(el.dataset, 1, s); };
  coreActions['toggle-reorder'] = (el, ev, s) => { s.reorderMode = !s.reorderMode; Store.render({ full: true }); };
  coreActions['delete-playlist-confirm'] = (el, ev, s) => {
    const p = Store.findPlaylist(el.dataset.val || el.dataset.id);
    if (!p) return;
    Store.openModal('confirm', { title: Store.t('Delete playlist?', '删除歌单？'), body: Store.t('Songs stay in your library.', '歌曲仍会保留在曲库中。') + ' ' + p.name, confirmLabel: Store.t('Delete', '删除'), confirmKind: 'danger', confirmAct: 'do-delete-playlist', confirmVal: String(p.id) });
  };
  coreActions['do-delete-playlist'] = (el, ev, s) => {
    const id = el.dataset.val;
    Store.deletePlaylist(Number(id));
    if (s.route === 'playlist-detail') Store.back();
  };
  coreActions['delete-queue-confirm'] = (el, ev, s) => {
    const q = Store.findQueue(el.dataset.val || el.dataset.id);
    if (!q) return;
    Store.openModal('confirm', { title: Store.t('Delete queue?', '删除队列？'), body: Store.t('This only removes the queue, not your music.', '只会删除队列，不会删除音乐。'), confirmLabel: Store.t('Delete', '删除'), confirmKind: 'danger', confirmAct: 'do-delete-queue', confirmVal: String(q.id) });
  };
  coreActions['do-delete-queue'] = (el, ev, s) => {
    const id = Number(el.dataset.val);
    Store.deleteQueue(id);
    if (s.route === 'queue-detail') { s.route = s.platform === 'android' ? 'queues' : 'queues'; }
  };
  coreActions['clear-history-prompt'] = (el, ev, s) => {
    Store.openModal('confirm', { title: Store.t('Clear playback history?', '清除播放历史？'), body: Store.t('Play counts and last positions will be reset.', '播放次数和上次位置将被清空。'), confirmLabel: Store.t('Clear', '清除'), confirmKind: 'danger', confirmAct: 'do-clear-history' });
  };
  coreActions['do-clear-history'] = (el, ev, s) => { s.historyKeys = []; for (const t of s.tracks) t.lastPlayed = 0; Store.toast(Store.t('Playback history cleared', '播放历史已清除')); Store.render({ full: true }); };
  coreActions['clear-lyrics-prompt'] = (el, ev, s) => {
    Store.openModal('confirm', { title: Store.t('Clear these lyrics?', '清空这首歌的歌词？'), body: Store.t('This only removes the stored lyrics.', '只会删除已保存的歌词。'), confirmLabel: Store.t('Clear', '清空'), confirmKind: 'danger', confirmAct: 'do-clear-lyrics', confirmVal: el.dataset.key || s.currentId });
  };
  coreActions['do-clear-lyrics'] = (el, ev, s) => { const tr = Store.track(el.dataset.val || el.dataset.id); if (tr) { tr.lyrics = ''; tr.lyricsSource = 'local'; } Store.toast(Store.t('Lyrics cleared', '已清空歌词')); Store.render({ full: true }); };
  coreActions['reset-tags-prompt'] = (el, ev, s) => {
    Store.openModal('confirm', { title: Store.t('Reset to scanned tags?', '恢复扫描标签？'), body: Store.t('Your custom title, artist, album, year and track will be removed.', '将删除自定义的标题、艺术家、专辑、年份和音轨号。'), confirmLabel: Store.t('Reset', '恢复'), confirmAct: 'do-reset-tags', confirmVal: el.dataset.key || s.currentId });
  };
  coreActions['do-reset-tags'] = (el, ev, s) => {
    const tr = Store.track(el.dataset.val || el.dataset.id);
    if (tr) { tr.title = tr.baseTitle; tr.artist = tr.baseArtist; tr.album = tr.baseAlbum; tr.year = tr.baseYear; tr.track = tr.baseTrack; tr.customTags = false; }
    Store.toast(Store.t('Reset to scanned tags', '已恢复扫描标签'));
    Store.render({ full: true });
  };
  coreActions['save-bookmark'] = (el, ev, s) => {
    const key = (s.modal && s.modal.key) || el.dataset.key || s.currentId;
    const tr = Store.track(key);
    const noteEl = document.getElementById('bookmark-note-input');
    const note = noteEl ? noteEl.value.trim() : (s.modal?.note || '');
    const pos = s.modal?.position != null ? s.modal.position : s.position;
    if (tr) {
      tr.bookmarks = tr.bookmarks || [];
      tr.bookmarks.unshift({ position: Math.round(pos * 10) / 10, note, created: Math.floor(Date.now() / 1000) });
      Store.toast(Store.t('Bookmark saved', '已添加书签'));
    }
    s.modal = null; Store.render({ full: true });
  };
  coreActions['jump-bookmark'] = (el, ev, s) => {
    Store.seekTo(Number(el.dataset.pos || 0));
    Store.toast(Store.t('Jumped to bookmark', '已跳转到书签'));
  };
  coreActions['delete-bookmark'] = (el, ev, s) => {
    ev.stopPropagation && ev.stopPropagation();
    const tr = Store.track(el.dataset.key);
    if (tr && tr.bookmarks) { tr.bookmarks.splice(Number(el.dataset.idx || 0), 1); Store.render({ full: true }); }
  };
  coreActions['load-playlist-into-queue-prompt'] = (el, ev, s) => {
    Store.openModal('load-queue-from-playlist', { queueId: Number(el.dataset.qid || s.activeQueueId) });
  };
  coreActions['export-m3u-toast'] = () => Store.toast(Store.t('M3U exported to local folder (simulated)', '已导出 M3U（模拟本地保存）'));
  coreActions['export-csv-toast'] = () => Store.toast(Store.t('History CSV exported (simulated)', '播放历史 CSV 已导出（模拟）'));
  coreActions['export-backup-toast'] = () => Store.toast(Store.t('Backup exported: lilt-backup.json (simulated)', '备份已导出：lilt-backup.json（模拟）'));
  coreActions['restore-backup-prompt'] = (el, ev, s) => {
    Store.openModal('confirm', {
      title: Store.t('Restore this backup?', '恢复此备份？'),
      body: Store.t('This replaces playlists, queues, favourites, listening time, history, lyrics, bookmarks, tags and settings on this device. Audio files are not changed.', '这会替换本机的歌单、队列、收藏、听歌时长、历史、歌词、书签、标签和设置；音频文件不会被修改。') + '\n' + Store.t('Backup contains: 5 playlists, 3 queues, 10 favourites.', '备份包含：5 个歌单、3 个队列、10 首收藏。'),
      confirmLabel: Store.t('Restore', '恢复'), confirmAct: 'do-restore-backup',
    });
  };
  coreActions['do-restore-backup'] = () => Store.toast(Store.t('Backup restored (simulated local preview)', '备份已恢复（模拟）'));

  function moveItemByAction(ds, dir, s) {
    const idx = Number(ds.idx), kind = ds.kind || ds.k || 'playlist';
    const key = ds.key;
    const swap = (arr) => {
      const j = idx + dir;
      if (j < 0 || j >= arr.length) return false;
      const tmp = arr[idx]; arr[idx] = arr[j]; arr[j] = tmp; return true;
    };
    if (kind === 'queue-detail' || kind === 'queue-live') {
      const q = Store.findQueue(ds.qid || ds.ctxid || ds.ctxId || s.navParams.detailId);
      if (q) swap(q.songs); else swap(s.queueIds);
    } else if (kind === 'live') swap(s.queueIds);
    else {
      const pid = Number(ds.pid || ds.ctxid || ds.ctxId || s.navParams.detailId);
      const p = Store.findPlaylist(pid);
      if (p) swap(p.songs);
    }
    Store.render({ full: true });
  }

  // Delegated DOM events
  function bindEvents() {
    if (Store._eventsBound) return;
    Store._eventsBound = true;
    const root = document;
    root.addEventListener('click', (ev) => {
      const s = Store.S;
      if (!s) return;
      const target = ev.target && ev.target.closest ? ev.target.closest('[data-act]') : null;
      // Click outside menus closes menus
      if (s.menu && !ev.target.closest('.ctx-menu') && (!target || target.dataset.act !== 'row-menu' && target.dataset.act !== 'open-menu' && !target.dataset.act.startsWith('open-menu'))) {
        s.menu = null; Store.render({ overlayOnly: true });
      }
      // PC R1 Listening Room layered dismissal (popovers first on blank click, then queue/details back to default lyrics).
      if (s.platform === 'pc' && s.design === 'r1' && s.route === 'player' && !s.modal && !s.menu) {
        const hasPop = !!(s.r1ToolsPop || s.lyricsOffsetPopover || s.volumePopup || s.speedPopup);
        if (hasPop) {
          const inPop = ev.target.closest('.r1-tools-pop, .popover-float, [data-dialog-root]');
          const onTrigger = target && (target.dataset.act || '').match(/^(toggle-r1-tools-pop|r1-toggle-tools-pop|toggle-lyrics-offset-popover|toggle-volume-popup)$/);
          if (!inPop && !onTrigger) {
            s.r1ToolsPop = false; s.lyricsOffsetPopover = false; s.volumePopup = false; s.speedPopup = false;
            Store.render({ full: true });
            return;
          }
        } else {
          const inRightPane = ev.target.closest('.r1-room-right');
          const onControl = ev.target.closest('button, input, select, textarea, a, [role="button"], [role="slider"], [data-act], .r1-room-top, .r1-room-bottom');
          if (!inRightPane && !onControl && (s.playerTabPC === 'queue' || s.playerTabPC === 'details')) {
            if (!Store.suppressBroadcast && !Store._syncing) Store.postToHost('action', { act: 'r1-room-panel-close', data: {}, modal: null, route: s.route });
            s.playerTabPC = 'lyrics'; s.r1ToolsPop = false;
            Store.render({ full: true });
            return;
          }
        }
      }
      if (!target) {
        // Click on mini player background (no data-act child) opens player on Android
        const miniOpen = ev.target && ev.target.closest && ev.target.closest('.js-mini-open');
        if (miniOpen && !miniOpen._swipeSuppress && s.route !== 'player') Store.S.actions['open-player']?.(miniOpen, ev, s);
        return;
      }
      const act = target.dataset.act;
      if (!act) return;
      if (target.tagName === 'BUTTON' || target.tagName === 'A') ev.preventDefault();
      if (target._swipeSuppress) { target._swipeSuppress = false; return; }
      const fn = Store.getActionFn(act);
      if (fn) {
        Store.dispatchAction(act, target, ev, false);
        if (!Store.suppressBroadcast && !Store._syncing) Store.postToHost('action', { act, data: extractDataset(target.dataset), modal: s.modal?.kind || null, route: s.route });
      } else {
        // Unknown act is a no-op marker (safe).
      }
    });

    root.addEventListener('input', (ev) => {
      const s = Store.S, el = ev.target;
      if (!el || !s) return;
      const live = el.dataset.live;
      const act = el.dataset.act;
      if (el.classList.contains('js-seek-range')) {
        el.style.setProperty('--fill', `${(Number(el.value) / Number(el.max || 1000)) * 100}%`);
        Store.seekTo(Number(el.value) / Number(el.max || 1000) * (Store.currentTrack()?.duration || 252));
        return;
      }
      if (act && Store.getActionFn(act) && (act === 'eq-band' || act === 'volume-change' || act === 'speed-draft' || act === 'fade-slider')) {
        Store.dispatchAction(act, el, ev);
        return;
      }
      if (act === 'search-input') {
        s.searchQuery = el.value;
        updateSearchResultsOnly(s);
        return;
      }
      if (act === 'settings-search-input') {
        s.settingsSearch = el.value;
        if (window.LiltR1) window.LiltR1.updateSettingsSearchDom(s, s.platform);
        return;
      }
      if (act === 'modal-text-input') {
        const target = (el.closest && el.closest('.sheet-card')) ? (s.sheet || s.modal) : (s.modal || s.sheet);
        if (target) {
          const field = el.dataset.field || 'name';
          target[field] = el.value;
          updateModalDependentDom(s, field, el.value);
        }
        return;
      }
      if (act === 'lyrics-draft-input') {
        if (s.route === 'lyrics-edit') {
          const key = s.navParams.key || s.currentId;
          const tr = Store.track(key);
          if (tr) tr.lyricsDraft = el.value;
          updateLyricsEditorStats(s, el.value);
        } else if (s.modal && s.modal.kind === 'lyrics-editor') {
          s.modal.text = el.value;
          updateLyricsEditorStats(s, el.value);
        }
        return;
      }
      if (act === 'quark-input-live') {
        if (s.modal && s.modal.kind === 'quark-link') { s.modal.input = el.value; updateQuarkPreviewDom(s); }
        else { s.quarkInput = el.value; updateQuarkPreviewDom(s); }
        return;
      }
      if (act === 'quark-keyword-live') {
        if (s.modal && s.modal.kind === 'quark-link') s.modal.keyword = el.value; else s.quarkKeyword = el.value;
      }
      if (act === 'lrc-offset-slider') {
        const tr = Store.track(el.dataset.key || s.currentId);
        if (tr) {
          tr.lyricsOffsetMs = Number(el.value);
          el.style.setProperty('--fill', `${((tr.lyricsOffsetMs + 1000) / 2000) * 100}%`);
          document.querySelectorAll('.js-offset-label').forEach((n) => n.textContent = `${tr.lyricsOffsetMs > 0 ? '+' : ''}${tr.lyricsOffsetMs} ms`);
        }
        return;
      }
    });

    root.addEventListener('change', (ev) => {
      const el = ev.target, s = Store.S;
      if (!el || !s) return;
      const act = el.dataset.act;
      if (act === 'file-import-lrc') {
        const file = el.files && el.files[0];
        if (!file) return;
        const reader = new FileReader();
        reader.onload = () => {
          const text = String(reader.result || '');
          const key = el.dataset.key || s.navParams.key || s.currentId;
          const tr = Store.track(key);
          if (tr) {
            if (s.route === 'lyrics-edit') { tr.lyricsDraft = text; }
            else tr.lyrics = text;
          }
          Store.render({ full: true });
          Store.toast(Store.t('Imported lyrics file', '已导入歌词文件'));
        };
        reader.readAsText(file, 'utf-8');
        return;
      }
      if (act === 'file-import-backup') {
        const file = el.files && el.files[0];
        if (file) {
          Store.openModal('confirm', { title: Store.t('Restore this backup?', '恢复此备份？'), body: Store.t('Backup contains local playlists, queues and settings from file: ', '备份文件包含本地歌单、队列与设置：') + file.name, confirmLabel: Store.t('Restore', '恢复'), confirmAct: 'do-restore-backup' });
        }
        return;
      }
      if (act === 'file-wallpaper') {
        const file = el.files && el.files[0];
        if (file) {
          const reader = new FileReader();
          reader.onload = () => { s.customWallpaper = String(reader.result); s.customWallpaperName = file.name; s.pack = 'custom'; Store.render({ full: true }); };
          reader.readAsDataURL(file);
        }
        return;
      }
      if (act === 'select-change') {
        if (Store.actions[el.dataset.handler]) Store.actions[el.dataset.handler](el, ev, s);
        else if (el.dataset.target === 'lyrics-provider') { s.lyricsProvider = el.value; Store.render({ full: true }); }
        else if (el.dataset.target === 'output-device') { s.outputDevice = el.value; Store.render({ full: true }); }
        return;
      }
      if (act && Store.getActionFn(act) && (act === 'eq-band' || act === 'fade-slider')) Store.dispatchAction(act, el, ev);
    });

    root.addEventListener('submit', (ev) => { ev.preventDefault(); });

    // Pointer gestures (mini player swipe, row left swipe, lock screen swipe)
    bindPointerGestures();
  }

  function extractDataset(ds) {
    const out = {};
    for (const [k, v] of Object.entries(ds)) if (k !== 'act') out[k] = v;
    return out;
  }

  function updateSearchResultsOnly(s) {
    document.querySelectorAll('.js-search-clear-btn').forEach((b) => { b.style.visibility = s.searchQuery ? 'visible' : 'hidden'; });
    const containers = document.querySelectorAll('.js-search-results-slot');
    if (!containers.length) return;
    // Render search results HTML through registered search renderer (platform/design-specific helper).
    const rfn = (Store.searchRenderers && Store.searchRenderers[`${s.platform}:${s.design}`]) || Store.renderSearchResultsFn;
    if (rfn) {
      const html = rfn(s, s.searchQuery);
      containers.forEach((c) => { c.innerHTML = html; });
      Store.syncPlaybackDom(true);
      Store.positionMenus();
    }
  }

  function updateModalDependentDom(s, field, value) {
    if (Store.modalDependentUpdate) Store.modalDependentUpdate(s, field, value);
    const c = s.sheet || s.modal || {};
    if (field === 'name') {
      const modalCard = document.querySelector('.modal-card, .sheet-card');
      if (modalCard) {
        modalCard.querySelectorAll('[data-confirm-name]').forEach((btn) => {
          btn.disabled = !String(value).trim();
          if (!btn.classList.contains('m3-sel-text-btn')) { /* keep btn style */ }
          else btn.style.opacity = String(value).trim() ? '1' : '.45';
        });
      }
    }
    if (field === 'new_name') {
      const btnEl = document.querySelector('[data-newplaylist-name-btn]');
      if (btnEl) { btnEl.disabled = !String(value).trim(); btnEl.style.opacity = String(value).trim() ? '1' : '.45'; }
      // Update ATP bottom primary button enabled state on PC/sheet without re-render
      const mCard = document.querySelector('.modal-card, .sheet-card');
      if (mCard && c) {
        const can = newSetSize(c) || String(value).trim().length > 0;
        mCard.querySelectorAll('.modal-foot .btn-primary, .modal-foot .btn-tonal, .sheet-foot .m3-cpill.selected').forEach((b) => { b.disabled = !can; });
      }
    }
  }
  function newSetSize(c) { return (c.selected && c.selected.length || 0) + (c.favorite ? 1 : 0); }

  function updateLyricsEditorStats(s, text) {
    const doc = D.parseLyrics(text || '');
    document.querySelectorAll('.js-lrc-stats').forEach((el) => {
      el.textContent = doc.empty ? Store.t('Plain text · 0 timed lines', '纯文本 · 0 行带时间') : `${doc.lines.length} ${Store.t('timed lines', '行带时间')}`;
    });
    const prev = document.getElementById('lyrics-timing-preview');
    if (prev) prev.innerHTML = D.lyricsLinesHtml ? '' : '';
  }

  function updateQuarkPreviewDom(s) {
    const slot = document.getElementById('quark-parse-result');
    if (!slot) return;
    const raw = (s.modal && s.modal.kind === 'quark-link') ? (s.modal.input || '') : (s.quarkInput || '');
    slot.innerHTML = renderQuarkResultHtml(raw, s.lang);
  }

  function renderQuarkResultHtml(raw, lang) {
    if (!String(raw || '').trim()) return '';
    const r = D.parseQuarkInput(raw);
    if (r.kind === 'found') {
      return `<div class="quark-result-box card" style="margin-top:10px">
        <div class="row gap8" style="color:var(--accent);font-weight:600;margin-bottom:6px">${window.LiltIcons.icon('link')}<span>${lang === 'zh' ? '已识别夸克网盘分享（本地解码，未联网）' : 'Quark share detected (decoded locally, offline)'}</span></div>
        <div class="mono ellip" style="font-size:11.5px">${esc(r.info.url)}</div>
        <div class="row gap8" style="margin-top:6px;font-size:11.5px"><span class="muted">${lang === 'zh' ? '提取码：' : 'Code: '}</span><b class="mono">${esc(r.info.pwd || '—')}</b></div>
        <div class="row gap8" style="margin-top:10px;flex-wrap:wrap">
          <button type="button" class="btn btn-primary btn-sm" data-act="copy-local" data-text="${esc(r.info.url)}">${window.LiltIcons.icon('link')}<span>${lang === 'zh' ? '复制链接' : 'Copy link'}</span></button>
          ${r.info.pwd ? `<button type="button" class="btn btn-ghost btn-sm" data-act="copy-local" data-text="${esc(r.info.pwd)}"><span>${lang === 'zh' ? '复制提取码' : 'Copy code'}</span></button>` : ''}
          <button type="button" class="btn btn-ghost btn-sm" data-act="quark-open-external-demo" data-url="${esc(r.info.url)}">${window.LiltIcons.icon('openExternal')}<span>${lang === 'zh' ? '打开' : 'Open'}</span></button>
        </div>
      </div>`;
    }
    const msg = r.kind === 'detail'
      ? (lang === 'zh' ? '这是歌曲详情页地址。请在该页右键「下载歌曲」复制链接（含 /dp/ 的地址）后粘贴到这里。' : 'This is a song page URL. On that page right-click “下载歌曲” and copy its link (containing /dp/), then paste it here.')
      : (lang === 'zh' ? '未能从粘贴内容中识别出夸克网盘链接。' : 'No Quark share link found in the pasted text.');
    return `<div class="quark-err-box ${r.kind === 'detail' ? 'warn' : 'danger'}" style="margin-top:10px;padding:9px 12px;border-radius:8px;background:var(--accent-soft);font-size:11.5px;line-height:1.5;color:${r.kind === 'detail' ? 'var(--accent)' : 'var(--danger)'}">${esc(msg)}</div>`;
  }
  Store.renderQuarkResultHtml = renderQuarkResultHtml;

  // Copy and other small core helpers
  coreActions['copy-local'] = (el, ev, s) => {
    const text = el.dataset.text || '';
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(() => Store.toast(Store.t('Copied to clipboard', '已复制到剪贴板'))).catch(() => fallbackCopy(text));
    } else fallbackCopy(text);
  };
  coreActions['quark-open-external-demo'] = (el, ev, s) => {
    s.modal = null; s.sheet = null;
    Store.render({ overlayOnly: true });
    Store.toast(Store.t('Simulated opening external link (blocked in offline prototype)', '模拟打开外部链接（离线原型不发起请求）') + ': ' + (el.dataset.url || '').slice(0, 34));
  };
  coreActions['quark-search-browser-demo'] = (el, ev, s) => {
    const kw = (document.getElementById('quark-keyword-field')?.value || s.modal?.keyword || s.quarkKeyword || '').trim();
    s.quarkBrowserUrl = D.quarkSearchUrl(kw);
    if (s.modal) { s.modal.keyword = kw; s.modal.showBrowserUrl = s.quarkBrowserUrl; Store.render({ overlayOnly: true }); }
    else Store.render({ full: true });
  };
  coreActions['quark-run-local-decode'] = (el, ev, s) => {
    updateQuarkPreviewDom(s);
  };
  function fallbackCopy(text) {
    try {
      const ta = document.createElement('textarea');
      ta.value = text; ta.style.position = 'fixed'; ta.style.left = '-9999px';
      document.body.appendChild(ta); ta.select(); document.execCommand('copy'); ta.remove();
      Store.toast(Store.t('Copied to clipboard', '已复制到剪贴板'));
    } catch (e) { Store.toast(text); }
  }

  coreActions['set-setting-flag'] = (el, ev, s) => {
    const key = el.dataset.flag || el.dataset.key;
    if (!key) return;
    s[key] = !s[key];
    Store.render({ full: true });
  };
  coreActions['set-setting-value'] = (el, ev, s) => {
    const key = el.dataset.key, val = el.dataset.val;
    if (val === 'true' || val === 'false') s[key] = val === 'true';
    else if (val !== '' && val != null && !isNaN(Number(val)) && el.dataset.num === '1') s[key] = Number(val);
    else s[key] = val;
    Store.render({ full: true });
  };
  coreActions['lyrics-setting-slider'] = (el, ev, s) => {
    const key = el.dataset.key;
    const v = Number(el.value);
    s[key] = v;
    el.style.setProperty('--fill', `${((v - Number(el.min)) / (Number(el.max) - Number(el.min))) * 100}%`);
    document.querySelectorAll(`.js-setting-val-${key}`).forEach((n) => {
      if (key === 'lyricsFontSize') n.textContent = `${Number(v).toFixed(1)} ${s.platform === 'pc' ? 'px' : 'sp'}`;
      else if (key === 'lyricsOpacity') n.textContent = `${Math.round(v)} %`;
      else if (key === 'floatingWidthDp') n.textContent = `${Math.round(v)} dp`;
      else n.textContent = `${Number(v).toFixed(1)} ${key === 'floatingFontSize' ? 'sp' : 'px'}`;
    });
    // Update preview text without re-render
    const prevMain = document.querySelector('.js-lyrics-setting-preview-main');
    const prevSub = document.querySelector('.js-lyrics-setting-preview-sub');
    if (prevMain && key === 'lyricsFontSize') prevMain.style.fontSize = `${v + 2}px`;
    if (prevSub && key === 'lyricsFontSize') prevSub.style.fontSize = `${v}px`;
    if ((prevMain || prevSub) && key === 'lyricsOpacity') { if (prevMain) prevMain.style.opacity = `${v / 100}`; if (prevSub) prevSub.style.opacity = `${v / 100}`; }
  };
  coreActions['lyrics-setting-reset'] = () => {
    const s = Store.S;
    s.lyricsFontSize = s.platform === 'android' ? 15 : 14;
    s.lyricsOpacity = 100;
    Store.render({ full: true });
    Store.toast(Store.t('Lyric appearance restored', '歌词外观已恢复默认'));
  };
  coreActions['clear-lyrics-cache'] = () => { Store.S.lyricsCacheCount = 0; Store.toast(Store.t('Cleared lyrics cache', '已清理歌词缓存')); Store.render({ full: true }); };
  coreActions['set-lyrics-provider'] = (el, ev, s) => { s.lyricsProvider = el.dataset.val || el.value; Store.render({ full: true }); };
  coreActions['toggle-lockscreen-preview-perm'] = () => {
    const s = Store.S;
    if (s.overlayPerm) Store.navigate('lockscreen');
    else s.modal = { kind: 'overlay-permission-hint', nextRoute: 'lockscreen' }, Store.render({ overlayOnly: true });
  };
  coreActions['grant-overlay-permission'] = (el, ev, s) => {
    s.overlayPerm = true; s.modal = null; s.overlayPermHint = false;
    Store.toast(Store.t('Overlay permission granted (simulated)', '已授予悬浮窗权限（模拟）'));
    if (el.dataset.next === 'player-overlay') { s.modal = null; s.floatingLyrics = true; Store.render({ full: true }); }
    else Store.render({ full: true });
  };

  // Lyrics viewer/editor shared actions
  coreActions['save-lyrics-route'] = (el, ev, s) => {
    const key = s.navParams.key || el.dataset.key || s.currentId;
    const tr = Store.track(key);
    if (tr) {
      const ta = document.getElementById('lyrics-editor-textarea');
      if (ta) tr.lyrics = ta.value; else if (tr.lyricsDraft != null) tr.lyrics = tr.lyricsDraft;
      tr.lyricsSource = 'local'; tr.lyricsProvider = ''; delete tr.lyricsDraft;
      Store.toast(Store.t('Lyrics saved', '歌词已保存'));
    }
    Store.render({ full: true });
  };
  coreActions['save-lyrics-modal'] = (el, ev, s) => {
    const key = s.modal?.key || s.currentId, text = s.modal?.text || '';
    const tr = Store.track(key);
    if (tr) { tr.lyrics = text; tr.lyricsSource = 'local'; tr.lyricsProvider = ''; }
    s.modal = null;
    Store.toast(Store.t('Lyrics saved', '歌词已保存'));
    Store.render({ full: true });
  };

  // Tag editor actions
  coreActions['save-tags-modal'] = (el, ev, s) => {
    saveTagsFromDom(s, s.modal?.keys || [s.currentId]);
    s.modal = null; Store.toast(Store.t('Tags saved locally (audio file unchanged)', '标签已保存（不修改音频文件）'));
    Store.render({ full: true });
  };
  coreActions['save-tags-route'] = (el, ev, s) => {
    const key = s.navParams.key || el.dataset.key || s.currentId;
    saveTagsFromDom(s, [key]);
    Store.toast(Store.t('Tags saved locally', '标签已保存'));
    Store.back();
  };
  coreActions['import-m3u-demo'] = () => { Store.toast(Store.t('M3U import simulated locally', '已模拟导入 M3U（本地演示）')); };
  coreActions['open-relink-missing'] = (el, ev, s) => { Store.openModal('relink-missing', { missingId: el.dataset.mid || el.dataset.id }); };
  coreActions['open-full-from-mini'] = (el, ev, s) => { s.miniPlayerSetting = false; s.route = 'player'; Store.render({ full: true }); };
  coreActions['set-min-play-pct'] = (el, ev, s) => { s.minPlayPercent = Number(el.dataset.val); Store.render({ full: true }); };
  coreActions['set-queue-conflict'] = (el, ev, s) => { s.queueConflict = el.dataset.val; Store.render({ full: true }); };
  coreActions['r1-tools-sheet'] = (el, ev, s) => { Store.openSheet('tools', {}); };
  coreActions['open-theme-menu-r1'] = (el, ev, s) => { const r = el && el.getBoundingClientRect ? el.getBoundingClientRect() : null; Store.openMenu('theme', r, { align: 'right' }); };
  function saveTagsFromDom(s, keys) {
    const read = (id) => { const n = document.getElementById(id); return n ? n.value : ''; };
    const vals = { title: read('tag-field-title'), artist: read('tag-field-artist'), album: read('tag-field-album'), genre: read('tag-field-genre'), year: read('tag-field-year'), track: read('tag-field-track') };
    for (const k of keys) {
      const tr = Store.track(k);
      if (!tr) continue;
      // Multi-select: empty fields left unchanged.
      if (keys.length === 1 || vals.title.trim()) tr.title = vals.title.trim() || tr.title;
      if (keys.length === 1 || vals.artist.trim()) tr.artist = vals.artist.trim() || tr.artist;
      if (keys.length === 1 || vals.album.trim()) tr.album = vals.album.trim() || tr.album;
      if (vals.genre.trim() || keys.length === 1) tr.genre = vals.genre.trim();
      if (vals.year.trim()) { const y = parseInt(vals.year, 10); if (Number.isFinite(y) && y >= 0) tr.year = y; else { Store.toast(Store.t('Year must be a whole number', '年份请输入非负整数')); return; } }
      if (vals.track.trim()) { const tno = parseInt(vals.track, 10); if (Number.isFinite(tno) && tno >= 0) tr.track = tno; }
      tr.customTags = true;
    }
  }

  // Pointer gesture engine
  function bindPointerGestures() {
    let drag = null;
    document.addEventListener('pointerdown', (ev) => {
      const s = Store.S;
      if (!s || ev.button > 0) return;
      // 1. Mini player swipe strip
      const mini = ev.target.closest('.js-mini-swipe');
      if (mini && !ev.target.closest('button')) {
        drag = { type: 'mini', el: mini, startX: ev.clientX, startY: ev.clientY, dx: 0, dy: 0, lastX: ev.clientX, lastT: performance.now(), vx: 0, active: false, w: mini.clientWidth || 240 };
        return;
      }
      // 2. R1 row left swipe
      const face = ev.target.closest('[data-swipe-row]');
      if (face && s.platform === 'android' && !ev.target.closest('button')) {
        drag = { type: 'row', el: face, startX: ev.clientX, startY: ev.clientY, dx: 0, active: false, key: face.dataset.swipeRow };
        return;
      }
      // 3. Lock screen swipe (Baseline: swipe up; R1: swipe left)
      const lock = ev.target.closest('.js-lock-drag');
      if (lock) {
        const dir = lock.dataset.lockDir || 'up';
        if (ev.target.closest('button')) return;
        // Horizontal lock-unlock must never hijack seek-bar / slider horizontal drags.
        if ((dir === 'left' || dir === 'both') && ev.target.closest('input, .m3-seek-col')) return;
        drag = { type: 'lock', dir, el: lock, startX: ev.clientX, startY: ev.clientY, dx: 0, dy: 0, active: false };
      }
    });

    document.addEventListener('pointermove', (ev) => {
      if (!drag) return;
      const s = Store.S;
      if (drag.type === 'mini') {
        const dx = ev.clientX - drag.startX, dy = ev.clientY - drag.startY;
        if (!drag.active) {
          if (Math.abs(dx) < 6 || Math.abs(dx) < Math.abs(dy)) return;
          drag.active = true;
          try { drag.el.setPointerCapture(ev.pointerId); } catch (e) {}
        }
        const curW = drag.w;
        let eff = dx;
        // Edge resist when no neighbor: peek neighbor existence
        const hasNext = !!peekNeighborId(1), hasPrev = !!peekNeighborId(-1);
        if (dx < 0 && !hasNext) eff = dx * 0.28;
        if (dx > 0 && !hasPrev) eff = dx * 0.28;
        eff = clamp(eff, -curW, curW);
        drag.dx = eff;
        const nowT = performance.now();
        drag.vx = (ev.clientX - drag.lastX) / Math.max(1, nowT - drag.lastT) * 1000;
        drag.lastX = ev.clientX; drag.lastT = nowT;
        applyMiniSwipeVisual(drag.el, eff, curW, s);
      } else if (drag.type === 'row') {
        const dx = ev.clientX - drag.startX, dy = ev.clientY - drag.startY;
        if (!drag.active) {
          if (Math.abs(dx) < 8 || Math.abs(dx) < Math.abs(dy)) return;
          drag.active = true;
          try { drag.el.setPointerCapture(ev.pointerId); } catch (e) {}
        }
        drag.dx = clamp(dx, -160, 0);
        drag.el.style.transition = 'none';
        drag.el.style.transform = `translateX(${drag.dx}px)`;
      } else if (drag.type === 'lock') {
        if (drag.dir === 'left' || drag.dir === 'both') {
          const dx = ev.clientX - drag.startX, dy = ev.clientY - drag.startY;
          if (!drag.active) {
            const noStart = drag.dir === 'both' ? (Math.abs(dx) <= 8 || Math.abs(dx) < Math.abs(dy)) : (dx > -8 || Math.abs(dx) < Math.abs(dy));
            if (noStart) return;
            drag.active = true;
            try { drag.el.setPointerCapture(ev.pointerId); } catch (e) {}
          }
          drag.dx = drag.dir === 'both' ? clamp(dx, -170, 170) : clamp(dx, -170, 0);
          drag.el.style.transition = 'none';
          drag.el.style.transform = `translateX(${drag.dx}px)`;
        } else {
          const dy = ev.clientY - drag.startY;
          if (!drag.active) {
            if (Math.abs(dy) < 8 || dy > 0) return;
            drag.active = true;
            try { drag.el.setPointerCapture(ev.pointerId); } catch (e) {}
          }
          drag.dy = clamp(dy, -500, 0);
          drag.el.style.transition = 'none';
          drag.el.style.transform = `translateY(${drag.dy}px)`;
          drag.el.style.borderRadius = `${Math.min(28, -drag.dy * 0.08)}px 28px 0 0`;
        }
      }
    });

    const endDrag = (ev, cancelled = false) => {
      if (!drag) return;
      const d = drag; drag = null;
      const s = Store.S;
      if (d.type === 'mini') {
        if (!d.active) return;
        d.el._swipeSuppress = true;
        setTimeout(() => { d.el._swipeSuppress = false; }, 120);
        const dist = Math.abs(d.dx);
        const velocity = Math.abs(d.vx || 0);
        const pass = dist >= 40 || velocity >= 560;
        const dir = d.dx < 0 ? 1 : -1; // swipe left (negative dx) -> next (direction 1 in native miniSwipeDirection)
        const canGo = dir > 0 ? !!peekNeighborId(1) : !!peekNeighborId(-1);
        if (pass && canGo) {
          // Commit next/previous with short slide out of current strip
          const curStrip = d.el.querySelector('.js-mini-cur-strip') || d.el;
          curStrip.style.transition = s.reduceMotion ? 'none' : 'transform 170ms cubic-bezier(.2,.8,.2,1), opacity 170ms';
          const targetX = dir > 0 ? -d.w : d.w;
          curStrip.style.transform = `translateX(${targetX}px)`;
          curStrip.style.opacity = '0.4';
          setTimeout(() => {
            if (dir > 0) Store.nextTrack(); else Store.prevTrack();
          }, s.reduceMotion ? 0 : 155);
        } else {
          const curStrip = d.el.querySelector('.js-mini-cur-strip');
          if (curStrip) { curStrip.style.transition = s.reduceMotion ? 'none' : 'transform 360ms cubic-bezier(.22,.9,.3,1.16), opacity .2s'; curStrip.style.transform = 'translateX(0px)'; curStrip.style.opacity = '1'; }
          const prevStrip = document.querySelector('.js-mini-neighbor-prev'), nextStrip = document.querySelector('.js-mini-neighbor-next');
          if (prevStrip) { prevStrip.style.opacity = '0'; prevStrip.style.transform = `translateX(${-d.w}px)`; }
          if (nextStrip) { nextStrip.style.opacity = '0'; nextStrip.style.transform = `translateX(${d.w}px)`; }
        }
      } else if (d.type === 'row') {
        d.el._swipeSuppress = true;
        setTimeout(() => { d.el._swipeSuppress = false; }, 150);
        d.el.style.transition = s.reduceMotion ? 'none' : 'transform 240ms cubic-bezier(.2,.85,.25,1)';
        if (d.dx < -52) {
          // Close any other open swipe row
          document.querySelectorAll('[data-swipe-row].swipe-open').forEach((o) => { if (o !== d.el) { o.classList.remove('swipe-open'); o.style.transform = ''; } });
          d.el.classList.add('swipe-open');
          d.el.style.transform = 'translateX(-160px)';
        } else {
          d.el.classList.remove('swipe-open');
          d.el.style.transform = '';
        }
      } else if (d.type === 'lock') {
        if (d.dir === 'left' || d.dir === 'both') {
          d.el.style.transition = s.reduceMotion ? 'none' : 'transform 360ms cubic-bezier(.2,.85,.25,1), opacity .3s';
          const pass = !cancelled && (d.dir === 'both' ? Math.abs(d.dx) >= 104 : d.dx <= -104);
          if (pass) {
            s.lockRevealed = true;
            d.el.style.transform = d.dx >= 0 ? 'translateX(110%)' : 'translateX(-110%)';
            d.el.style.opacity = '0';
            d.el.style.pointerEvents = 'none';
            setTimeout(() => { if (s.route === 'lockscreen') Store.render({ full: true }); }, s.reduceMotion ? 0 : 280);
          } else {
            d.el.style.transform = 'translateX(0px)';
            d.el.style.opacity = '1';
          }
        } else {
          d.el.style.transition = s.reduceMotion ? 'none' : 'transform 360ms cubic-bezier(.2,.85,.25,1), border-radius 360ms';
          if (!cancelled && d.dy <= -104) {
            s.lockRevealed = true;
            d.el.style.transform = 'translateY(-110%)';
            d.el.style.opacity = '0';
            d.el.style.pointerEvents = 'none';
            setTimeout(() => { if (s.route === 'lockscreen') Store.render({ full: true }); }, s.reduceMotion ? 0 : 280);
          } else {
            d.el.style.transform = 'translateY(0px)';
            d.el.style.borderRadius = '0px';
            d.el.style.opacity = '1';
          }
        }
      }
    };
    document.addEventListener('pointerup', (ev) => endDrag(ev, false));
    document.addEventListener('pointercancel', (ev) => endDrag(ev, true));
  }

  function peekNeighborId(dir) {
    const s = Store.S, q = Store.liveQueueIds();
    if (!q.length) return null;
    let idx = q.indexOf(s.currentId);
    if (idx < 0) idx = 0;
    let next = idx + dir;
    if (next < 0) { if (s.mode === 'sequential') return null; next = q.length - 1; }
    if (next >= q.length) { if (s.mode === 'sequential') return null; next = 0; }
    return q[next];
  }

  function applyMiniSwipeVisual(el, dx, w, s) {
    const cur = el.querySelector('.js-mini-cur-strip');
    const prevEl = el.querySelector('.js-mini-neighbor-prev');
    const nextEl = el.querySelector('.js-mini-neighbor-next');
    if (cur) cur.style.transform = `translateX(${dx}px)`;
    // Also apply on wrapper itself when using direct transform fallback
    if (nextEl) { nextEl.style.transform = `translateX(${w + dx}px)`; nextEl.style.opacity = String(clamp(0.55 + 0.45 * (-dx / w), 0.3, 1)); }
    if (prevEl) { prevEl.style.transform = `translateX(${-w + dx}px)`; prevEl.style.opacity = String(clamp(0.55 + 0.45 * (dx / w), 0.3, 1)); }
    el.dataset.dragDx = String(Math.round(dx));
  }

  Store.coreActions = coreActions;
  Store.renderQuarkResultHtml = renderQuarkResultHtml;
  Store.openAddToPlaylistSmart = openAddToPlaylistSmart;
  Store.openTagEditorSmart = openTagEditorSmart;
  Store.applyHostCommand = Store.applyHostCommand.bind(Store);
  Store.bindEvents = bindEvents;

  Store.searchRenderers = {};
  Store.registerActions(coreActions, 'core');
  window.LiltStore = Store;
})();
