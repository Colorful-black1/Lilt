/* Lilt UI Lab — original inline SVG icon library (no external assets).
 * Two vocabularies:
 *  - line: PC desktop hairline/rounded stroke icons (matches icons.rs character)
 *  - m3: Android Material-like heavier rounded icons, filled glyphs for media/folder/heart
 */
(function () {
  'use strict';

  const L = (body, w = 1.75) =>
    `<g fill="none" stroke="currentColor" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round">${body}</g>`;
  const F = (body) => `<g fill="currentColor">${body}</g>`;

  const LINE = {
    home: L('<path d="M3 10.5 12 3l9 7.5"/><path d="M5.5 9v11h13V9"/><path d="M9.5 20v-6h5v6"/>'),
    search: L('<circle cx="10.8" cy="10.8" r="6.5"/><path d="m16 16 4.5 4.5"/>', 1.9),
    settings: L('<circle cx="12" cy="12" r="3.1"/><path d="M19.2 14.5a1.7 1.7 0 0 0 .34 1.88l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.7 1.7 0 0 0-1.88-.34 1.7 1.7 0 0 0-1.03 1.56V21a2 2 0 1 1-4 0v-.09A1.7 1.7 0 0 0 8.7 19.4a1.7 1.7 0 0 0-1.88.34l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.7 1.7 0 0 0 .34-1.88 1.7 1.7 0 0 0-1.56-1.03H2.5a2 2 0 1 1 0-4h.09A1.7 1.7 0 0 0 4.1 8.9a1.7 1.7 0 0 0-.34-1.88l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.7 1.7 0 0 0 1.88.34h.08A1.7 1.7 0 0 0 9.6 3V2.9a2 2 0 1 1 4 0V3a1.7 1.7 0 0 0 1.03 1.56 1.7 1.7 0 0 0 1.88-.34l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.7 1.7 0 0 0-.34 1.88v.08A1.7 1.7 0 0 0 20.6 10h.4a2 2 0 1 1 0 4h-.09a1.7 1.7 0 0 0-1.77.5Z" transform="scale(.88) translate(1.6 1.6)"/>'),
    folder: L('<path d="M3 7.2A2.2 2.2 0 0 1 5.2 5h4l2 2H19a2 2 0 0 1 2 2v8.8a2.2 2.2 0 0 1-2.2 2.2H5.2A2.2 2.2 0 0 1 3 17.8Z"/>'),
    folderOpen: L('<path d="M3 8V6.2A2.2 2.2 0 0 1 5.2 4h4l2 2h7.5A1.8 1.8 0 0 1 20.5 8H5.5"/><path d="m2.5 10 2.2 8.2a2 2 0 0 0 1.93 1.4h12.4a2 2 0 0 0 1.93-1.4l2.1-7.4A1.5 1.5 0 0 0 21.5 8.8H4.2A1.8 1.8 0 0 0 2.5 10Z"/>'),
    playlists: L('<path d="M4 6h16M4 11h11M4 16h9"/><path d="m17 13 4 3-4 3z" fill="currentColor" stroke="none"/>'),
    list: L('<path d="M8 6h12M8 12h12M8 18h12"/><circle cx="4" cy="6" r="1" fill="currentColor"/><circle cx="4" cy="12" r="1" fill="currentColor"/><circle cx="4" cy="18" r="1" fill="currentColor"/>'),
    listMusic: L('<path d="M4 6h11M4 11h9M4 16h7"/><path d="M17 18V8l4-1v10"/><circle cx="15.5" cy="18" r="1.7"/><circle cx="19.5" cy="17" r="1.7"/>'),
    music: L('<path d="M9 18V5.5l10-2V16"/><circle cx="6.5" cy="18" r="2.6"/><circle cx="16.5" cy="16" r="2.6"/>'),
    musicNote: L('<path d="M9 18V5.5l10-2V16"/><circle cx="6.5" cy="18" r="2.6"/><circle cx="16.5" cy="16" r="2.6"/>'),
    disc: L('<circle cx="12" cy="12" r="8.8"/><circle cx="12" cy="12" r="2.6"/>'),
    sparkle: L('<path d="m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8Z"/><path d="m19 16 .8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8Z"/>'),
    heart: L('<path d="M20.8 5.8a5.2 5.2 0 0 0-7.4 0L12 7.2l-1.4-1.4a5.2 5.2 0 0 0-7.4 7.4L12 22l8.8-8.8a5.2 5.2 0 0 0 0-7.4Z"/>'),
    gauge: L('<path d="M4.2 17a8.5 8.5 0 1 1 15.6 0"/><path d="m12 13 4.2-4.5"/><path d="M3 17h18"/>'),
    leaderboard: L('<path d="M5 20V10M12 20V4M19 20v-7"/><path d="M3 20h18"/>'),
    clock: L('<circle cx="12" cy="12" r="8.8"/><path d="M12 7v5l3.5 2"/>'),
    history: L('<path d="M4 12a8 8 0 1 0 2.3-5.7L4 8.7"/><path d="M4 4v4.7h4.7"/><path d="M12 7.5V12l3 1.8"/>'),
    bookmark: L('<path d="M6 4.5A1.5 1.5 0 0 1 7.5 3h9A1.5 1.5 0 0 1 18 4.5V21l-6-3.8L6 21Z"/>'),
    bookmarkAdd: L('<path d="M6 4.5A1.5 1.5 0 0 1 7.5 3h6A1.5 1.5 0 0 1 15 4.5V19l-4.5-2.8L6 19Z"/><path d="M18.5 8v6M15.5 11h6"/>'),
    queue: L('<path d="M4 6h12M4 11h10M4 16h8"/><circle cx="19" cy="16.5" r="2"/><path d="M19 15V9l3-.8"/>'),
    equalizer: L('<path d="M4 14v4M8 9v9M12 4v16M16 11v7M20 7v11"/>', 2),
    sliders: L('<path d="M4 6h8M16 6h4M4 12h3M11 12h9M4 18h10M18 18h2"/><circle cx="14" cy="6" r="2"/><circle cx="9" cy="12" r="2"/><circle cx="16" cy="18" r="2"/>'),
    link: L('<path d="M10 13.5a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1.2 1.2"/><path d="M14 10.5a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1.2-1.2"/>'),
    globe: L('<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/>'),
    chevronDown: L('<path d="m6 9 6 6 6-6"/>', 2),
    chevronUp: L('<path d="m6 15 6-6 6 6"/>', 2),
    chevronLeft: L('<path d="m15 6-6 6 6 6"/>', 2),
    chevronRight: L('<path d="m9 6 6 6-6 6"/>', 2),
    back: L('<path d="M19 12H5M11 6l-6 6 6 6"/>', 2),
    arrowUp: L('<path d="M12 19V5m-6 6 6-6 6 6"/>', 2),
    arrowDown: L('<path d="M12 5v14m-6-6 6 6 6-6"/>', 2),
    play: L('<path d="M7 4.5 20 12 7 19.5Z" fill="currentColor" stroke="none"/>'),
    pause: F('<rect x="6" y="5" width="4" height="14" rx="1"/><rect x="14" y="5" width="4" height="14" rx="1"/>'),
    prev: F('<rect x="4.5" y="5" width="2.4" height="14" rx="0.8"/><path d="M19.5 6.2v11.6a.8.8 0 0 1-1.22.68L10.4 13.4a.8.8 0 0 1 0-1.36l7.88-4.88a.8.8 0 0 1 1.22.04Z"/>'),
    next: F('<rect x="17.1" y="5" width="2.4" height="14" rx="0.8"/><path d="M4.5 6.2v11.6a.8.8 0 0 0 1.22.68l7.88-5.08a.8.8 0 0 0 0-1.36L5.72 5.52a.8.8 0 0 0-1.22.04Z"/>'),
    shuffle: L('<path d="M3 6.5h3.5c4.5 0 6 11 10.5 11h4M18 14.5l3 3-3 3"/><path d="M3 17.5h3.5c1.6 0 2.8-1.4 3.9-3M14 9.5c.9-1.7 1.8-3 3-3h4M18 3.5l3 3-3 3"/>'),
    repeat: L('<path d="M17 2.8 20 5.8l-3 3"/><path d="M4 10V8a2.2 2.2 0 0 1 2.2-2.2H20"/><path d="m7 21.2-3-3 3-3"/><path d="M20 14v2a2.2 2.2 0 0 1-2.2 2.2H4"/>'),
    repeatOne: L('<path d="M17 2.8 20 5.8l-3 3"/><path d="M4 10V8a2.2 2.2 0 0 1 2.2-2.2H20"/><path d="m7 21.2-3-3 3-3"/><path d="M20 14v2a2.2 2.2 0 0 1-2.2 2.2H4"/><path d="M12 9.5v5M10.6 10.7l1.4-1.2"/>'),
    playlistPlay: L('<path d="M3 6h11M3 11h11M3 16h7"/><path d="m16 12 5 3.5-5 3.5z" fill="currentColor" stroke="none"/>'),
    playlistAdd: L('<path d="M3 6h11M3 11h11M3 16h7"/><path d="M18 12v7M14.5 15.5h7"/>'),
    more: L('<circle cx="5" cy="12" r="1.2" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none"/><circle cx="19" cy="12" r="1.2" fill="currentColor" stroke="none"/>'),
    moreVert: F('<circle cx="12" cy="5.2" r="1.85"/><circle cx="12" cy="12" r="1.85"/><circle cx="12" cy="18.8" r="1.85"/>'),
    close: L('<path d="m6 6 12 12M18 6 6 18"/>', 1.9),
    check: L('<path d="m5 12.5 4.5 4.5L19 7.5"/>', 2.1),
    add: L('<path d="M12 5v14M5 12h14"/>', 2),
    minus: L('<path d="M5 12h14"/>', 2),
    sort: L('<path d="M4 7h16M4 12h11M4 17h6"/>'),
    checklist: L('<path d="m3 6 2 2 3-3M12 6h9M3 13l2 2 3-3M12 13h9M3 20l2 2 3-3M12 20h9"/>'),
    grid: L('<rect x="3.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.5"/>'),
    rows: L('<rect x="3" y="4" width="18" height="6" rx="1.5"/><rect x="3" y="14" width="18" height="6" rx="1.5"/>'),
    edit: L('<path d="M13.5 5.5 18.5 10.5M4 20l4.2-1 11-11a2.1 2.1 0 0 0-3-3l-11 11Z"/>'),
    trash: L('<path d="M4 7h16M9 7V4h6v3M6.5 7l.8 13h9.4l.8-13M10 11v5M14 11v5"/>'),
    locate: L('<circle cx="12" cy="12" r="6.8"/><circle cx="12" cy="12" r="2"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3"/>'),
    top: L('<path d="M5 4h14M12 20V8m-6 6 6-6 6 6"/>'),
    grip: F('<circle cx="8" cy="6" r="1.2"/><circle cx="16" cy="6" r="1.2"/><circle cx="8" cy="12" r="1.2"/><circle cx="16" cy="12" r="1.2"/><circle cx="8" cy="18" r="1.2"/><circle cx="16" cy="18" r="1.2"/>'),
    expand: L('<path d="M8 3H3v5M16 3h5v5M8 21H3v-5M16 21h5v-5"/>'),
    collapse: L('<path d="M3 8h5V3M21 8h-5V3M3 16h5v5M21 16h-5v5"/>'),
    miniPlayer: L('<rect x="3" y="4" width="18" height="16" rx="2.5"/><rect x="12.5" y="11.5" width="6" height="5" rx="1" fill="currentColor" stroke="none"/>'),
    volume: L('<path d="M4 9h4l5-4v14l-5-4H4Z"/><path d="M16 8.5a5 5 0 0 1 0 7M18.8 6a8.5 8.5 0 0 1 0 12"/>'),
    volumeMute: L('<path d="M4 9h4l5-4v14l-5-4H4Z"/><path d="m17 9 5 6m0-6-5 6"/>'),
    timer: L('<circle cx="12" cy="13.2" r="7.8"/><path d="M12 9v4.5l3 1.8M9.5 2.5h5M12 2.5v3M18.5 6l1.5-1.5"/>'),
    speed: L('<path d="M4.5 17a8.5 8.5 0 1 1 15 0"/><path d="m12 14 4.5-6"/><circle cx="12" cy="14" r="1.5"/>'),
    stopCircle: L('<circle cx="12" cy="12" r="9"/><rect x="9" y="9" width="6" height="6" rx="1" fill="currentColor" stroke="none"/>'),
    lock: L('<rect x="5" y="10" width="14" height="11" rx="2.2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/><circle cx="12" cy="15" r="1.2" fill="currentColor"/>'),
    unlock: L('<rect x="5" y="10" width="14" height="11" rx="2.2"/><path d="M8 10V7a4 4 0 0 1 7.5-2"/><circle cx="12" cy="15" r="1.2" fill="currentColor"/>'),
    desktopLyrics: L('<rect x="2.5" y="4" width="19" height="14" rx="2.2"/><path d="M6.5 10h5M6.5 13h8"/><path d="M16.5 11.5V9l3-.7v2.5"/><circle cx="15.6" cy="11.6" r=".9" fill="currentColor"/><circle cx="18.6" cy="10.9" r=".9" fill="currentColor"/>'),
    lyrics: L('<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3h11A2.5 2.5 0 0 1 20 5.5v9a2.5 2.5 0 0 1-2.5 2.5H10l-4.5 4v-4A2.5 2.5 0 0 1 3 14.5v-9Z"/><path d="M7 8h6M7 11.5h4"/>'),
    tag: L('<path d="M3.5 12.2V5A1.5 1.5 0 0 1 5 3.5h7.2l8 8-7.7 7.7Z"/><circle cx="7.7" cy="7.7" r="1.3"/>'),
    upload: L('<path d="M12 16V4m-5 5 5-5 5 5"/><path d="M4 15v4.5A1.5 1.5 0 0 0 5.5 21h13a1.5 1.5 0 0 0 1.5-1.5V15"/>'),
    download: L('<path d="M12 4v12m-5-5 5 5 5-5"/><path d="M4 15v4.5A1.5 1.5 0 0 0 5.5 21h13a1.5 1.5 0 0 0 1.5-1.5V15"/>'),
    openExternal: L('<path d="M14 4h6v6M20 4l-9 9"/><path d="M18 13v6a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 4 19V5.5A1.5 1.5 0 0 1 5.5 4h6"/>'),
    refresh: L('<path d="M20 11a8 8 0 0 0-13.8-5.5L4 8"/><path d="M4 3.5V8h4.5M4 13a8 8 0 0 0 13.8 5.5L20 16"/><path d="M20 20.5V16h-4.5"/>'),
    info: L('<circle cx="12" cy="12" r="9"/><path d="M12 11v5"/><circle cx="12" cy="7.8" r=".8" fill="currentColor"/>'),
    sun: L('<circle cx="12" cy="12" r="4"/><path d="M12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8"/>'),
    moon: L('<path d="M20 14.5A8.2 8.2 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5Z"/>'),
    palette: L('<path d="M12 3a9 9 0 0 0 0 18h1.5a2 2 0 0 0 0-4H12a1.5 1.5 0 0 1 0-3h4.5A4.5 4.5 0 0 0 21 9.5C21 5.9 17 3 12 3Z"/><circle cx="7.5" cy="10" r="1" fill="currentColor"/><circle cx="10" cy="6.8" r="1" fill="currentColor"/><circle cx="14.5" cy="6.8" r="1" fill="currentColor"/>'),
    backup: L('<path d="M12 3v10m-4-4 4 4 4-4"/><rect x="4" y="15" width="16" height="6" rx="2"/>'),
    warning: L('<path d="M10.3 4.3 2.4 19a1.5 1.5 0 0 0 1.3 2.2h16.6a1.5 1.5 0 0 0 1.3-2.2L13.7 4.3a2 2 0 0 0-3.4 0Z"/><path d="M12 9v4.5"/><circle cx="12" cy="17" r=".8" fill="currentColor"/>'),
    undo: L('<path d="M8 5 3 10l5 5"/><path d="M4 10h9a6 6 0 0 1 0 12h-2" transform="translate(0 -4)"/>'),
    swapVert: L('<path d="M8 4v16m-4-4 4 4 4-4M16 20V4m-4 4 4-4 4 4"/>'),
    save: L('<path d="M5 3h12l3 3v15H4V3Z"/><path d="M7 3v6h8V3M7 21v-7h10v7"/>'),
    restore: L('<path d="M4 10a8 8 0 1 1 1.5 7.5"/><path d="M4 4v6h6"/>'),
    fileText: L('<path d="M6 3h8l4 4v14H6Z"/><path d="M14 3v4h4M9 12h6M9 16h6"/>'),
    speaker: L('<rect x="5" y="3" width="14" height="18" rx="2.5"/><circle cx="12" cy="14.5" r="3.5"/><circle cx="12" cy="7.5" r="1.2"/>'),
    headphones: L('<path d="M4 14v-2a8 8 0 0 1 16 0v2"/><rect x="3" y="13" width="4" height="7" rx="1.5"/><rect x="17" y="13" width="4" height="7" rx="1.5"/>'),
    bluetooth: L('<path d="m7 7 10 10-5 4V3l5 4L7 17"/>'),
    pin: L('<path d="m9 4 6 0 1 6 3 3H5l3-3Z"/><path d="M12 13v8"/>'),
    menu: L('<path d="M4 6h16M4 12h16M4 18h16"/>'),
    library: L('<path d="M4 4h4v16H4zM10 4h4v16h-4z"/><path d="m16.5 4.5 3.5-1 4 15-3.5 1z"/>'),
  };

  // Material-like Android overrides (filled media/folder/playlist icons).
  const M3 = {
    home: L('<path d="m3.5 10.5 8.5-7 8.5 7V20h-5.5v-5.5h-6V20H3.5Z" fill="currentColor" stroke="none"/>'),
    search: L('<circle cx="10.8" cy="10.8" r="6.2"/><path d="m15.8 15.8 4.3 4.3"/>', 2.25),
    folder: F('<path d="M4.5 4h4.6a1.8 1.8 0 0 1 1.27.53L12.2 6.5H19.5A2.5 2.5 0 0 1 22 9v9.5a2.5 2.5 0 0 1-2.5 2.5h-15A2.5 2.5 0 0 1 2 18.5v-12A2.5 2.5 0 0 1 4.5 4Z"/>'),
    music: F('<path d="M20 2H10c-.55 0-1 .45-1 1v11.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V6h8v7.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V3c0-.55-.45-1-1-1z"/>'),
    musicNote: F('<path d="M12 3v10.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z"/>'),
    heart: L('<path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z" fill="currentColor" stroke="none"/>'),
    heartOutline: L('<path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z"/>', 1.85),
    queue: L('<path d="M3.5 6.5h10M3.5 11.5h10M3.5 16.5h6.5"/><circle cx="18.5" cy="16.5" r="3.2" fill="currentColor" stroke="none"/><path d="M18.5 15V9l4-.8v4.8"/>', 2.2),
    playlists: L('<path d="M4 6h12M4 11h12M4 16h8"/><path d="m17 11 5 4-5 4z" fill="currentColor" stroke="none"/>', 2.1),
    playlistPlay: L('<path d="M4 6h11M4 11h11M4 16h7"/><path d="m16 11 5 4-5 4z" fill="currentColor" stroke="none"/>', 2.1),
    settings: LINE.settings,
    list: L('<path d="M8.5 6.5h11M8.5 12h11M8.5 17.5h11"/><circle cx="4.5" cy="6.5" r="1.4" fill="currentColor"/><circle cx="4.5" cy="12" r="1.4" fill="currentColor"/><circle cx="4.5" cy="17.5" r="1.4" fill="currentColor"/>', 2.2),
    close: L('<path d="m6.5 6.5 11 11M17.5 6.5l-11 11"/>', 2.2),
    add: L('<path d="M12 5.5v13M5.5 12h13"/>', 2.2),
    sort: L('<path d="M4 7h16M4 12h11M4 17h6"/>', 2.2),
    back: L('<path d="M19 12H5M11.5 6 5 12l6.5 6"/>', 2.25),
    play: F('<path d="M8 6.8v10.4c0 .8.88 1.28 1.55.85l8-5.2a1 1 0 0 0 0-1.7l-8-5.2C8.88 5.52 8 6 8 6.8Z"/>'),
    pause: F('<rect x="6" y="5" width="4.2" height="14" rx="1.4"/><rect x="13.8" y="5" width="4.2" height="14" rx="1.4"/>'),
    prev: F('<rect x="4.8" y="5" width="2.6" height="14" rx="1"/><path d="M19 6.7v10.6c0 .68-.75 1.08-1.33.73l-7.5-5.3a.85.85 0 0 1 0-1.46l7.5-5.3c.58-.35 1.33.05 1.33.73Z"/>'),
    next: F('<rect x="16.6" y="5" width="2.6" height="14" rx="1"/><path d="M5 6.7v10.6c0 .68.75 1.08 1.33.73l7.5-5.3a.85.85 0 0 0 0-1.46l-7.5-5.3C5.75 5.55 5 5.95 5 6.7Z"/>'),
    repeatOne: L('<path d="M17 3 20 6l-3 3"/><path d="M4.5 10V8.2A2.2 2.2 0 0 1 6.7 6H20"/><path d="m7 21-3-3 3-3"/><path d="M19.5 14v1.8a2.2 2.2 0 0 1-2.2 2.2H4"/><path d="M12 9.5v5M10.6 10.7 12 9.5"/>', 1.9),
  };

  const ALIAS = {
    gear: 'settings', queueMusic: 'queue', libraryMusic: 'listMusic', disc3: 'disc',
    playlist: 'list', favorite: 'heart', bookmarkNote: 'bookmark', eq: 'equalizer',
    tune: 'sliders', slidersHorizontal: 'sliders', playCircle: 'play', addCircle: 'add',
    expandMore: 'chevronDown', expandLess: 'chevronUp', keyboardArrowRight: 'chevronRight',
    keyboardArrowLeft: 'chevronLeft', keyboardArrowDown: 'chevronDown', keyboardArrowUp: 'chevronUp',
    fileUpload: 'upload', fileDownload: 'download', fileOpen: 'fileText', fileCsv: 'fileText',
    openInBrowser: 'openExternal', browser: 'openExternal', language: 'globe',
    lockOpen: 'unlock', verticalAlignTop: 'top', myLocation: 'locate', target: 'locate',
    viewAgenda: 'rows', gridView: 'grid', speedMeter: 'speed', stop: 'stopCircle',
    infoOutline: 'info', checkBadge: 'check', saveAs: 'save', pinApp: 'pin', m3Settings: 'settings',
  };

  function icon(name, opts = {}) {
    const o = typeof opts === 'string' ? { cls: opts } : (opts || {});
    const key = ALIAS[name] || name;
    const style = o.style || (typeof document !== 'undefined' && document.body && document.body.dataset.platform === 'android' ? 'm3' : 'line');
    const filled = !!o.filled;
    let body;
    if (key === 'heart' && filled) {
      body = F('<path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78Z"/>');
    } else if (key === 'heartOutline') {
      body = (M3.heartOutline || LINE.heart);
    } else if (key === 'play' && filled) {
      body = M3.play;
    } else if (style === 'm3' && M3[key]) {
      body = M3[key];
    } else {
      body = LINE[key] || M3[key] || LINE.music;
    }
    const cls = ('ico ' + (o.cls || '')).trim();
    const label = o.label ? ` role="img" aria-label="${String(o.label).replace(/"/g, '&quot;')}"` : ' aria-hidden="true"';
    const st = o.px ? ` style="width:${o.px}px;height:${o.px}px;${o.color ? 'color:' + o.color + ';' : ''}"` : (o.color ? ` style="color:${o.color}"` : '');
    return `<svg class="${cls}"${st} viewBox="0 0 24 24" ${label} focusable="false">${body}</svg>`;
  }

  window.LiltIcons = { icon, LINE, M3 };
})();
