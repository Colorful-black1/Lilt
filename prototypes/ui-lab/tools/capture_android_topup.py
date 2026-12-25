"""Targeted top-up for Android reference screenshots (re-seeded cleanly, offline-safe)."""
import json
import os
import sqlite3
import time
import pathlib

import capture_android_reference as cap

FIX = cap.FIX
PKG = cap.PKG
ACT = cap.ACTIVITY
OUT = cap.OUT


def prefs_for(lang="zh", theme="dark", pack="classic", accent="ember", extra=None):
    return cap.base_prefs(lang=lang, theme=theme, pack=pack, accent=accent, **(extra or {}))


def R(lang="zh", theme="dark", pack="classic", accent="ember", extra=None, wait_loaded=True):
    cap.reset_app(prefs=prefs_for(lang, theme, pack, accent, extra), lang=lang, theme=theme, pack=pack, extra=extra, wait_loaded=wait_loaded)


def pull_db_fresh(dest: pathlib.Path):
    cap.force_stop()
    time.sleep(0.5)
    cap.checkpoint_and_pull_db(dest)


def push_db_safe(db_path: pathlib.Path):
    cap.force_stop()
    time.sleep(0.3)
    cap.push_db_from_local(db_path)
    time.sleep(0.3)


def seed_user_tables(cur: sqlite3.Cursor, m: dict):
    tables = ["playlists", "playlist_songs", "queues", "queue_songs", "song_state", "listen_daily", "history", "bookmarks", "search_history", "lyrics", "lyrics_fetch_state", "tag_overrides", "missing_songs", "removed_songs"]
    cur.execute("DELETE FROM folder_rules")
    for table in tables:
        cur.execute(f"DELETE FROM {table}")

    for t in m["tracks"]:
        mid = t.get("androidMediaId")
        if not mid:
            continue
        if not t.get("untaggedFallback"):
            cur.execute("INSERT OR REPLACE INTO tag_overrides (mediaId,title,artist,album,year,track,updatedAt) VALUES (?,?,?,?,?,?,?)",
                        (mid, t["title"], t["artist"], t["album"], int(t["year"]) if str(t["year"]).isdigit() else 0, int(t.get("track") or 0), cap.NOW_MS))
        cur.execute("INSERT OR REPLACE INTO song_state (mediaId,favorite,playCount,lastPlayedAt,favoriteAt) VALUES (?,?,?,?,?)",
                    (mid, 1 if t["favorite"] else 0, int(t["playCount"]), int(t["lastPlayed"] * 1000) if t["lastPlayed"] else 0, int(t["favoriteAt"] * 1000) if t["favoriteAt"] else 0))
        if t.get("lyrics"):
            src = t.get("lyricsSource", "local")
            if src not in ("local", "user", "lrclib"):
                src = "local"
            cur.execute("INSERT OR REPLACE INTO lyrics (mediaId,text,offsetMs,source,provider,fetchedAt,updatedAt) VALUES (?,?,?,?,?,?,?)",
                        (mid, t["lyrics"], int(t.get("lyricsOffsetMs") or 0), src, t.get("lyricsProvider", ""), 0, cap.NOW_MS))
        if t.get("fetchStatus") and t["fetchStatus"] != "idle" and not t.get("lyrics"):
            cur.execute("INSERT OR REPLACE INTO lyrics_fetch_state (mediaId,status,lastAttemptAt,nextRetryAt,candidateCount,candidates,error,autoDisabled) VALUES (?,?,?,?,?,?,?,0)",
                        (mid, t["fetchStatus"], cap.NOW_MS, cap.NOW_MS + 3600000, int(t.get("fetchCandidateCount") or 0), "[]", t.get("fetchError", "")))
        for b in t.get("bookmarks", []):
            cur.execute("INSERT INTO bookmarks (mediaId,positionMs,note,createdAt) VALUES (?,?,?,?)",
                        (mid, int(float(b["position"]) * 1000), b["note"], int(b["created"] * 1000)))

    for day, sec in m["listenDays"].items():
        cur.execute("INSERT OR REPLACE INTO listen_daily (day,seconds) VALUES (?,?)", (day, int(sec)))

    for p in m["playlists"]:
        cur.execute("INSERT INTO playlists (id,name,createdAt) VALUES (?,?,?)", (p["id"], p["name"], p["created"] * 1000))
        for pos, key in enumerate(p["songs"]):
            tr = next((x for x in m["tracks"] if x["pcKey"] == key), None)
            if tr and tr.get("androidMediaId"):
                cur.execute("INSERT OR REPLACE INTO playlist_songs (playlistId,mediaId,position) VALUES (?,?,?)", (p["id"], tr["androidMediaId"], pos))

    for q in m["queues"]:
        cur.execute("INSERT INTO queues (id,name,createdAt,lastIndex,lastPositionMs) VALUES (?,?,?,?,?)",
                    (q["id"], q["name"], q["updated"] * 1000, q["index"], int(q["position"] * 1000)))
        for pos, key in enumerate(q["songs"]):
            tr = next((x for x in m["tracks"] if x["pcKey"] == key), None)
            if tr and tr.get("androidMediaId"):
                cur.execute("INSERT OR REPLACE INTO queue_songs (queueId,mediaId,position) VALUES (?,?,?)", (q["id"], tr["androidMediaId"], pos))

    hist_tracks = [t for t in m["tracks"] if t.get("lastPlayed") and t.get("androidMediaId")]
    hist_tracks.sort(key=lambda x: x["lastPlayed"], reverse=True)
    for t in hist_tracks[:32]:
        cur.execute("INSERT INTO history (mediaId,playedAt) VALUES (?,?)", (t["androidMediaId"], int(t["lastPlayed"] * 1000)))
    for i, query in enumerate(m["recentSearches"][:12]):
        cur.execute("INSERT INTO search_history (query,searchedAt) VALUES (?,?)", (query, cap.NOW_MS - i * 60000))

    cur.execute("INSERT INTO removed_songs (folder,displayName,removedAt) VALUES (?,?,?)", ("Music/LiltRef/Removed", "removed-demo-01.mp3", cap.NOW_MS - 86400000))
    cur.execute("INSERT INTO removed_songs (folder,displayName,removedAt) VALUES (?,?,?)", ("Music/LiltRef/Removed", "removed-demo-02.mp3", cap.NOW_MS - 3600000))

    fake_id = 990001
    cur.execute("INSERT INTO missing_songs (mediaId,title,artist,album,folder,displayName,durationMs,lastSeen) VALUES (?,?,?,?,?,?,?,?)",
                (fake_id, "旧版现场录音（已移动）", "林岚", "夜航西飞", "Music/LiltRef/Old", "old-live-take.mp3", 231000, cap.NOW_MS - 3 * 86400000))
    cur.execute("INSERT OR REPLACE INTO song_state (mediaId,favorite,playCount,lastPlayedAt,favoriteAt) VALUES (?,?,?,?,?)", (fake_id, 1, 8, cap.NOW_MS - 86400000, cap.NOW_MS - 10 * 86400000))
    cur.execute("INSERT INTO playlist_songs (playlistId,mediaId,position) VALUES (?,?,?)", (101, fake_id, 99))
    cur.execute("INSERT INTO lyrics (mediaId,text,offsetMs,source,provider,fetchedAt,updatedAt) VALUES (?,?,?,?,?,?,?)", (fake_id, "[00:01.00]旧歌词", 0, "local", "", 0, cap.NOW_MS))
    cur.execute("INSERT INTO bookmarks (mediaId,positionMs,note,createdAt) VALUES (?,?,?,?)", (fake_id, 32000, "旧现场副歌", cap.NOW_MS - 86400000))


def reseed_all(m: dict) -> str:
    cap.shell("svc wifi enable", check=False)
    cap.shell("svc data enable", check=False)
    cap.shell("cmd statusbar collapse", check=False)
    cap.shell("wm size 1080x2400; wm density 420", check=False)
    cap.shell(f"appops set {PKG} SYSTEM_ALERT_WINDOW allow", check=False)
    cap.shell(f"pm grant {PKG} android.permission.READ_MEDIA_AUDIO", check=False)
    cap.shell(f"pm grant {PKG} android.permission.POST_NOTIFICATIONS", check=False)

    ls_out = cap.shell("ls /sdcard/Music/LiltRef 2>/dev/null | wc -l", check=False).strip()
    if ls_out.isdigit() and int(ls_out) < 3:
        cap.shell("mv /sdcard/LiltRef_hidden_tmp /sdcard/Music/LiltRef", check=False)
        ls_out = cap.shell("ls /sdcard/Music/LiltRef 2>/dev/null | wc -l").strip()
        if ls_out.isdigit() and int(ls_out) < 3 and os.path.exists(FIX / "music.tar"):
            cap.adb("push", str(FIX / "music.tar"), "/data/local/tmp/lilt_music.tar", timeout=300)
            cap.shell("mkdir -p /sdcard/Music/LiltRef && tar -xf /data/local/tmp/lilt_music.tar -C /sdcard/Music/LiltRef", timeout=180)
        for t in m["tracks"]:
            url_path = cap.urllib.parse.quote(t["relPath"])
            cap.shell(f"am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/Music/LiltRef/{url_path} >/dev/null", check=False, timeout=30)
        time.sleep(5.0)

    cap.force_stop()
    cap.shell(f"pm clear {PKG}", check=False)
    cap.shell(f"pm grant {PKG} android.permission.READ_MEDIA_AUDIO")
    cap.shell(f"pm grant {PKG} android.permission.POST_NOTIFICATIONS")
    cap.shell(f"appops set {PKG} SYSTEM_ALERT_WINDOW allow", check=False)
    cap.shell("am start -n " + ACT + " >/dev/null")
    time.sleep(8.0)
    cap.force_stop()
    time.sleep(0.5)

    db_local = FIX / "topup_seed.db"
    if db_local.exists():
        db_local.unlink()
    cap.shell(f"sqlite3 {cap.DB_REMOTE} 'PRAGMA wal_checkpoint(TRUNCATE);'", check=False)
    db_local.write_bytes(cap.adb("exec-out", "cat", cap.DB_REMOTE))
    conn = sqlite3.connect(str(db_local), timeout=30, isolation_level=None)
    conn.execute("PRAGMA busy_timeout=20000")
    rows = conn.execute("SELECT mediaId, albumId, displayName, folder FROM songs").fetchall()
    by_name = {}
    for mid, aid, dn, folder in rows:
        by_name.setdefault(dn, []).append((mid, aid, folder))
    matched = 0
    for t in m["tracks"]:
        cands = by_name.get(t["displayName"], [])
        if cands:
            pick = next((x for x in cands if "LiltRef" in x[2]), cands[0])
            t["androidMediaId"] = int(pick[0]); t["androidAlbumId"] = int(pick[1]); matched += 1
    print(f"[topup] matched {matched}/{len(m['tracks'])} songs", flush=True)
    if matched < 40:
        conn.close()
        raise RuntimeError(f"MediaStore mapping insufficient: {matched}")
    seed_user_tables(conn.cursor(), m)
    conn.close()
    push_db_safe(db_local)

    wp = FIX / "wallpaper.png"
    cap.adb("push", str(wp), "/sdcard/Pictures/lilt-ref-wallpaper.png", timeout=60)
    cap.shell(f"mkdir -p {cap.FILES_REMOTE}/themes")
    cap.shell(f"cat /sdcard/Pictures/lilt-ref-wallpaper.png > {cap.FILES_REMOTE}/themes/custom-wallpaper.png", check=False)
    uid = cap.shell(f"stat -c '%u' /data/data/{PKG}").strip()
    cap.shell(f"chown -R {uid}:{uid} {cap.FILES_REMOTE}/themes; chmod 771 {cap.FILES_REMOTE}/themes; chmod 660 {cap.FILES_REMOTE}/themes/custom-wallpaper.png; chown {uid}:{uid} {cap.DB_REMOTE}* 2>/dev/null")
    wp_internal = f"{cap.FILES_REMOTE}/themes/custom-wallpaper.png"

    q201 = next(q for q in m["queues"] if q["id"] == 201)
    q_media_ids = [next(x for x in m["tracks"] if x["pcKey"] == key)["androidMediaId"] for key in q201["songs"]]
    cur_t = next(t for t in m["tracks"] if t["id"] == m.get("currentTrackId", "t11"))
    cur_idx = next((i for i, key in enumerate(q201["songs"]) if key == cur_t["pcKey"]), 0)
    cap.SESSION = {"queueMediaIds": q_media_ids, "index": cur_idx, "positionMs": 23400}
    (FIX / "manifest.json").write_text(json.dumps(m, ensure_ascii=False, indent=2), encoding="utf-8")
    return wp_internal


def open_player_clean(extra=None):
    R(extra=extra)
    w, h = cap.screen_size()
    cap.tap_xy(240, h - 130)
    time.sleep(2.0)
    cap.ensure_app_foreground()


def open_lyrics_viewer_from_player():
    cap.tap_desc("更多", nth=0, timeout=2)
    time.sleep(0.5)
    cands = [n for n in cap.find_candidates(text="歌词", exact=True) if n["cy"] > 220]
    if cands:
        cap.tap_xy(cands[0]["cx"], cands[0]["cy"])
        time.sleep(1.8)
        return True
    return False


def open_home_quick(label_zh, label_en=None):
    labels = [label_zh] + ([label_en] if label_en else [])
    for txt in labels:
        nodes = cap.find_candidates(text=txt, exact=True, min_y=280, max_y=1100)
        if nodes:
            n = min(nodes, key=lambda x: abs(x["cy"] - 790))
            cap.tap_xy(n["cx"], n["cy"]); time.sleep(1.1)
            return True
    return False


def settings_open_cat(cat):
    cap.tap_desc("设置", nth=0, timeout=2)
    time.sleep(0.9)
    c = cap.find_candidates(text=cat, exact=True, min_y=330, max_y=1800)
    if c:
        cap.tap_xy(c[0]["cx"], c[0]["cy"]); time.sleep(1.0)
        return True
    return False


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    m = json.loads((FIX / "manifest.json").read_text(encoding="utf-8"))
    wp_internal = reseed_all(m)
    log = []

    def step(label, fn):
        try:
            print(f"[topup-step] {label}", flush=True)
            fn()
            log.append({"step": label, "ok": True})
        except Exception as e:
            print(f"[topup-err] {label}: {e}", flush=True)
            log.append({"step": label, "ok": False, "error": str(e)})
        finally:
            cap.shell("svc wifi enable", check=False)
            cap.shell("svc data enable", check=False)
            cap.shell("wm size 1080x2400; wm density 420", check=False)
            cap.ensure_app_foreground()

    def s_folders():
        R()
        if open_home_quick("文件夹", "Folders"):
            cap.screenshot("32-folders-section-root")
            for target in ("华语", "夜航西飞", "Aurora Drift"):
                if cap.tap_text(target, exact=True, timeout=1.5):
                    time.sleep(0.8)
                    cap.screenshot("33-folders-nested")
                    if cap.tap_text("夜航西飞", exact=True, timeout=1.2):
                        time.sleep(0.8)
                        cap.screenshot("34-folders-album-tracks")
                    break
    step("folders", s_folders)

    def s_playlist_modes():
        R()
        open_home_quick("歌单", "Playlists")
        # Tap first playlist title text directly (avoid fixed y hitting Import chip).
        if not cap.tap_text("夜里循环", exact=False, timeout=2):
            cap.tap_xy(420, 620); time.sleep(1.0)
        time.sleep(0.8)
        cap.screenshot("28-playlist-detail-zh")
        if cap.tap_desc("多选歌曲", max_y=330, timeout=2):
            cap.tap_xy(300, 700); cap.tap_xy(300, 840)
            time.sleep(0.5)
            cap.screenshot("30-playlist-selecting-zh")
            if cap.tap_desc("移除所选", max_y=330, timeout=1.5):
                time.sleep(0.8)
                cap.screenshot("30b-playlist-remove-undo-snackbar.png")
                cap.tap_text("撤销", exact=True, timeout=1.5) or cap.tap_text("Undo", exact=True, timeout=0.8)

        # Re-seed cleanly for reorder/add-songs states.
        R()
        open_home_quick("歌单", "Playlists")
        cap.tap_text("夜里循环", exact=False, timeout=2); time.sleep(0.8)
        if cap.tap_desc("调整顺序", max_y=330, timeout=2):
            time.sleep(0.5)
            cap.screenshot("31-playlist-reordering-zh")
            cap.tap_text("完成", exact=True, max_y=330, timeout=1.2)

        R()
        open_home_quick("歌单", "Playlists")
        cap.tap_text("夜里循环", exact=False, timeout=2); time.sleep(0.8)
        if cap.tap_desc("添加歌曲", max_y=330, timeout=2):
            time.sleep(0.8)
            cap.screenshot("31b-add-songs-alertdialog-zh.png")
            cap.back()
        if cap.tap_desc("更多", max_y=330, timeout=1.5):
            if cap.tap_text("重命名", exact=True, timeout=1.5):
                time.sleep(0.6)
                cap.screenshot("31c-rename-playlist-dialog-zh.png")
                cap.back()
    step("playlist modes", s_playlist_modes)

    def s_artist():
        R()
        open_home_quick("曲库", "Library")
        cap.tap_chip("艺术家")
        time.sleep(0.8)
        cap.screenshot("19-library-artists")
        cap.tap_xy(420, 480); time.sleep(1.2)
        cap.screenshot("38-artist-detail-zh")
    step("artist detail", s_artist)

    def s_settings():
        for cat, fname in [("通用", "47-settings-general-zh"), ("曲库", "48-settings-library-zh"), ("播放", "49-settings-playback-zh"), ("歌词", "50-settings-lyrics-zh"), ("数据", "51-settings-data-zh")]:
            R()
            settings_open_cat(cat)
            cap.screenshot(fname)

        R()
        cap.tap_desc("设置", nth=0, timeout=2); time.sleep(0.8)
        c = cap.find_candidates(text="关于", exact=True, min_y=330, max_y=1800)
        if c:
            cap.tap_xy(c[0]["cx"], c[0]["cy"]); time.sleep(1.0)
            cap.screenshot("52-settings-about-zh")

        R()
        settings_open_cat("播放")
        for _ in range(4):
            if cap.tap_text("均衡器", exact=True, timeout=0.8):
                break
            cap.swipe(540, 1650, 540, 750, 380); time.sleep(0.4)
        time.sleep(1.0)
        cap.screenshot("53-equalizer-zh")

        # Folder rules with one exclude rule.
        fr = FIX / "topup_rules.db"
        pull_db_fresh(fr)
        conn = sqlite3.connect(str(fr), timeout=30, isolation_level=None)
        row = conn.execute("SELECT folder FROM songs WHERE folder LIKE '%Backups%' LIMIT 1").fetchone()
        if row:
            conn.execute("INSERT OR REPLACE INTO folder_rules (path,kind) VALUES (?, 'exclude')", (row[0],))
        conn.close()
        push_db_safe(fr)
        R(wait_loaded=False)
        settings_open_cat("曲库")
        cap.tap_text("文件夹规则", exact=True, timeout=3); time.sleep(1.0)
        cap.screenshot("54-folder-rules-zh")

        # Clear rules and restore full library.
        pull_db_fresh(fr)
        conn = sqlite3.connect(str(fr), timeout=30, isolation_level=None)
        conn.execute("DELETE FROM folder_rules")
        conn.close()
        push_db_safe(fr)

        R()
        settings_open_cat("曲库")
        if cap.tap_text("失效文件", exact=True, timeout=3):
            time.sleep(1.2)
            cap.screenshot("55-missing-files-zh")
            if cap.tap_text("重新关联…", exact=True, timeout=1.5) or cap.tap_text("重新关联", exact=False, timeout=1):
                time.sleep(1.0)
                cap.screenshot("56-missing-relink-dialog")

        R()
        settings_open_cat("曲库")
        if cap.tap_text("重复歌曲", exact=True, timeout=3):
            time.sleep(1.0)
            cap.screenshot("57-duplicates-zh")

        R()
        if open_home_quick("曲库", "Library"):
            cap.tap_desc("更多", nth=0, timeout=2); time.sleep(0.5)
            cap.screenshot("58-song-row-menu-zh")
            cap.tap_text("编辑标签", exact=True, timeout=2); time.sleep(1.2)
            cap.screenshot("59-tag-editor-zh")

        R()
        if open_home_quick("曲库", "Library"):
            cap.tap_desc("更多", nth=0, timeout=2); time.sleep(0.4)
            cap.tap_text("删除", exact=True, min_y=200, timeout=2); time.sleep(0.8)
            cap.screenshot("60-delete-song-dialog-zh")
            cap.tap_text("同时删除本地文件", exact=True, timeout=2); time.sleep(0.5)
            cap.screenshot("61-delete-song-dialog-file-checked-zh")
    step("settings + tools", s_settings)

    def s_lyrics():
        open_player_clean()
        if not cap.find_candidates(text="正在播放", exact=True):
            w, h = cap.screen_size()
            cap.tap_xy(220, h - 140); time.sleep(1.8)
        cap.screenshot("62-player-screen-zh")

        ok = open_lyrics_viewer_from_player()
        if not ok or not cap.find_candidates(desc="编辑歌词", max_y=350):
            open_player_clean()
            cap.tap_xy(360, 1335); time.sleep(2.0)
        time.sleep(0.8)
        cap.screenshot("69-fullscreen-lyrics-viewer-zh")

        cap.shell("svc wifi disable", check=False); cap.shell("svc data disable", check=False)
        if cap.tap_desc("歌词版本", max_y=350, timeout=2.5):
            time.sleep(4.5)
            cap.screenshot("72-lyrics-search-dialog-offline-zh")
            cap.back()
            time.sleep(0.8)
        cap.shell("svc wifi enable", check=False); cap.shell("svc data enable", check=False)
        time.sleep(0.8)

        if cap.find_candidates(desc="编辑歌词", max_y=350):
            cap.tap_desc("编辑歌词", max_y=350, timeout=2)
        else:
            open_lyrics_viewer_from_player()
            time.sleep(1.0)
            cap.tap_desc("编辑歌词", max_y=350, timeout=2)
        time.sleep(1.5)
        cap.screenshot("70-lyrics-editor-zh")
        cap.swipe(540, 1600, 540, 650, 420); time.sleep(0.7)
        cap.screenshot("70b-lyrics-editor-offset-preview-zh")
    step("lyrics viewer/editor/search", s_lyrics)

    def s_lyrics_states():
        st_db = FIX / "topup_lyr_states.db"
        if st_db.exists():
            st_db.unlink()
        pull_db_fresh(st_db)
        empty_tracks = [t for t in m["tracks"] if not t.get("lyrics")][:3]
        while len(empty_tracks) < 3:
            empty_tracks.append(m["tracks"][len(empty_tracks) + 3])
        cases = [
            ("not_found", "73a-lyrics-not-found-zh", "", 0),
            ("instrumental", "73b-lyrics-instrumental-zh", "", 0),
            ("error", "73c-lyrics-fetch-error-zh", "Network is unreachable (offline state seed)", 0),
        ]
        cap.shell("svc wifi disable", check=False); cap.shell("svc data disable", check=False)
        saved_session = cap.SESSION
        for (code, name, err, cnt), tr in zip(cases, empty_tracks):
            mid = tr["androidMediaId"]
            # Fresh sqlite connect per write; closed before push.
            sc = sqlite3.connect(str(st_db), timeout=30, isolation_level=None)
            sc.execute("DELETE FROM lyrics WHERE mediaId=?", (mid,))
            sc.execute("DELETE FROM lyrics_fetch_state WHERE mediaId=?", (mid,))
            sc.execute("INSERT INTO lyrics_fetch_state (mediaId,status,lastAttemptAt,nextRetryAt,candidateCount,candidates,error,autoDisabled) VALUES (?,?,?,?,?,?,?,1)",
                       (mid, code, cap.NOW_MS, cap.NOW_MS + 3600000, cnt, "[]", err))
            sc.close()
            push_db_safe(st_db)
            cap.SESSION = {"queueMediaIds": [mid], "index": 0, "positionMs": 12000}
            R(extra={"online_lyrics": True, "floating_lyrics": False}, wait_loaded=False)
            time.sleep(2.0)
            w, h = cap.screen_size()
            cap.tap_xy(240, h - 130); time.sleep(2.0)
            open_lyrics_viewer_from_player()
            time.sleep(1.0)
            cap.screenshot(name)
        cap.SESSION = saved_session
        pull_db_fresh(st_db)
        sc = sqlite3.connect(str(st_db), timeout=30, isolation_level=None)
        seed_user_tables(sc.cursor(), m)
        sc.close()
        push_db_safe(st_db)
    step("lyrics empty states", s_lyrics_states)

    def s_themes():
        presets = [
            ("73-home-en-dark", "en", "dark", "classic", "ember", None),
            ("74-library-en-light", "en", "light", "classic", "ember", "Library"),
            ("75-songs-en-black", "en", "black", "classic", "sage", "Library"),
            ("76-genshin-home", "zh", "light", "genshin", "ember", None),
            ("77-zzz-songs", "zh", "dark", "zzz", "ember", "曲库"),
            ("78-neon-player", "zh", "dark", "neon", "ember", "PLAYER"),
            ("79-soft-home", "zh", "light", "soft", "sage", None),
            ("80-custom-wallpaper-home", "zh", "dark", "custom", "ember", None),
            ("73d-classic-light-player", "zh", "light", "classic", "ember", "PLAYER"),
            ("73e-classic-light-settings", "zh", "light", "classic", "ember", "SETTINGS"),
        ]
        for name, lang, theme, pack, accent, dest in presets:
            extra = {"custom_theme_image": wp_internal} if pack == "custom" else {}
            R(lang=lang, theme=theme, pack=pack, accent=accent, extra=extra)
            if dest and dest not in ("PLAYER", "SETTINGS"):
                open_home_quick(dest, "Library")
            elif dest == "PLAYER":
                w, h = cap.screen_size()
                cap.tap_xy(240, h - 130); time.sleep(1.5)
            elif dest == "SETTINGS":
                cap.tap_desc("设置", nth=0, timeout=2)
                time.sleep(1.0)
            cap.screenshot(name)
        cap.shell("wm size 1080x1920; wm density 480")
        time.sleep(2.0)
        R()
        cap.screenshot("81-compact-360x640-home")
        w, h = cap.screen_size()
        cap.tap_xy(220, h - 130); time.sleep(1.6)
        cap.screenshot("82-compact-360x640-player")
    step("themes & compact", s_themes)

    def s_lock_and_float():
        cap.shell("wm size 1080x2400; wm density 420", check=False)
        time.sleep(1.5)
        # Start playback once via mini play icon on Home so PlaybackService foreground notification runs.
        R()
        w, h = cap.screen_size()
        # Mini play button is at ~82% width on mini row.
        if not cap.tap_desc("播放或暂停", timeout=2):
            cap.tap_xy(int(w * 0.82), h - 130)
        time.sleep(2.0)
        cap.home(); time.sleep(1.2)
        cap.shell("cmd statusbar collapse", check=False)

        cap.adb("shell", "am", "start", "-W", "-n", f"{PKG}/.LockScreenActivity",
                "--ez", "dev.lilt.player.extra.PREVIEW", "true", "-f", "0x10000000")
        time.sleep(3.0)
        print("[topup] lock resumed:", cap.shell("dumpsys activity activities | grep topResumedActivity", check=False).strip(), flush=True)
        cap.screenshot("85-lock-screen-player-preview", allow_external=True)
        cap.adb("shell", "input", "swipe", str(w // 2), str(int(h * 0.62)), str(w // 2), str(int(h * 0.35)), "420")
        time.sleep(2.0)
        cap.screenshot("86-after-lock-screen-swipe", allow_external=True)

        # Floating lyrics via Settings toggle (reliable StateFlow + refresh while foreground), then HOME + root start-service refresh.
        R(extra={"floating_lyrics": False})
        settings_open_cat("歌词")
        # Scroll to 悬浮歌词 card and tap switch next to 在其他应用上层显示
        switched = False
        for _ in range(7):
            lbls = cap.find_candidates(text="在其他应用上层显示", exact=True)
            if lbls:
                ly = lbls[0]["cy"]
                all_n = cap.dump_nodes()
                sw = [n for n in all_n if n.get("class") == "android.widget.Switch" and abs(n["cy"] - ly) < 80]
                if sw:
                    cap.tap_xy(sw[0]["cx"], sw[0]["cy"]); time.sleep(1.2)
                    switched = True
                break
            cap.swipe(540, 1650, 540, 850, 360); time.sleep(0.4)
        print("[topup] floating switch toggled:", switched, flush=True)
        cap.home(); time.sleep(1.5)
        cap.shell("cmd statusbar collapse", check=False)
        cap.shell(f"am start-service -n {PKG}/.playback.PlaybackService -a dev.lilt.player.FLOATING_REFRESH", check=False)
        time.sleep(2.5)
        cap.screenshot("87-floating-lyrics-unlocked-over-launcher", allow_external=True)

        # Turn on lock position via service SharedPreferences write + root refresh? Use app foreground then locked switch.
        cap.shell(f"am start -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n {ACT} >/dev/null")
        time.sleep(2.0)
        cap.tap_desc("设置", nth=0, timeout=2.5); time.sleep(0.8)
        c = cap.find_candidates(text="歌词", exact=True, min_y=330, max_y=1800)
        if c:
            cap.tap_xy(c[0]["cx"], c[0]["cy"]); time.sleep(1.0)
            for _ in range(7):
                lbls = cap.find_candidates(text="锁定位置与控件", exact=True)
                if lbls:
                    ly = lbls[0]["cy"]
                    all_n = cap.dump_nodes()
                    sw = [n for n in all_n if n.get("class") == "android.widget.Switch" and abs(n["cy"] - ly) < 80]
                    if not sw:
                        sw = [n for n in all_n if n["cx"] > 760 and abs(n["cy"] - ly) < 60 and n["cy"] > 260 and (n["bounds"][2] - n["bounds"][0]) < 200]
                    if sw:
                        cap.tap_xy(sw[0]["cx"], sw[0]["cy"]); time.sleep(1.0)
                    break
                cap.swipe(540, 1650, 540, 850, 360); time.sleep(0.4)
        cap.home(); time.sleep(1.5)
        cap.shell(f"am start-service -n {PKG}/.playback.PlaybackService -a dev.lilt.player.FLOATING_REFRESH", check=False)
        time.sleep(2.0)
        cap.screenshot("88-floating-lyrics-locked-over-launcher", allow_external=True)

        # Clean off via stopService after force-stop & clean prefs.
        cap.force_stop()
        cap.shell(f"am stopservice -n {PKG}/.playback.PlaybackService", check=False)
        cap.push_text_to_file(cap.xml_prefs(prefs_for()), cap.PREFS_REMOTE, "prefs_float_off_topup2.xml")
        cap.shell(f"appops set {PKG} SYSTEM_ALERT_WINDOW allow", check=False)
    step("lockscreen & floating lyrics", s_lock_and_float)

    def s_widget():
        cap.shell("wm size 1080x2400; wm density 420", check=False)
        R(extra={"floating_lyrics": False}, wait_loaded=False)
        settings_open_cat("歌词")
        tapped = False
        for _ in range(8):
            if cap.tap_text("添加主屏小部件", exact=True, timeout=0.8):
                tapped = True
                break
            cap.swipe(540, 1650, 540, 850, 380); time.sleep(0.4)
        time.sleep(2.5)
        # Screenshot the real system pin dialog first (with Add to home screen).
        cap.screenshot("89-widget-pin-system-dialog", allow_external=True)
        clicked = False
        for n in cap.dump_nodes():
            if n["text"].strip() in ("Add to home screen", "Add", "添加", "添加到主屏幕") and n["cy"] > 400:
                cap.tap_xy(n["cx"], n["cy"]); clicked = True; time.sleep(3.0); break
        print("[topup] widget Add clicked:", clicked, flush=True)
        cap.home(); time.sleep(2.5)
        bound = cap.shell("dumpsys appwidget | grep -c 'dev.lilt.player' || true", check=False).strip()
        print("[topup] bound widget lines:", bound, flush=True)
        # Check whether widget visible on current home page; try next home panel once if not.
        texts_now = " ".join(n["text"] for n in cap.dump_nodes()) + " " + " ".join(n["desc"] for n in cap.dump_nodes())
        if "Lilt playback controls" not in texts_now and "Open Lilt" not in texts_now:
            w, h = cap.screen_size()
            cap.swipe(int(w * 0.8), int(h * 0.5), int(w * 0.2), int(h * 0.5), 400)
            time.sleep(1.5)
        cap.screenshot("90-widget-on-home-screen", allow_external=True)
    step("widget pin", s_widget)

    (OUT / "_topup-report.json").write_text(json.dumps(log, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"[topup] finished: {sum(1 for x in log if x['ok'])}/{len(log)} groups OK", flush=True)
    # Restore clean baseline state & close shade/floating, then leave app on Home paused.
    cap.force_stop()
    cap.shell(f"am stopservice -n {PKG}/.playback.PlaybackService", check=False)
    cap.push_text_to_file(cap.xml_prefs(prefs_for()), cap.PREFS_REMOTE, "prefs_final_clean.xml")
    R()


if __name__ == "__main__":
    main()
