/* Lilt UI Lab — data, formatting, LRC, search/sort, EQ and theme token engine (UI-only). */
(function () {
  'use strict';

  const FAV_RED = '#E8323C';

  const esc = (v) => String(v == null ? '' : v)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  const clamp = (v, a, b) => Math.max(a, Math.min(b, v));

  function hexRgb(hex) {
    const h = String(hex || '#000000').replace('#', '');
    const full = h.length === 3 ? h.split('').map((c) => c + c).join('') : h.slice(0, 6);
    const n = parseInt(full, 16);
    return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
  }
  const rgbHex = (r, g, b) => '#' + [r, g, b].map((x) => clamp(Math.round(x), 0, 255).toString(16).padStart(2, '0')).join('');
  function mix(a, b, t) {
    const x = hexRgb(a), y = hexRgb(b);
    return rgbHex(x.r + (y.r - x.r) * t, x.g + (y.g - x.g) * t, x.b + (y.b - x.b) * t);
  }
  function rgba(hex, alpha) {
    const c = hexRgb(hex);
    return `rgba(${c.r},${c.g},${c.b},${Number(alpha).toFixed(3).replace(/0+$/, '').replace(/\.$/, '')})`;
  }
  function lum(hex) {
    const c = hexRgb(hex);
    const ch = [c.r, c.g, c.b].map((v) => {
      const x = v / 255;
      return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
  }
  function contrast(a, b) {
    const la = lum(a), lb = lum(b);
    return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
  }
  function onAccent(bg) {
    const dark = '#17120E', light = '#FFFDF9';
    return contrast(dark, bg) >= contrast(light, bg) ? dark : light;
  }
  function ensureContrast(color, bg, target = 4.5) {
    if (contrast(color, bg) >= target) return color;
    const lC = lum(color), lB = lum(bg);
    const targetInk = lC > lB ? '#FFFFFF' : '#000000';
    let lo = 0, hi = 1;
    for (let i = 0; i < 20; i++) {
      const mid = (lo + hi) / 2;
      if (contrast(mix(color, targetInk, mid), bg) >= target) hi = mid;
      else lo = mid;
    }
    return mix(color, targetInk, hi);
  }

  function fnv1a(text) {
    let h = 0xcbf29ce484222325n;
    const prime = 0x100000001b3n, mask = 0xffffffffffffffffn;
    const bytes = new TextEncoder().encode(String(text));
    for (const b of bytes) {
      h ^= BigInt(b);
      h = (h * prime) & mask;
    }
    return h;
  }
  function hsvHex(h, s, v) {
    h = ((h % 360) + 360) % 360;
    const c = v * s, x = c * (1 - Math.abs(((h / 60) % 2) - 1)), m = v - c;
    let r = 0, g = 0, b = 0;
    if (h < 60) { r = c; g = x; } else if (h < 120) { r = x; g = c; } else if (h < 180) { g = c; b = x; }
    else if (h < 240) { g = x; b = c; } else if (h < 300) { r = x; b = c; } else { r = c; b = x; }
    return rgbHex((r + m) * 255, (g + m) * 255, (b + m) * 255);
  }
  function coverPalette(seed, accent = '#EAA574', dark = true) {
    // BigInt modulo avoids float precision loss from 64-bit FNV hash.
    const h = fnv1a(seed);
    const hue = Number(h % 360n);
    const hue2 = (hue + 38 + Number((h >> 9n) % 40n)) % 360;
    const base = hsvHex(hue, 0.32, dark ? 0.20 : 0.24);
    const deep = hsvHex(hue, 0.42, dark ? 0.11 : 0.14);
    const tint = hsvHex(hue2, 0.58, dark ? 0.82 : 0.68);
    const glow = mix(tint, accent, 0.35);
    return { base, deep, tint, glow, ink: '#F7F2E9', stripe: rgba('#FFFFFF', 26 / 255) };
  }
  function initials(text) {
    const words = String(text || '').trim().split(/\s+/).filter(Boolean);
    let out = '';
    for (const w of words) {
      out += Array.from(w)[0].toUpperCase();
      if (Array.from(out).length >= 2) break;
    }
    return out || '♪';
  }
  function javaHash(str) {
    let h = 0;
    for (let i = 0; i < String(str).length; i++) h = ((h << 5) - h + str.charCodeAt(i)) | 0;
    return h;
  }

  function fmtDur(seconds) {
    if (!Number.isFinite(seconds) || seconds < 0) return '0:00';
    const total = Math.round(seconds);
    const h = Math.floor(total / 3600), m = Math.floor((total % 3600) / 60), s = total % 60;
    return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}` : `${m}:${String(s).padStart(2, '0')}`;
  }
  function fmtTotal(sec, lang) {
    const tm = Math.floor(Math.max(0, Number(sec || 0)) / 60);
    const h = Math.floor(tm / 60), m = tm % 60;
    if (lang === 'zh') return h > 0 ? `${h} 小时 ${m} 分` : `${m} 分钟`;
    return h > 0 ? `${h} hr ${m} min` : `${m} min`;
  }
  function listenStatsForDays(days, refIso = '2026-12-24') {
    const todayStr = refIso;
    const ref = new Date(refIso + 'T00:00:00');
    // Monday start (JS getDay(): 0=Sun..6=Sat -> offset (day+6)%7)
    const off = (ref.getDay() + 6) % 7;
    const monday = new Date(ref.getTime() - off * 86400000);
    const monKey = `${monday.getFullYear()}-${String(monday.getMonth() + 1).padStart(2, '0')}-${String(monday.getDate()).padStart(2, '0')}`;
    let todaySec = 0, weekSec = 0, totalSec = 0;
    for (const [k, v] of Object.entries(days || {})) {
      const n = Number(v) || 0;
      totalSec += n;
      if (k === todayStr) todaySec += n;
      if (k >= monKey && k <= todayStr) weekSec += n;
    }
    return { today: todaySec, week: weekSec, total: totalSec };
  }
  const tracksLabel = (n, lang) => lang === 'zh' ? `${n} 首` : (n === 1 ? '1 track' : `${n} tracks`);
  const songsLabel = (n, lang) => lang === 'zh' ? `${n} 首歌曲` : (n === 1 ? '1 song' : `${n} songs`);
  const albumsLabel = (n, lang) => lang === 'zh' ? `${n} 张专辑` : (n === 1 ? '1 album' : `${n} albums`);
  function whenLabel(tsSec, lang) {
    if (!tsSec) return lang === 'zh' ? '尚未扫描' : 'Never';
    const secs = Math.max(0, Math.floor(Date.now() / 1000) - tsSec);
    if (secs < 60) return lang === 'zh' ? '刚刚' : 'Just now';
    if (secs < 3600) return lang === 'zh' ? `${Math.floor(secs / 60)} 分钟前` : `${Math.floor(secs / 60)} min ago`;
    if (secs < 86400) return lang === 'zh' ? `${Math.floor(secs / 3600)} 小时前` : `${Math.floor(secs / 3600)} hr ago`;
    if (secs < 86400 * 7) return lang === 'zh' ? `${Math.floor(secs / 86400)} 天前` : `${Math.floor(secs / 86400)} days ago`;
    const d = new Date(tsSec * 1000);
    return `${d.getMonth() + 1}/${d.getDate()}`;
  }
  function dateShort(tsMs, lang) {
    if (!tsMs) return lang === 'zh' ? '添加时间未知' : 'Added date unknown';
    const d = new Date(tsMs);
    const mon = ['1月', '2月', '3月', '4月', '5月', '6月', '7月', '8月', '9月', '10月', '11月', '12月'][d.getMonth()];
    return lang === 'zh' ? `${d.getMonth() + 1}月${d.getDate()}日` : `${['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'][d.getMonth()]} ${d.getDate()}`;
  }
  function dateTimeShort(tsMs, lang) {
    const d = new Date(tsMs);
    const hm = `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
    if (lang === 'zh') return `${d.getMonth() + 1}月${d.getDate()}日 ${hm}`;
    return `${['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'][d.getMonth()]} ${d.getDate()}, ${hm}`;
  }

  // ---- LRC parser mirroring library.rs / Lrc.kt semantics ----
  const PURE_KEYS = new Set([
    '此歌曲为没有填词的纯音乐请您欣赏', '此歌曲为没有填词的纯音乐请欣赏', '纯音乐请欣赏', '纯音乐，请欣赏'
  ]);
  const lrcCache = new Map();
  function isPurePhrase(s) {
    const cleaned = String(s || '').replace(/[^\p{L}\p{N}]/gu, '');
    return cleaned === '此歌曲为没有填词的纯音乐请您欣赏' || cleaned === '此歌曲为没有填词的纯音乐请欣赏' || cleaned === '纯音乐请您欣赏' || cleaned === '纯音乐请欣赏' || String(s).trim() === '纯音乐，请欣赏';
  }
  function parseLyrics(text) {
    const key = String(text || '');
    if (lrcCache.has(key)) return lrcCache.get(key);
    const lines = [];
    for (const rawLine of key.split(/\r?\n/)) {
      let rest = rawLine.trim();
      if (!rest) continue;
      const times = [];
      while (rest.startsWith('[')) {
        const end = rest.indexOf(']');
        if (end < 0) break;
        const tag = rest.slice(1, end);
        rest = rest.slice(end + 1).trimStart();
        const sep = tag.indexOf(':');
        if (sep > 0) {
          const min = parseFloat(tag.slice(0, sep));
          const sec = parseFloat(tag.slice(sep + 1).replace(',', '.'));
          if (Number.isFinite(min) && min >= 0 && Number.isFinite(sec) && sec >= 0) times.push(min * 60 + sec);
        }
      }
      if (!rest.trim()) continue;
      if (rest.startsWith('//') && times.length === 1) {
        const trText = rest.slice(2).trim();
        if (trText) {
          const prev = [...lines].reverse().find((l) => Math.abs(l.time - times[0]) <= 0.15);
          if (prev && !prev.translation) {
            prev.translation = trText;
            continue;
          }
        }
      }
      const content = isPurePhrase(rest) ? '纯音乐，请欣赏' : rest;
      for (const time of (times.length ? times : [0])) {
        lines.push({ time, text: content, translation: '' });
      }
    }
    lines.sort((a, b) => a.time - b.time);
    const doc = {
      lines,
      timed: lines.some((l) => l.time > 0),
      empty: lines.length === 0,
      text: key,
      isInstrumentalOnly: lines.length > 0 && lines.every((l) => l.text === '纯音乐，请欣赏'),
    };
    lrcCache.set(key, doc);
    return doc;
  }
  function lyricsPosition(positionSec, offsetMs) {
    return Math.max(0, positionSec - (offsetMs || 0) / 1000);
  }
  function activeLyricIndex(doc, positionSec, offsetMs) {
    if (!doc || doc.empty || !doc.timed) return -1;
    const p = lyricsPosition(positionSec, offsetMs);
    let idx = -1;
    for (let i = 0; i < doc.lines.length; i++) {
      if (doc.lines[i].time <= p + 0.1) idx = i;
      else break;
    }
    return idx;
  }
  function lyricProgress(doc, index, positionSec, offsetMs) {
    if (!doc || index < 0 || !doc.lines[index]) return 0;
    if (!doc.timed) return 1;
    const line = doc.lines[index];
    let nextTime = line.time + 8;
    for (let i = index + 1; i < doc.lines.length; i++) {
      if (doc.lines[i].text.trim()) { nextTime = doc.lines[i].time; break; }
    }
    const span = Math.min(8, Math.max(0.8, nextTime - line.time));
    const p = lyricsPosition(positionSec, offsetMs);
    return clamp((p - line.time) / span, 0, 1);
  }
  function splitTranslation(line) {
    if (!line) return { main: '', sub: '' };
    if (line.translation) return { main: line.text, sub: line.translation };
    const parts = line.text.split('\n');
    return { main: parts[0] || '', sub: parts.slice(1).join(' ') };
  }
  function floatingLyricWindow(doc, positionSec, offsetMs) {
    if (!doc || doc.empty) return { activeIndex: -1, before: '', active: '', after: '' };
    if (!doc.timed) {
      return { activeIndex: -1, before: doc.lines[0] ? splitTranslation(doc.lines[0]).main : '', active: doc.lines[1] ? splitTranslation(doc.lines[1]).main : '', after: doc.lines[2] ? splitTranslation(doc.lines[2]).main : '' };
    }
    const idx = Math.max(0, activeLyricIndex(doc, positionSec, offsetMs));
    return {
      activeIndex: idx,
      before: idx > 0 ? splitTranslation(doc.lines[idx - 1]).main : '',
      active: splitTranslation(doc.lines[idx]).main,
      after: idx + 1 < doc.lines.length ? splitTranslation(doc.lines[idx + 1]).main : '',
    };
  }

  // ---- Sorting / grouping / A-Z / search ----
  const SORT_MODES = ['title', 'artist', 'album', 'duration', 'date_added', 'plays', 'last_played', 'track', 'filename'];
  const SORT_LABEL = {
    title: ['Title', '标题'], artist: ['Artist', '艺术家'], album: ['Album', '专辑'],
    duration: ['Duration', '时长'], date_added: ['Date added', '添加时间'],
    last_played: ['Last played', '最近播放'], plays: ['Play count', '播放次数'],
    track: ['Track number', '音轨号'], filename: ['Filename', '文件名'],
  };
  function sortLabel(sort, lang, favorites) {
    if (sort === 'date_added' && favorites) return lang === 'zh' ? '收藏时间' : 'Date favorited';
    const p = SORT_LABEL[sort] || SORT_LABEL.title;
    return lang === 'zh' ? p[1] : p[0];
  }
  const defaultDesc = (s) => ['date_added', 'last_played', 'plays'].includes(s);
  const collator = typeof Intl !== 'undefined' ? new Intl.Collator('zh-CN-u-co-pinyin', { sensitivity: 'base', numeric: true }) : null;
  function cmpText(a, b) {
    return collator ? collator.compare(String(a || ''), String(b || '')) : String(a || '').localeCompare(String(b || ''));
  }

  const PINYIN_INITIAL = {
    '林': 'L', '晚': 'W', '山': 'S', '海': 'H', '凌': 'L', '两': 'L', '点': 'D', '蓝': 'L', '玻': 'B', '璃': 'L', '灯': 'D', '塔': 'T',
    '归': 'G', '途': 'T', '星': 'X', '光': 'G', '雨': 'Y', '后': 'H', '环': 'H', '线': 'X', '便': 'B', '利': 'L', '店': 'D', '火': 'H',
    '慢': 'M', '穿': 'C', '人': 'R', '潮': 'C', '日': 'R', '落': 'L', '电': 'D', '台': 'T', '城': 'C', '市': 'S', '轻': 'Q', '晃': 'H',
    '夜': 'Y', '航': 'H', '西': 'X', '飞': 'F', '北': 'B', '岸': 'A', '乐': 'Y', '队': 'D', '陈': 'C', '默': 'M', '雾': 'W', '中': 'Z',
    '信': 'X', '号': 'H', '丢': 'D', '失': 'S', '之': 'Z', '前': 'Q', '无': 'W', '车': 'C', '站': 'Z', '广': 'G', '播': 'B', '逆': 'N',
    '行': 'X', '走': 'Z', '白': 'B', '色': 'S', '噪': 'Z', '音': 'Y', '散': 'S', '以': 'Y', '苏': 'S', '遥': 'Y', '月': 'Y', '入': 'R',
    '云': 'Y', '深': 'S', '不': 'B', '知': 'Z', '处': 'C', '长': 'C', '风': 'F', '渡': 'D', '河': 'H', '梦': 'M', '里': 'L', '见': 'J',
    '青': 'Q', '边': 'B', '来': 'L', '去': 'Q', '旧': 'J', '版': 'B', '现': 'X', '场': 'C', '录': 'L', '已': 'Y', '移': 'Y', '动': 'D',
  };
  function sortInitialFor(str) {
    const s = String(str || '').trim();
    if (!s) return '#';
    const first = Array.from(s)[0];
    if (/[A-Za-z]/.test(first)) return first.toUpperCase();
    if (/[0-9]/.test(first)) return '#';
    if (PINYIN_INITIAL[first]) return PINYIN_INITIAL[first];
    const stripped = s.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
    const ch = stripped[0];
    return /[A-Za-z]/.test(ch) ? ch.toUpperCase() : '#';
  }

  function sortTracks(list, sort, desc, favorites) {
    const arr = [...list];
    const dir = desc ? -1 : 1;
    arr.sort((a, b) => {
      let r = 0;
      if (sort === 'artist') r = cmpText(a.sortArtist || a.artist, b.sortArtist || b.artist) || cmpText(a.sortKey || a.title, b.sortKey || b.title);
      else if (sort === 'album') r = cmpText(a.album, b.album) || cmpText(a.sortKey || a.title, b.sortKey || b.title);
      else if (sort === 'duration') r = a.duration - b.duration || cmpText(a.title, b.title);
      else if (sort === 'date_added') r = (favorites ? ((a.favoriteAt || a.dateAdded) - (b.favoriteAt || b.dateAdded)) : (a.dateAdded - b.dateAdded)) || cmpText(a.sortKey || a.title, b.sortKey || b.title);
      else if (sort === 'plays') r = (a.playCount - b.playCount) || (cmpText(a.sortKey || a.title, b.sortKey || b.title));
      else if (sort === 'last_played') r = ((a.lastPlayed || 0) - (b.lastPlayed || 0)) || cmpText(a.sortKey || a.title, b.sortKey || b.title);
      else if (sort === 'track') r = (a.track || 0) - (b.track || 0) || cmpText(a.album, b.album);
      else if (sort === 'filename') r = cmpText(a.displayName.toLowerCase(), b.displayName.toLowerCase());
      else r = cmpText(a.sortKey || a.title.toLowerCase(), b.sortKey || b.title.toLowerCase());
      return r * dir;
    });
    return arr;
  }

  function indexChar(song, sort) {
    if (!sortHasIndex(sort)) return null;
    if (sort === 'filename') {
      const ch = Array.from(song.displayName.trim())[0] || '#';
      return /[A-Za-z]/.test(ch) ? ch.toUpperCase() : (/[0-9]/.test(ch) ? '#' : (sortInitialFor(song.sortKey || song.title)));
    }
    if (sort === 'artist') return sortInitialFor(song.artist);
    if (sort === 'album') return sortInitialFor(song.album);
    return sortInitialFor(song.sortKey || song.title);
  }
  const sortHasIndex = (sort) => ['title', 'artist', 'album', 'filename'].includes(sort);

  function matchScore(song, query, allowPinyin) {
    const q = query.trim().toLowerCase();
    if (!q) return 0;
    const title = song.title.toLowerCase(), artist = song.artist.toLowerCase(), album = song.album.toLowerCase(), file = song.displayName.toLowerCase();
    const fields = [title, artist, album, file];
    for (let i = 0; i < fields.length; i++) {
      const f = fields[i];
      if (f === q) return 100 - i * 3;
    }
    for (let i = 0; i < fields.length; i++) {
      const f = fields[i];
      if (f.startsWith(q)) return 80 - i * 3;
    }
    for (let i = 0; i < fields.length; i++) {
      const f = fields[i];
      if (f.includes(q)) return 60 - i * 3;
    }
    if (allowPinyin) {
      const py = (song.sortKey || '').replace(/\s+/g, '');
      const initialsStr = (song.sortKey || '').split(/\s+/).filter(Boolean).map((w) => w[0]).join('');
      if (py === q || initialsStr === q) return 45;
      if (py.startsWith(q) || initialsStr.startsWith(q)) return 36;
      if (py.includes(q)) return 28;
    }
    return 0;
  }

  function searchLibrary(tracks, playlists, query) {
    const q = String(query || '').trim();
    if (!q) return null;
    const pureHan = /[\u3400-\u9fff]/.test(q);
    const scored = tracks.map((t) => ({ t, score: matchScore(t, q, !pureHan) })).filter((x) => x.score > 0)
      .sort((a, b) => b.score - a.score || cmpText(a.t.sortKey || a.t.title, b.t.sortKey || b.t.title)).map((x) => x.t);
    const ql = q.toLowerCase();
    const rankNamed = (items, field) => items.map((item) => {
      const v = String(item[field] || '').toLowerCase();
      const s = v === ql ? 100 : v.startsWith(ql) ? 70 : v.includes(ql) ? 50 : 0;
      return { item, s };
    }).filter((x) => x.s > 0).sort((a, b) => b.s - a.s).map((x) => x.item);
    const albumMap = new Map();
    for (const s of tracks) {
      const k = `${s.album}||${s.albumArtist || s.artist}`;
      if (!albumMap.has(k)) albumMap.set(k, { name: s.album, artist: s.artist, songs: [], coverSeed: s.album, cover: s.cover, count: 0 });
      const a = albumMap.get(k); a.songs.push(s); a.count++;
    }
    const artistMap = new Map();
    for (const s of tracks) {
      if (!artistMap.has(s.artist)) artistMap.set(s.artist, { name: s.artist, songs: [], albums: new Set() });
      const a = artistMap.get(s.artist); a.songs.push(s); a.albums.add(s.album);
    }
    const folderMap = new Map();
    for (const s of tracks) {
      const parts = s.folder.split('/');
      for (let i = 1; i <= parts.length; i++) {
        const fp = parts.slice(0, i).join('/');
        if (!folderMap.has(fp)) folderMap.set(fp, { path: fp, name: parts[i - 1], count: 0 });
        folderMap.get(fp).count++;
      }
    }
    const albums = rankNamed([...albumMap.values()], 'name');
    const artists = rankNamed([...artistMap.values()].map((a) => ({ ...a, albumCount: a.albums.size })), 'name');
    const folders = rankNamed([...folderMap.values()], 'name');
    const pls = rankNamed(playlists, 'name');
    return {
      songs: scored, albums, artists, folders, playlists: pls,
      total: scored.length + albums.length + artists.length + folders.length + pls.length,
      isEmpty: scored.length + albums.length + artists.length + folders.length + pls.length === 0,
    };
  }

  // ---- Playback mode ----
  const MODES = ['sequential', 'all', 'one', 'shuffle'];
  function modeMeta(mode, lang) {
    const m = {
      sequential: { icon: 'playlistPlay', zh: '顺序播放', en: 'Play in order', shortZh: '顺序', shortEn: 'Order' },
      all: { icon: 'repeat', zh: '列表循环', en: 'Repeat all', shortZh: '列表', shortEn: 'All' },
      one: { icon: 'repeatOne', zh: '单曲循环', en: 'Repeat one', shortZh: '单曲', shortEn: 'One' },
      shuffle: { icon: 'shuffle', zh: '随机播放', en: 'Shuffle', shortZh: '随机', shortEn: 'Mix' },
    }[mode] || { icon: 'playlistPlay', zh: '顺序播放', en: 'Play in order', shortZh: '顺序', shortEn: 'Order' };
    return { icon: m.icon, label: lang === 'zh' ? m.zh : m.en, short: lang === 'zh' ? m.shortZh : m.shortEn };
  }

  // ---- Equalizer exact tables ----
  const EQ_FREQS = [31.5, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  const EQ_PRESETS = {
    'Flat': [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    'Bass': [6, 6, 4.49, 2.29, 0.70, -3, -2.4, -1.5, -1.5, -1.5],
    'Mid': [-1.5, -1.5, -0.60, 1.10, 3, 6, 4, 0.90, -0.10, -1.5],
    'Treble': [-1.5, -1.5, -1.5, -1.5, -2.10, -2.80, -0.60, 3.10, 4.50, 6],
    'Bass and Treble': [6, 6, 4.50, 1.50, -0.20, -3, -1.20, 1.70, 4, 6],
    'Full Bass': [10, 10, 8, 4.30, 0.50, -6, -5.40, -4.40, -4, -3],
    'Full Mid': [-3, -3, -1.20, 2.20, 5.10, 9.80, 6.80, 1.80, -0.10, -3],
    'Full Treble': [-3, -3, -3.50, -4.50, -5.10, -5.70, -1.80, 4.70, 6.80, 10],
    'Reduced Bass': [-10, -10, -8, -4.40, -2.80, 0, 0, 0, 0, 0],
    'Reduced Mid': [0, 0, -1.60, -4.60, -6.60, -10, -7.80, -4.30, -2.60, 0],
    'Reduced Treble': [0, 0, 0, 0, 0, -0.10, -1.80, -4.70, -6.80, -10],
    'No Bass': [-15, -15, -12.80, -8.80, -5.50, 0, 0, 0, 0, 0],
    'No Mid': [0, 0, -3.30, -9.10, -11.30, -15, -12.60, -8.60, -5.20, 0],
    'No Treble': [0, 0, 0, 0, 0, -0.30, -3.60, -9.20, -12, -15],
    'Classic': [0, 0, 0, 0, 0, -0.10, -1.20, -3, -3.50, -4.10],
    'Dance': [5.80, 3.20, 2.10, 0, 0, -2.70, -2, -2.20, -0.60, 0.10],
    'Live': [-4.50, -3.80, 2.20, 2.20, 2.20, 2.20, 2.10, 1.50, 1.50, 1.50],
    'Speaker': [-9, -8.90, -6.30, -1.40, 0.20, 3, 3, 3, 3, 3],
    'Pop': [1.50, 4.50, 5.80, 3, 1.50, 0, 0, 0, 1.50, 3],
    'Rock': [5.80, 3.20, 1.30, -3, -2.30, 2.30, 3.60, 5.80, 5.80, 5.80],
    'Soft': [5.50, 2.50, 0.90, -2.60, -5, -10.60, -12.40, -13.30, -10.60, -6.70],
    'Techno': [5.80, 5.80, 2.80, -2.50, -1.70, -0.20, 2.50, 6.60, 7, 7.75],
  };
  const EQ_DEVICES = [
    { id: 'speakers', en: 'Built-in speakers', zh: '内置扬声器', icon: 'speaker' },
    { id: 'speakers_headphones', en: 'Speakers/Headphones', zh: '扬声器/耳机', icon: 'speaker' },
    { id: 'headset_earphones', en: 'Headset/Earphones', zh: '头戴耳机/耳塞', icon: 'headphones' },
    { id: 'bluetooth', en: 'Bluetooth', zh: '蓝牙设备', icon: 'bluetooth' },
    { id: 'usb', en: 'USB headset', zh: 'USB 耳机', icon: 'headphones' },
  ];
  function preampDb(eq) {
    if (eq.preampMode === 'headroom') return -eq.headroomDb;
    if (eq.preampMode === 'boost') return eq.boostDb;
    return 0;
  }
  function suggestedHeadroom(eq) {
    const bassDb = eq.bass * 15;
    let peak = -Infinity;
    eq.gains.forEach((g, i) => {
      const f = EQ_FREQS[i];
      const adj = f < 200 ? g + bassDb : f < 3200 ? g - 2 : g - 4;
      if (adj > peak) peak = adj;
    });
    return peak > 6 ? clamp(peak - 6, 0, 30) : null;
  }
  let eqSvgSeq = 0;
  function eqCurveSVG(gains, enabled, strokeColor, width = 640, height = 72) {
    const w = width, h = height, padX = 10, padY = 10;
    const pts = gains.map((g, i) => ({
      x: padX + (w - padX * 2) * (i / (gains.length - 1)),
      y: h / 2 - (g / 16) * (h / 2 - padY),
    }));
    let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const p0 = pts[Math.max(0, i - 1)], p1 = pts[i], p2 = pts[i + 1], p3 = pts[Math.min(pts.length - 1, i + 2)];
      const c1x = p1.x + (p2.x - p0.x) / 6, c1y = p1.y + (p2.y - p0.y) / 6;
      const c2x = p2.x - (p3.x - p1.x) / 6, c2y = p2.y - (p3.y - p1.y) / 6;
      d += ` C ${c1x.toFixed(1)} ${c1y.toFixed(1)}, ${c2x.toFixed(1)} ${c2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`;
    }
    eqSvgSeq += 1;
    const gid = 'eqg' + eqSvgSeq;
    const circles = pts.map((p) => `<circle cx="${p.x.toFixed(1)}" cy="${p.y.toFixed(1)}" r="2.5" fill="${strokeColor}" opacity="${enabled ? 0.9 : 0.35}"/>`).join('');
    return `<svg class="eq-curve-svg" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none" aria-hidden="true">
      <defs><linearGradient id="${gid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${strokeColor}" stop-opacity="${enabled ? 0.16 : 0.04}"/><stop offset="1" stop-color="${strokeColor}" stop-opacity="0"/></linearGradient></defs>
      <line x1="0" y1="${h / 2}" x2="${w}" y2="${h / 2}" stroke="${strokeColor}" stroke-opacity=".13" stroke-dasharray="3 4"/>
      <path d="${d} L ${pts[pts.length - 1].x.toFixed(1)} ${h} L ${pts[0].x.toFixed(1)} ${h} Z" fill="url(#${gid})"/>
      <path d="${d}" fill="none" stroke="${strokeColor}" stroke-width="2" opacity="${enabled ? 0.95 : 0.38}" vector-effect="non-scaling-stroke"/>
      ${circles}
    </svg>`;
  }

  // ---- Deterministic visual spectrum preview (no Math.random; freezes on pause) ----
  const STRAND_GAIN = Array.from({ length: 80 }, (_, i) => 0.58 + 0.42 * (0.5 + 0.5 * Math.sin(i * 12.9898 + 1.7) * Math.cos(i * 3.117 + 0.4)));
  function spectrumLevels(phase) {
    const out = new Float32Array(64);
    for (let i = 0; i < 64; i++) {
      const f = i / 63;
      const bass = Math.exp(-Math.pow((f - 0.10) / 0.13, 2)) * (0.55 + 0.35 * Math.abs(Math.sin(phase * 2.3)));
      const mid = Math.exp(-Math.pow((f - 0.38 - 0.05 * Math.sin(phase * 0.6)) / 0.18, 2)) * (0.36 + 0.25 * Math.abs(Math.sin(phase * 1.7 + 1)));
      const hi = Math.exp(-Math.pow((f - 0.72) / 0.25, 2)) * (0.18 + 0.14 * Math.abs(Math.cos(phase * 3.1 + i * 0.2)));
      const ripple = 0.12 * (0.5 + 0.5 * Math.sin(phase * 4.2 - i * 0.31));
      out[i] = clamp((bass + mid + hi + ripple) * (1 - f * 0.35), 0.03, 1);
    }
    return out;
  }
  function drawSpectrum(canvas, opts = {}) {
    if (!canvas || !canvas.getContext) return;
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(20, Math.round(rect.width || opts.width || 320));
    const h = Math.max(8, Math.round(rect.height || opts.height || 40));
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr); canvas.height = Math.round(h * dpr);
    }
    const ctx = canvas.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    const colors = opts.colors || ['#EAA574', '#F7C9A1', '#EAA574'];
    const phase = opts.phase || 0;
    const vals = opts.active === false ? new Float32Array(64).fill(0) : spectrumLevels(phase);
    const count = clamp(Math.round(w / (opts.pitch || 5.2)), 28, 80);
    const midY = h * 0.5;
    const maxHalf = Math.max(2, h * 0.5 - 3);
    // Center axis
    const gradAxis = ctx.createLinearGradient(0, 0, w, 0);
    gradAxis.addColorStop(0, rgba(colors[0], 0.04));
    gradAxis.addColorStop(0.5, rgba(colors[1], 0.28));
    gradAxis.addColorStop(1, rgba(colors[2], 0.04));
    ctx.fillStyle = gradAxis;
    ctx.fillRect(0, midY - 0.5, w, 1);

    const grad = ctx.createLinearGradient(0, 0, 0, h);
    grad.addColorStop(0, colors[2]);
    grad.addColorStop(0.5, colors[1]);
    grad.addColorStop(1, colors[0]);
    ctx.strokeStyle = grad;
    ctx.lineCap = opts.hard ? 'butt' : 'round';
    const gap = w / count;
    for (let i = 0; i < count; i++) {
      const idx = (i / count) * 63;
      const i0 = Math.floor(idx), frac = idx - i0;
      const sample = vals[i0] * (1 - frac) + vals[Math.min(63, i0 + 1)] * frac;
      const level = (opts.active === false ? 0.07 : sample) * STRAND_GAIN[i % 80];
      const half = Math.max(0.8, level * maxHalf);
      const x = (i + 0.5) * gap;
      ctx.globalAlpha = opts.active === false ? 0.24 : 0.88;
      ctx.lineWidth = opts.hard ? 1.4 : 1.25;
      ctx.beginPath(); ctx.moveTo(x, midY - half); ctx.lineTo(x, midY + half); ctx.stroke();
      if (opts.active !== false && half > maxHalf * 0.42) {
        ctx.fillStyle = colors[2];
        ctx.globalAlpha = 0.65;
        ctx.beginPath(); ctx.arc(x, midY - half - 2.2, 0.85, 0, Math.PI * 2); ctx.fill();
        ctx.beginPath(); ctx.arc(x, midY + half + 2.2, 0.85, 0, Math.PI * 2); ctx.fill();
      }
    }
    ctx.globalAlpha = 1;
  }

  // ---- Theme systems ----
  const PC_ACCENTS = {
    dark: { ember: '#EAA574', sage: '#8ECDB4', rose: '#E795A3', cobalt: '#86ABEE', gold: '#DEBB6E' },
    light: { ember: '#B7532E', sage: '#407D68', rose: '#AE485C', cobalt: '#3B62A3', gold: '#957124' },
  };
  const ANDROID_ACCENTS = [
    { id: 'ember', label: 'Ember', color: '#EAA574' },
    { id: 'sage', label: 'Sage', color: '#9BC49A' },
    { id: 'sky', label: 'Sky', color: '#8FB7F0' },
    { id: 'rose', label: 'Rose', color: '#E6A0B4' },
    { id: 'violet', label: 'Violet', color: '#B4A4F4' },
  ];
  const R1_ACCENTS = {
    ember: { label: '暖陶 Ember', dark: '#EAA574', light: '#B7532E', hi: '#F7C9A1', lo: '#D08B57' },
    sage: { label: '鼠尾草 Sage', dark: '#8ECDB4', light: '#2F6F5C', hi: '#B9E4D3', lo: '#6AA88E' },
    cobalt: { label: '钴蓝 Cobalt', dark: '#86ABEE', light: '#3B62A3', hi: '#B5CBF5', lo: '#5E88D2' },
    rose: { label: '玫瑰 Rose', dark: '#E795A3', light: '#A84462', hi: '#F3BFC8', lo: '#C4687A' },
    gold: { label: '琥珀金 Gold', dark: '#DEBB6E', light: '#8A6518', hi: '#F2D99E', lo: '#BD9647' },
    violet: { label: '暮紫 Violet', dark: '#B4A4F4', light: '#624BB0', hi: '#D0C5FA', lo: '#8A76D4' },
  };

  function pcPalette(pack = 'classic', mode = 'dark', accentId = 'ember', opts = {}) {
    let m = mode;
    if (m === 'system') m = opts.systemDark === false ? 'light' : 'dark';
    if (m === 'day_night' || m === 'daynight') m = opts.daylight === false ? 'dark' : 'light';
    if (!['light', 'dark', 'black'].includes(m)) m = 'dark';
    const dark = m === 'dark' || m === 'black';
    const baseDarkAccent = PC_ACCENTS.dark[accentId] || PC_ACCENTS.dark.ember;
    const accent = PC_ACCENTS[dark ? 'dark' : 'light'][accentId] || baseDarkAccent;
    const accentHi = accentId === 'ember' && dark ? '#F7C9A1' : mix(accent, '#FFFFFF', dark ? 0.34 : 0.26);
    const accentLo = accentId === 'ember' && dark ? '#D08B57' : mix(accent, '#000000', dark ? 0.20 : 0.22);
    const onAccent = dark ? '#1C1410' : '#FFF8F0';
    const base = {
      dark, pack, mode: m, radiusS: 6, radiusM: 8, radiusL: 14, itemGap: 8, buttonPad: 11, contentPad: 26,
      accentHi, accentLo, onAccent, fontDisplay: 'body', good: dark ? '#8ECDB4' : '#3F6E58', warn: dark ? '#D9AE66' : '#8A6413', danger: dark ? '#E79595' : '#A84A44',
    };
    if (pack === 'classic') {
      if (m === 'light') Object.assign(base, { bg: '#F6F2EA', bgAlt: '#EFE9DE', sidebar: '#F1ECE3', surface: '#FBF8F2', surfaceHi: '#EFE9DE', border: '#DCD3C4', borderStrong: '#C9BDA9', text: '#1E1A16', muted: '#5D554D', faint: '#706960' });
      else if (m === 'black') Object.assign(base, { bg: '#030303', bgAlt: '#000000', sidebar: '#000000', surface: '#0A0908', surfaceHi: '#141110', border: '#211D1A', borderStrong: '#302A26', text: '#F8F3EA', muted: '#9B9286', faint: '#807D70', good: '#8ECDB4', warn: '#D9AE66', danger: '#E79595' });
      else Object.assign(base, { bg: '#0B0A09', bgAlt: '#080706', sidebar: '#0B0A09', surface: '#131110', surfaceHi: '#1B1816', border: '#262220', borderStrong: '#35302C', text: '#F8F3EA', muted: '#A39A8E', faint: '#847D73' });
      if (m === 'light') base.accentHi = accentId === 'ember' ? '#D98668' : accentHi, base.accentLo = accentId === 'ember' ? '#8E3D22' : accentLo;
      if (m === 'light') base.onAccent = '#FFF8F0';
      else if (accentId !== 'ember') base.onAccent = onAccent(accent);
      base.accent = accent;
      base.accentSoft = rgba(accent, (dark ? 30 : 26) / 255);
      base.accentDim = rgba(accent, (dark ? 14 : 12) / 255);
      return fixPaletteBorders(base);
    }
    if (pack === 'genshin') return fixPaletteBorders(Object.assign(base, { dark: false, mode: 'light', radiusS: 8, radiusM: 14, radiusL: 22, itemGap: 10, buttonPad: 12, contentPad: 28, fontDisplay: 'serif', bg: '#F2ECE0', bgAlt: '#EDE5D6', sidebar: '#F1E9DA', surface: '#FAF6EE', surfaceHi: '#F3ECDD', border: '#DED3BD', borderStrong: '#C9B99A', text: '#4A3F33', muted: '#5E5345', faint: '#736656', accent: '#286E6A', accentHi: '#3F9F9A', accentLo: '#1F5A57', onAccent: '#FFFDF7', good: '#3F6E58', warn: '#8A6413', danger: '#A84A44', accentSoft: rgba('#286E6A', 26 / 255), accentDim: rgba('#286E6A', 12 / 255) }));
    if (pack === 'zzz') return fixPaletteBorders(Object.assign(base, { dark: true, mode: 'dark', radiusS: 0, radiusM: 0, radiusL: 0, itemGap: 6, buttonPad: 9, contentPad: 18, bg: '#14140F', bgAlt: '#0F0F0B', sidebar: '#17170F', surface: '#1E1E18', surfaceHi: '#26261E', border: '#3A3A30', borderStrong: '#55554A', text: '#F4F2E6', muted: '#A9A58F', faint: '#898977', accent: '#F5E04A', accentHi: '#FFF27A', accentLo: '#C9B72E', onAccent: '#14140F', good: '#8FD6A0', warn: '#F5A623', danger: '#FF5A36', accentSoft: rgba('#F5E04A', 36 / 255), accentDim: rgba('#F5E04A', 18 / 255) }));
    if (pack === 'neon') return fixPaletteBorders(Object.assign(base, { dark: true, mode: 'dark', radiusS: 12, radiusM: 20, radiusL: 28, itemGap: 9, buttonPad: 11, contentPad: 24, bg: '#14101F', bgAlt: '#0F0C18', sidebar: '#161122', surface: '#1E1930', surfaceHi: '#272040', border: '#3B3550', borderStrong: '#5A4F78', text: '#F0EEF8', muted: '#9F99B9', faint: '#87829D', accent: '#F45BB6', accentHi: '#FF8ED0', accentLo: '#C43A8E', onAccent: '#1A0F18', good: '#6EE7B7', warn: '#FBBF24', danger: '#FB7185', accentSoft: rgba('#F45BB6', 36 / 255), accentDim: rgba('#F45BB6', 18 / 255) }));
    if (pack === 'soft') return fixPaletteBorders(Object.assign(base, { dark: false, mode: 'light', radiusS: 10, radiusM: 18, radiusL: 26, itemGap: 12, buttonPad: 12, contentPad: 32, bg: '#F7F6F2', bgAlt: '#F1F0EA', sidebar: '#F3F2ED', surface: '#FDFCFA', surfaceHi: '#F2F0E9', border: '#E6E3DC', borderStrong: '#D5D0C5', text: '#3C4149', muted: '#545A63', faint: '#686D75', accent: '#4F7A63', accentHi: '#7FA88F', accentLo: '#3F6650', onAccent: '#FFFFFF', good: '#4E8B6A', warn: '#A67C2E', danger: '#B25454', accentSoft: rgba('#4F7A63', 30 / 255), accentDim: rgba('#4F7A63', 14 / 255) }));
    // Custom pack without wallpaper falls back to Soft shell in PC code.
    const customBase = pcPalette('soft', 'light', accentId, opts);
    customBase.pack = 'custom'; customBase.contentPad = 28;
    if (opts.wallpaperAccent && opts.hasWallpaper !== false) {
      const wa = ensureContrast(opts.wallpaperAccent, '#131A22', 4.5);
      const isDark = true;
      Object.assign(customBase, { dark: isDark, bg: '#111821', bgAlt: '#0C1219', sidebar: '#131B25', surface: '#17212D', surfaceHi: '#22303F', border: rgba('#FFFFFF', 0.12), borderStrong: rgba('#FFFFFF', 0.22), text: '#F4F1EA', muted: '#B4BECA', faint: '#96A2B2', accent: wa, accentHi: mix(wa, '#FFFFFF', 0.25), accentLo: mix(wa, '#000000', 0.2), onAccent: onAccent(wa), accentSoft: rgba(wa, 0.16), accentDim: rgba(wa, 0.08) });
    }
    return fixPaletteBorders(customBase);
  }

  function fixPaletteBorders(p) {
    p.borderStrong = p.borderStrong || p.border;
    p.accentSoft = p.accentSoft || rgba(p.accent, 0.12);
    p.accentDim = p.accentDim || rgba(p.accent, 0.06);
    return p;
  }

  function androidAccentHex(id, mode) {
    const found = ANDROID_ACCENTS.find((a) => a.id === id);
    return found ? found.color : ANDROID_ACCENTS[0].color;
  }

  function androidScheme(theme = 'dark', accentId = 'ember', pack = 'classic', opts = {}) {
    let resolved = theme;
    if (resolved === 'system') resolved = opts.systemDark === false ? 'light' : 'dark';
    if (resolved === 'black') resolved = 'black';
    const accent = androidAccentHex(accentId, resolved);
    if (pack !== 'classic') {
      const packs = {
        genshin: { primary: '#286E6A', onPrimary: '#FFFDF7', primaryContainer: '#D9E8E4', onPrimaryContainer: '#143B38', secondary: '#C9A24A', background: '#F2ECE0', onBackground: '#4A3F33', surface: '#FAF6EE', onSurface: '#4A3F33', surfaceVariant: '#F3ECDD', onSurfaceVariant: '#665B4C', outline: '#DED3BD', outlineVariant: '#C9B99A', error: '#A84A44', dark: false },
        zzz: { primary: '#F5E04A', onPrimary: '#14140F', primaryContainer: '#3A3520', onPrimaryContainer: '#FFF27A', secondary: '#FF5A36', background: '#14140F', onBackground: '#F4F2E6', surface: '#1E1E18', onSurface: '#F4F2E6', surfaceVariant: '#26261E', onSurfaceVariant: '#A9A58F', outline: '#3A3A30', outlineVariant: '#55554A', error: '#FF5A36', dark: true },
        neon: { primary: '#F45BB6', onPrimary: '#1A0F18', primaryContainer: '#4A1C3E', onPrimaryContainer: '#FF8ED0', secondary: '#45D6E8', background: '#14101F', onBackground: '#F0EEF8', surface: '#1E1930', onSurface: '#F0EEF8', surfaceVariant: '#272040', onSurfaceVariant: '#9A93B5', outline: '#3B3550', outlineVariant: '#5A4F78', error: '#FB7185', dark: true },
        soft: { primary: '#4F7A63', onPrimary: '#FFFFFF', primaryContainer: '#DDEBE2', onPrimaryContainer: '#1E3327', secondary: '#E8C4A0', background: '#F7F6F2', onBackground: '#3C4149', surface: '#FDFCFA', onSurface: '#3C4149', surfaceVariant: '#F2F0E9', onSurfaceVariant: '#6B717B', outline: '#E6E3DC', outlineVariant: '#D5D0C5', error: '#B25454', dark: false },
      };
      if (pack === 'custom') {
        const a = ensureContrast(opts.wallpaperAccent || '#E8C4A0', '#1E1930', 4.5);
        return { primary: a, onPrimary: onAccent(a), primaryContainer: rgba(a, 0.28), onPrimaryContainer: '#FFFDF8', secondary: '#7FD6C3', background: '#14101F', onBackground: '#F0EEF8', surface: 'rgba(30,25,48,0.90)', onSurface: '#F0EEF8', surfaceVariant: '#272040', onSurfaceVariant: '#B9B2CE', outline: '#5A4F78', outlineVariant: '#5A4F78', error: '#FB7185', surfaceContainer: '#231D3A', surfaceContainerHighest: '#2D2547', dark: true, pack };
      }
      const p = packs[pack] || packs.genshin;
      return Object.assign({ outlineVariant: p.outlineVariant, surfaceContainerHighest: p.surfaceVariant, surfaceContainer: mix(p.surface, p.primary, 0.05), surfaceContainerLow: p.surface, surfaceContainerLowest: p.surface }, p, { pack });
    }
    if (resolved === 'light') return {
      primary: accent, onPrimary: '#1C1410', primaryContainer: mix(accent, '#FFFFFF', 0.65), onPrimaryContainer: '#1C1410', secondary: accent,
      background: '#F6F2EA', onBackground: '#1E1A16', surface: '#FBF8F2', onSurface: '#1E1A16', surfaceVariant: '#EFE9DE', onSurfaceVariant: '#6F665C',
      outline: '#DCD3C4', outlineVariant: '#DCD3C4', surfaceContainerHighest: '#EFE9DE', surfaceContainer: '#F4EFE7', surfaceContainerLow: '#FBF8F2', surfaceContainerLowest: '#FFFDF9', error: '#BA1A1A', dark: false, pack,
    };
    if (resolved === 'black') return {
      primary: accent, onPrimary: '#1C1410', primaryContainer: rgba(accent, 0.22), onPrimaryContainer: accent, secondary: accent,
      background: '#030303', onBackground: '#F8F3EA', surface: '#0A0908', onSurface: '#F8F3EA', surfaceVariant: '#141110', onSurfaceVariant: '#9B9286',
      outline: '#302A26', outlineVariant: '#302A26', surfaceContainerHighest: '#141110', surfaceContainer: '#100E0C', surfaceContainerLow: '#0D0B0A', surfaceContainerLowest: '#060504', error: '#FFB4AB', dark: true, pack,
    };
    return {
      primary: accent, onPrimary: '#1C1410', primaryContainer: rgba(accent, 0.24), onPrimaryContainer: '#FFF3E8', secondary: accent,
      background: '#0B0A09', onBackground: '#F8F3EA', surface: '#131110', onSurface: '#F8F3EA', surfaceVariant: '#1B1816', onSurfaceVariant: '#A39A8E',
      outline: '#35302C', outlineVariant: '#35302C', surfaceContainerHighest: '#1B1816', surfaceContainer: '#191614', surfaceContainerLow: '#161311', surfaceContainerLowest: '#0E0C0B', error: '#FFB4AB', dark: true, pack,
    };
  }

  const R1_ACC_LIST = ['ember', 'sage', 'cobalt', 'rose', 'gold', 'violet'];
  function r1Palette(pack = 'classic', mode = 'dark', accentId = 'ember', platform = 'pc', opts = {}) {
    const packMeta = {
      classic: { ornament: 'none', serif: false, rS: 8, rM: 12, rL: 18, rCover: 16, rCard: 16, rPanel: 20, gap: 10, pad: 24 },
      genshin: { ornament: 'gold', serif: true, rS: 8, rM: 12, rL: 18, rCover: 14, rCard: 16, rPanel: 20, gap: 11, pad: 26 },
      zzz: { ornament: 'hazard', serif: false, rS: 0, rM: 2, rL: 4, rCover: 0, rCard: 4, rPanel: 6, gap: 8, pad: 20 },
      neon: { ornament: 'aurora', serif: false, rS: 10, rM: 16, rL: 24, rCover: 20, rCard: 20, rPanel: 24, gap: 10, pad: 24 },
      soft: { ornament: 'paper', serif: false, rS: 10, rM: 16, rL: 24, rCover: 20, rCard: 20, rPanel: 26, gap: 12, pad: 28 },
      custom: { ornament: 'wallpaper', serif: false, rS: 10, rM: 16, rL: 22, rCover: 18, rCard: 18, rPanel: 24, gap: 10, pad: 24 },
    }[pack] || { ornament: 'none', serif: false, rS: 8, rM: 12, rL: 18, rCover: 16, rCard: 16, rPanel: 20, gap: 10, pad: 24 };

    let m = mode;
    if (m === 'system') m = opts.systemDark === false ? 'light' : 'dark';
    if (m === 'day_night') m = opts.daylight === false ? 'dark' : 'light';
    if (pack === 'genshin' || pack === 'soft') m = 'light';
    else if (pack === 'zzz' || pack === 'neon' || pack === 'custom') m = 'dark';
    if (!['light', 'dark', 'black'].includes(m)) m = 'dark';
    const dark = m === 'dark' || m === 'black';

    const aMeta = R1_ACCENTS[accentId] || R1_ACCENTS.ember;
    let accent = dark ? aMeta.dark : aMeta.light;
    let bg, bgAlt, sidebar, surface, surfaceHi, surfaceLow, surfaceHighest, text, muted, faint, secondary;
    if (pack === 'classic') {
      if (dark) {
        bg = m === 'black' ? '#050505' : '#0F1114';
        bgAlt = m === 'black' ? '#020202' : '#0B0D10';
        sidebar = m === 'black' ? '#080808' : '#12151A';
        surface = m === 'black' ? '#0E0E10' : '#171A20';
        surfaceLow = m === 'black' ? '#0A0A0C' : '#13161B';
        surfaceHi = m === 'black' ? '#17171B' : '#20252E';
        surfaceHighest = m === 'black' ? '#1E1E23' : '#272D38';
        text = '#F5F3EE'; muted = '#A6A8AE'; faint = '#858892';
        secondary = '#8ECDB4';
      } else {
        bg = '#F5F4F0'; bgAlt = '#EEEDE8'; sidebar = '#F0EFEA'; surface = '#FCFBF8'; surfaceLow = '#F7F6F2'; surfaceHi = '#ECEAE4'; surfaceHighest = '#E3E0D8';
        text = '#1D2025'; muted = '#5B606A'; faint = '#6E737D'; secondary = '#3F7A67';
      }
    } else if (pack === 'genshin') {
      bg = '#F3EDE2'; bgAlt = '#ECE4D5'; sidebar = '#EFE7D9'; surface = '#FBF7EE'; surfaceLow = '#F7F1E6'; surfaceHi = '#EFE5D3'; surfaceHighest = '#E7DAC3';
      text = '#3D352B'; muted = '#655B4C'; faint = '#786C5B'; accent = '#286E6A'; secondary = '#B89138';
    } else if (pack === 'zzz') {
      bg = '#14140F'; bgAlt = '#0D0D09'; sidebar = '#181812'; surface = '#1E1E18'; surfaceLow = '#181812'; surfaceHi = '#282820'; surfaceHighest = '#323229';
      text = '#F4F2E6'; muted = '#B5B19C'; faint = '#8C8878'; accent = '#F5E04A'; secondary = '#FF5A36';
    } else if (pack === 'neon') {
      bg = '#120E1C'; bgAlt = '#0B0812'; sidebar = '#161124'; surface = '#1C172B'; surfaceLow = '#171223'; surfaceHi = '#28203E'; surfaceHighest = '#342A4D';
      text = '#F6F3FF'; muted = '#B3ACC9'; faint = '#8F87A8'; accent = '#F45BB6'; secondary = '#45D6E8';
    } else if (pack === 'soft') {
      bg = '#F7F6F2'; bgAlt = '#EFEEE8'; sidebar = '#F2F1EC'; surface = '#FDFCFA'; surfaceLow = '#F8F7F3'; surfaceHi = '#ECEAE3'; surfaceHighest = '#E2DFD5';
      text = '#333840'; muted = '#5E6470'; faint = '#737985'; accent = '#4F7A63'; secondary = '#C69464';
    } else { // custom dark glass over wallpaper
      bg = '#10161E'; bgAlt = '#0B1017'; sidebar = '#121A24'; surface = '#17212D'; surfaceLow = '#141D28'; surfaceHi = '#22303F'; surfaceHighest = '#2B3B4E';
      text = '#F6F4EE'; muted = '#B8C1CC'; faint = '#99A5B4'; secondary = '#7FD6C3';
      if (opts.wallpaperAccent) accent = dark ? mix(opts.wallpaperAccent, '#FFFFFF', 0.16) : opts.wallpaperAccent;
    }
    accent = ensureContrast(accent, surface, 4.5);
    const onA = onAccent(accent);
    const accentHi = pack === 'classic' ? (dark ? aMeta.hi : mix(accent, '#FFFFFF', 0.18)) : mix(accent, '#FFFFFF', 0.22);
    const accentLo = pack === 'classic' ? (dark ? aMeta.lo : mix(accent, '#000000', 0.16)) : mix(accent, '#000000', 0.2);
    const mutedSafe = ensureContrast(muted, surface, 4.6);
    const faintSafe = ensureContrast(faint, surface, 4.6);

    return {
      dark, pack, mode: m, accent, accentHi, accentLo, onAccent: onA, secondary,
      bg, bgAlt, sidebar, surface, surfaceHi, surfaceLow, surfaceHighest,
      border: dark ? rgba(text, pack === 'zzz' ? 0.22 : 0.085) : (pack === 'genshin' ? '#DED3BD' : rgba('#1D2025', 0.11)),
      borderStrong: dark ? rgba(text, pack === 'zzz' ? 0.42 : 0.18) : (pack === 'genshin' ? '#C9B99A' : rgba('#1D2025', 0.20)),
      text, muted: mutedSafe, faint: faintSafe,
      accentSoft: rgba(accent, dark ? 0.17 : 0.13), accentDim: rgba(accent, dark ? 0.08 : 0.06),
      primaryContainer: rgba(accent, dark ? 0.22 : 0.16), onPrimaryContainer: dark ? mix(accent, '#FFFFFF', 0.45) : accent,
      surfaceContainer: surface, surfaceContainerHigh: surfaceHi, surfaceContainerHighest: surfaceHighest, surfaceContainerLow: surfaceLow, surfaceContainerLowest: bgAlt,
      good: dark ? '#8FD6A0' : '#2F7A52', warn: dark ? '#F0C36A' : '#8A6413', danger: dark ? '#F28B8B' : '#B43434',
      radiusS: packMeta.rS, radiusM: packMeta.rM, radiusL: packMeta.rL,
      radiusCover: packMeta.rCover, radiusCard: packMeta.rCard, radiusPanel: packMeta.rPanel, radiusPill: 999,
      itemGap: packMeta.gap, contentPad: packMeta.pad,
      fontDisplay: packMeta.serif ? 'serif' : 'display',
      ornament: packMeta.ornament,
      spectrumColors: pack === 'genshin' ? ['#2C7C78', '#63BDB7', '#C9A24A'] : pack === 'zzz' ? ['#C9B72E', '#F5E04A', '#FFF27A'] : pack === 'neon' ? ['#3EE8FF', '#9B5CFF', '#FF2F87'] : pack === 'soft' ? ['#A9C6B2', '#7FA88F', '#4F7A63'] : [accentLo, accent, accentHi],
    };
  }

  function playerThemeColors(design, basePalette, cover, pack, opts = {}) {
    if (pack !== 'classic') {
      if (pack === 'genshin') return { bgTop: '#F7F1E6', bgBottom: '#ECE2CF', haloA: '#3F9F9A', haloB: '#C9A24A', ink: '#4A3F33', muted: '#665B4C', accent: '#286E6A', accentHi: '#3F9F9A', onAccent: '#FFFDF7', dark: false };
      if (pack === 'zzz') return { bgTop: '#171710', bgBottom: '#0A0A07', haloA: '#F5E04A', haloB: '#FF5A36', ink: '#F4F2E6', muted: '#A9A58F', accent: '#F5E04A', accentHi: '#FFF27A', onAccent: '#14140F', dark: true };
      if (pack === 'neon') return { bgTop: '#1B1030', bgBottom: '#05030C', haloA: '#9B5CFF', haloB: '#FF2F87', ink: '#F7F4FF', muted: '#B8B2CE', accent: '#F45BB6', accentHi: '#FF8ED0', onAccent: '#1A0F18', dark: true };
      if (pack === 'soft') return { bgTop: '#FBFAF7', bgBottom: '#F0EFE8', haloA: '#D7E5DB', haloB: '#F4E4D4', ink: '#3C4149', muted: '#6B717B', accent: '#4F7A63', accentHi: '#7FA88F', onAccent: '#FFFFFF', dark: false };
      if (pack === 'custom') {
        return { bgTop: opts.customBgTop || '#162231', bgBottom: '#090E15', haloA: cover.tint, haloB: cover.glow, ink: '#F8F4EE', muted: '#C2C6CE', accent: basePalette.accent, accentHi: basePalette.accentHi, onAccent: basePalette.onAccent, dark: true };
      }
    }
    const bgTop = mix(cover.base, '#000000', 0.58), bgBottom = mix(cover.deep, '#000000', 0.82);
    return { bgTop, bgBottom, haloA: cover.tint, haloB: cover.glow, ink: '#F8F3EA', muted: 'rgba(248,243,234,.66)', accent: basePalette.accent, accentHi: basePalette.accentHi, onAccent: basePalette.onAccent, dark: true };
  }

  function applyThemeVars(el, opts) {
    const { design, platform, pack, mode, accentId, lang, fontScale = 1, customWallpaper, wallpaperScrim = 0.42 } = opts;
    const pal = design === 'r1' ? r1Palette(pack, mode, accentId, platform, opts) : (platform === 'pc' ? pcPalette(pack, mode, accentId, opts) : androidScheme(mode, accentId, pack, opts));
    const set = (k, v) => el.style.setProperty(k, v);
    if (design === 'baseline' && platform === 'android') {
      const s = pal;
      set('--bg', s.background); set('--bg-alt', s.background); set('--sidebar', s.surface); set('--surface', s.surface);
      set('--surface-hi', s.surfaceVariant); set('--surface-low', s.surfaceContainerLow || s.surface); set('--surface-container', s.surfaceContainer);
      set('--surface-high', s.surfaceContainerHighest); set('--surface-highest', s.surfaceContainerHighest);
      set('--border', s.outline); set('--border-strong', s.outline); set('--text', s.onSurface); set('--muted', s.onSurfaceVariant);
      set('--faint', s.onSurfaceVariant); set('--accent', s.primary); set('--accent-hi', mix(s.primary, '#FFFFFF', 0.28));
      set('--accent-lo', mix(s.primary, '#000000', 0.2)); set('--on-accent', s.onPrimary); set('--secondary', s.secondary);
      set('--accent-soft', rgba(s.primary, 0.12)); set('--accent-dim', rgba(s.primary, 0.08));
      set('--good', '#8ECDB4'); set('--warn', '#D9AE66'); set('--danger', s.error); set('--radius-s', '8px'); set('--radius-m', '12px'); set('--radius-l', '22px');
      set('--radius-cover', '12px'); set('--radius-card', '16px'); set('--radius-panel', '16px');
      set('--font-display', 'Roboto, "Noto Sans CJK SC", "Microsoft YaHei", system-ui, sans-serif');
      el.dataset.surfaceTone = s.dark ? 'dark' : 'light';
      el._m3 = s;
      el._pal = s;
    } else {
      set('--bg', pal.bg); set('--bg-alt', pal.bgAlt); set('--sidebar', pal.sidebar || pal.surface); set('--surface', pal.surface);
      set('--surface-hi', pal.surfaceHi); set('--surface-low', pal.surfaceLow || pal.bgAlt);
      set('--surface-container', pal.surfaceContainer || pal.surface); set('--surface-high', pal.surfaceHi); set('--surface-highest', pal.surfaceHighest || pal.surfaceHi);
      set('--border', pal.border); set('--border-strong', pal.borderStrong); set('--text', pal.text); set('--muted', pal.muted); set('--faint', pal.faint || pal.muted);
      set('--accent', pal.accent); set('--accent-hi', pal.accentHi); set('--accent-lo', pal.accentLo); set('--on-accent', pal.onAccent);
      set('--secondary', pal.secondary || pal.accent); set('--accent-soft', pal.accentSoft); set('--accent-dim', pal.accentDim);
      set('--primary-container', pal.primaryContainer || pal.accentSoft); set('--on-primary-container', pal.onPrimaryContainer || pal.accent);
      set('--good', pal.good); set('--warn', pal.warn); set('--danger', pal.danger);
      set('--radius-s', (pal.radiusS != null ? pal.radiusS : 6) + 'px');
      set('--radius-m', (pal.radiusM != null ? pal.radiusM : 10) + 'px');
      set('--radius-l', (pal.radiusL != null ? pal.radiusL : 14) + 'px');
      set('--radius-cover', (pal.radiusCover != null ? pal.radiusCover : pal.radiusL || 14) + 'px');
      set('--radius-card', (pal.radiusCard != null ? pal.radiusCard : pal.radiusM || 12) + 'px');
      set('--radius-panel', (pal.radiusPanel != null ? pal.radiusPanel : pal.radiusL || 16) + 'px');
      const bodyFont = platform === 'android'
        ? 'Roboto, "Noto Sans CJK SC", "Microsoft YaHei", system-ui, sans-serif'
        : '"Segoe UI", "DengXian", "Microsoft YaHei", system-ui, sans-serif';
      set('--font-body', bodyFont);
      set('--font-display', pal.fontDisplay === 'serif' ? 'Georgia, "Times New Roman", "SimSun", serif' : (platform === 'android' ? bodyFont : '"Segoe UI Semibold", "Segoe UI", "DengXian", "Microsoft YaHei", sans-serif'));
      set('--font-mono', 'Consolas, "Cascadia Mono", "Roboto Mono", monospace');
      set('--font-scale', fontScale);
      set('--item-gap', (pal.itemGap || 8) + 'px');
      set('--content-pad', (pal.contentPad || 24) + 'px');
      el.dataset.surfaceTone = pal.dark ? 'dark' : 'light';
      el._pal = pal;
    }
    // M3 aliases for shared widgets.
    const cs = getComputedStyle(el);
    set('--m3-primary', cs.getPropertyValue('--accent').trim());
    set('--m3-on-primary', cs.getPropertyValue('--on-accent').trim());
    set('--m3-background', cs.getPropertyValue('--bg').trim());
    set('--m3-on-background', cs.getPropertyValue('--text').trim());
    set('--m3-surface', cs.getPropertyValue('--surface').trim());
    set('--m3-on-surface', cs.getPropertyValue('--text').trim());
    set('--m3-surface-variant', cs.getPropertyValue('--surface-hi').trim());
    set('--m3-on-surface-variant', cs.getPropertyValue('--muted').trim());
    set('--m3-outline', cs.getPropertyValue('--border').trim());
    set('--m3-surface-container', cs.getPropertyValue('--surface-container').trim());
    set('--m3-surface-container-high', cs.getPropertyValue('--surface-high').trim());
    set('--m3-surface-container-highest', cs.getPropertyValue('--surface-highest').trim());
    set('--m3-error', cs.getPropertyValue('--danger').trim());
    set('--wallpaper-scrim', wallpaperScrim);
    el.dataset.design = design;
    el.dataset.platform = platform;
    el.dataset.pack = pack;
    el.dataset.ornament = design === 'r1' ? (pal.ornament || 'none') : pack;
    el.dataset.lang = lang;
    if (customWallpaper && pack === 'custom') el.style.setProperty('--custom-wallpaper-url', `url("${customWallpaper}")`);
    else el.style.removeProperty('--custom-wallpaper-url');
    return el._pal;
  }

  // ---- Pure local Quark link decoder (port of base/app/src/quark_link.rs; zero network) ----
  function decodeBase64Text(input) {
    const s = String(input || '').replace(/\s+/g, '');
    let out = [], acc = 0, bits = 0, padding = 0;
    const val = (c) => {
      const k = c.charCodeAt(0);
      if (k >= 65 && k <= 90) return k - 65;
      if (k >= 97 && k <= 122) return k - 97 + 26;
      if (k >= 48 && k <= 57) return k - 48 + 52;
      if (c === '+' || c === '-') return 62;
      if (c === '/' || c === '_') return 63;
      return -1;
    };
    for (const ch of s) {
      if (ch === '=') { padding++; continue; }
      if (padding > 0) return null;
      const v = val(ch);
      if (v < 0) return null;
      acc = ((acc << 6) | v) >>> 0;
      bits += 6;
      if (bits >= 8) {
        bits -= 8;
        out.push((acc >> bits) & 0xff);
      }
    }
    if (!out.length) return null;
    try {
      const bytes = new Uint8Array(out);
      const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
      return text;
    } catch (e) { return null; }
  }
  function extractQuarkUrl(text) {
    for (const scheme of ['https://pan.quark.cn/s/', 'http://pan.quark.cn/s/']) {
      const pos = text.indexOf(scheme);
      if (pos >= 0) {
        const after = text.slice(pos + scheme.length);
        let id = '';
        for (const ch of after) { if (/[A-Za-z0-9]/.test(ch)) id += ch; else break; }
        if (id) return `https://pan.quark.cn/s/${id}`;
      }
    }
    return null;
  }
  function extractQuarkPwd(text) {
    const p1 = text.indexOf('pwd=');
    if (p1 >= 0) {
      let code = '';
      for (const ch of text.slice(p1 + 4)) { if (/[A-Za-z0-9]/.test(ch)) code += ch; else break; }
      if (code) return code;
    }
    const p2 = text.indexOf('提取码');
    if (p2 >= 0) {
      let tail = text.slice(p2 + 3).replace(/^[\s:：]+/, '');
      let code = '';
      for (const ch of tail) { if (/[A-Za-z0-9]/.test(ch)) code += ch; else break; }
      if (code.length >= 3) return code;
    }
    return null;
  }
  function isQuarkDetailPage(text) {
    for (const marker of ['gequbao.com/music/', '/music/']) {
      const pos = text.indexOf(marker);
      if (pos >= 0) {
        const tail = text.slice(pos + marker.length);
        if (tail.length && /[0-9]/.test(tail[0])) return true;
      }
    }
    return false;
  }
  function quarkSearchUrl(keyword) {
    const enc = encodeURIComponent(String(keyword || '').trim()).replace(/[!'()*]/g, (c) => '%' + c.charCodeAt(0).toString(16).toUpperCase());
    return `https://www.gequbao.com/search-fallback?keyword=${enc}`;
  }
  function parseQuarkInput(input) {
    const trimmed = String(input || '').trim();
    if (!trimmed) return { kind: 'unrecognized' };
    const dpPos = trimmed.indexOf('/dp/');
    if (dpPos >= 0) {
      let token = '';
      for (const ch of trimmed.slice(dpPos + 4)) { if (/[A-Za-z0-9+/=_-]/.test(ch)) token += ch; else break; }
      const decoded = decodeBase64Text(token);
      if (decoded) {
        const url = extractQuarkUrl(decoded);
        if (url) return { kind: 'found', info: { url, pwd: extractQuarkPwd(decoded) }, decoded };
      }
    }
    const direct = extractQuarkUrl(trimmed);
    if (direct) return { kind: 'found', info: { url: direct, pwd: extractQuarkPwd(trimmed) } };
    if (isQuarkDetailPage(trimmed)) return { kind: 'detail' };
    return { kind: 'unrecognized' };
  }

  const THEME_PACKS = [
    { id: 'classic', zh: 'Lilt 原味', en: 'Classic', fixed: null },
    { id: 'genshin', zh: '提瓦特', en: 'Teyvat', fixed: false },
    { id: 'zzz', zh: '新艾利都', en: 'New Eridu', fixed: true },
    { id: 'neon', zh: '霓虹 · NEON', en: 'Neon', fixed: true },
    { id: 'soft', zh: '简约 · 轻松', en: 'Soft', fixed: false },
    { id: 'custom', zh: '自定义 · 我的壁纸', en: 'My Wallpaper', fixed: true },
  ];
  const packLabel = (id, lang) => { const p = THEME_PACKS.find((x) => x.id === id) || THEME_PACKS[0]; return lang === 'zh' ? p.zh : p.en; };

  window.LiltData = {
    THEME_PACKS, packLabel,
    parseQuarkInput, quarkSearchUrl, decodeBase64Text,
    FAV_RED, esc, clamp, hexRgb, rgbHex, mix, rgba, lum, contrast, onAccent, ensureContrast, fnv1a, hsvHex,
    coverPalette, initials, javaHash, fmtDur, fmtTotal, listenStatsForDays, tracksLabel, songsLabel, albumsLabel, whenLabel, dateShort, dateTimeShort,
    parseLyrics, lyricsPosition, activeLyricIndex, lyricProgress, splitTranslation, floatingLyricWindow,
    SORT_MODES, sortLabel, defaultDesc, sortTracks, sortInitialFor, indexChar, sortHasIndex, searchLibrary, cmpText,
    MODES, modeMeta, EQ_FREQS, EQ_PRESETS, EQ_DEVICES, preampDb, suggestedHeadroom, eqCurveSVG,
    spectrumLevels, drawSpectrum, PC_ACCENTS, ANDROID_ACCENTS, R1_ACCENTS, R1_ACC_LIST, androidAccentHex,
    pcPalette, androidScheme, r1Palette, playerThemeColors, applyThemeVars,
    ART_PALETTES: [
      ['#5B4BC4', '#EAA574'], ['#2E6F63', '#9BC49A'], ['#8C4B5F', '#E6A0B4'], ['#365C8D', '#8FB7F0'], ['#6D4C8C', '#B4A4F4'],
    ],
  };
})();
