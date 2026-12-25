#!/usr/bin/env python3
"""Capture current HEAD Android reference screenshots on the dedicated lilt_ui_ref AVD.

Requires:
  - emulator-5554 running the disposable AVD 'lilt_ui_ref' with adb root available
  - debug APK built from current HEAD
No user data on lilt35 or the host machine is touched.
"""
from __future__ import annotations

import datetime as dt
import json
import os
from pathlib import Path
import re
import shutil
import sqlite3
import subprocess
import tarfile
import time
import urllib.parse
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[3]
ADB = str(Path(os.environ["LOCALAPPDATA"]) / "Android/Sdk/platform-tools/adb.exe")
SERIAL = "emulator-5554"
PKG = "dev.lilt.player"
ACTIVITY = f"{PKG}/.MainActivity"
APK = ROOT / "base/app/android/app/build/outputs/apk/debug/app-debug.apk"
FIX = Path(os.environ.get("LILT_FIXTURE_WORK", r"C:\Users\abcd\AppData\Local\Temp\opencode\lilt-ui-fixture"))
OUT = ROOT / "base/app/checks/ui-html-lab/reference/android"
PREFS_REMOTE = f"/data/data/{PKG}/shared_prefs/lilt_settings.xml"
DB_REMOTE = f"/data/data/{PKG}/databases/lilt.db"
FILES_REMOTE = f"/data/data/{PKG}/files"

NOW_MS = int(time.time() * 1000)


def adb(*args: str, input_bytes: bytes | None = None, timeout: int = 90, check: bool = True) -> bytes:
    cmd = [ADB, "-s", SERIAL, *args]
    r = subprocess.run(cmd, input=input_bytes, capture_output=True, timeout=timeout)
    if check and r.returncode != 0:
        raise RuntimeError(f"adb {' '.join(args[:4])} failed ({r.returncode}): {r.stderr.decode('utf-8', 'ignore')[:300]}")
    return r.stdout


def shell(cmd: str, timeout: int = 60, check: bool = True) -> str:
    return adb("shell", cmd, timeout=timeout, check=check).decode("utf-8", "ignore")


def force_stop():
    shell(f"am force-stop {PKG}")
    time.sleep(0.5)


def screen_size() -> tuple[int, int]:
    out = shell("wm size")
    m = re.search(r"Override size:\s*(\d+)x(\d+)", out) or re.search(r"Physical size:\s*(\d+)x(\d+)", out)
    return (int(m.group(1)), int(m.group(2))) if m else (1080, 1920)


ALLOW_EXTERNAL_PREFIXES = ("00-", "01-", "02-", "83-", "84-", "85-", "86-", "87-", "88-", "89-", "90-", "91-", "92-")


def top_package() -> str:
    out = shell("dumpsys activity activities | grep -E 'topResumedActivity|ResumedActivity' | head -2", check=False)
    m = re.search(r"([A-Za-z0-9_.]+)/\.[A-Za-z0-9_.$]+", out)
    return m.group(1) if m else ""


def bring_app_front():
    shell(f"am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n {ACTIVITY} >/dev/null", check=False, timeout=25)
    time.sleep(1.8)


def ensure_app_foreground() -> bool:
    if top_package() == PKG:
        return True
    bring_app_front()
    return top_package() == PKG


def screenshot(name: str, allow_external: bool | None = None) -> Path:
    OUT.mkdir(parents=True, exist_ok=True)
    if allow_external is None:
        allow_external = name.startswith(ALLOW_EXTERNAL_PREFIXES)
    if not allow_external and top_package() != PKG:
        print(f"  [recover] {name}: foreground={top_package()} != {PKG}, relaunching", flush=True)
        ensure_app_foreground()
        time.sleep(1.2)
    path = OUT / (name if name.endswith(".png") else f"{name}.png")
    data = adb("exec-out", "screencap", "-p", timeout=60)
    path.write_bytes(data)
    time.sleep(0.25)
    print(f"[shot] {name} ({len(data)//1024} KB)", flush=True)
    return path


BOUNDS_RE = re.compile(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]")


def dump_nodes() -> list[dict]:
    target = "/data/local/tmp/lilt_uia.xml"
    root = None
    for attempt in range(4):
        shell(f"rm -f {target}", check=False)
        out = adb("shell", "uiautomator", "dump", target, check=False, timeout=30).decode("utf-8", "ignore")
        raw = adb("exec-out", "cat", target, check=False, timeout=30) if "dumped" in out.lower() else b""
        if not raw:
            raw = adb("exec-out", "cat", target, check=False, timeout=30)
        try:
            parsed = ET.fromstring(raw.decode("utf-8", "ignore"))
            if parsed.tag == "hierarchy" and len(list(parsed)) > 0:
                root = parsed
                break
        except Exception:
            pass
        time.sleep(0.45)
    if root is None:
        return []
    nodes = []
    for el in root.iter("node"):
        m = BOUNDS_RE.fullmatch(el.attrib.get("bounds", ""))
        if not m:
            continue
        x1, y1, x2, y2 = map(int, m.groups())
        if x2 <= x1 or y2 <= y1:
            continue
        nodes.append({
            "text": el.attrib.get("text", ""),
            "package": el.attrib.get("package", ""),
            "class": el.attrib.get("class", ""),
            "desc": el.attrib.get("content-desc", ""),
            "clickable": el.attrib.get("clickable") == "true",
            "bounds": (x1, y1, x2, y2),
            "cx": (x1 + x2) // 2,
            "cy": (y1 + y2) // 2,
        })
    return nodes


def tap_xy(x: int, y: int):
    adb("shell", "input", "tap", str(int(x)), str(int(y)))


def swipe(x1: int, y1: int, x2: int, y2: int, ms: int = 350):
    adb("shell", "input", "swipe", str(x1), str(y1), str(x2), str(y2), str(ms))


def back(allow_leave: bool = False):
    adb("shell", "input", "keyevent", "4")
    time.sleep(0.55)
    if not allow_leave and top_package() not in (PKG, "com.android.permissioncontroller", "com.google.android.permissioncontroller", "com.android.settings", "com.google.android.settings"):
        print("  [recover] back() left app -> bringing Lilt task forward", flush=True)
        bring_app_front()


def to_home_dashboard() -> bool:
    for _ in range(7):
        ensure_app_foreground()
        nodes = dump_nodes()
        has_back = any(n["desc"] in ("返回", "Back") and n["cy"] < 320 for n in nodes)
        in_multisel = any(n["desc"] in ("取消多选", "Cancel selection") and n["cy"] < 500 for n in nodes)
        title_home = any(n["text"] in ("Lilt 音乐", "Lilt") and n["cy"] < 320 for n in nodes)
        if title_home and not has_back and not in_multisel:
            return True
        if in_multisel:
            tap_desc("取消多选") or tap_desc("Cancel selection")
            continue
        if has_back:
            if not (tap_desc("返回", timeout=1) or tap_desc("Back", timeout=1)):
                back()
            continue
        # Inside a dialog or sheet: dismiss once.
        back()
    reset_app_safe_fallback()
    return False


def reset_app_safe_fallback():
    force_stop()
    shell(f"am start -n {ACTIVITY} >/dev/null", check=False)
    time.sleep(3.0)


def home():
    adb("shell", "input", "keyevent", "3")
    time.sleep(1.0)


def find_candidates(text: str | None = None, desc: str | None = None, exact: bool = True, min_y: int = 0, max_y: int | None = None) -> list[dict]:
    w, h = screen_size()
    if max_y is None:
        max_y = h
    out = []
    cur_top = top_package()
    for n in dump_nodes():
        pkg_n = n.get("package", "")
        if cur_top and pkg_n and pkg_n != cur_top and pkg_n not in ("com.android.systemui",):
            # During permission dialogs cur_top may still report MainActivity while nodes belong to permissioncontroller.
            if pkg_n != "com.google.android.permissioncontroller" and pkg_n != "com.android.permissioncontroller":
                continue
        if n["cy"] < min_y or n["cy"] > max_y:
            continue
        ok = True
        if text is not None:
            t = n["text"]
            ok = (t == text) if exact else (text.lower() in t.lower())
        if ok and desc is not None:
            d = n["desc"]
            ok = (d == desc) if exact else (desc.lower() in d.lower())
        if ok:
            out.append(n)
    out.sort(key=lambda n: (n["cy"], n["cx"]))
    return out


def tap_text(text: str, exact: bool = True, nth: int = 0, min_y: int = 0, max_y: int | None = None, timeout: float = 2.6, allow_external: bool = False) -> bool:
    if not allow_external and top_package() not in (PKG, ""):
        if not ensure_app_foreground():
            return False
    end = time.time() + timeout
    while time.time() < end:
        c = find_candidates(text=text, exact=exact, min_y=min_y, max_y=max_y)
        # Fallback to content-desc if no visible text matches.
        if not c:
            c = find_candidates(desc=text, exact=exact, min_y=min_y)
        if len(c) > nth:
            n = c[nth]
            if 0 <= n["cx"] <= screen_size()[0] and 0 <= n["cy"] <= screen_size()[1]:
                tap_xy(n["cx"], n["cy"])
                time.sleep(0.8)
                return True
        time.sleep(0.35)
    print(f"  [warn] tap_text not found: {text!r}", flush=True)
    return False


def tap_desc(desc: str, nth: int = 0, min_y: int = 0, max_y: int | None = None, timeout: float = 2.5, allow_external: bool = False) -> bool:
    if not allow_external and top_package() != PKG:
        if not ensure_app_foreground():
            return False
    end = time.time() + timeout
    while time.time() < end:
        c = find_candidates(desc=desc, exact=True, min_y=min_y, max_y=max_y)
        if len(c) > nth:
            n = c[nth]
            tap_xy(n["cx"], n["cy"])
            time.sleep(0.8)
            return True
        time.sleep(0.35)
    print(f"  [warn] tap_desc not found: {desc!r}", flush=True)
    return False


def tap_any_text(texts: list[str], exact: bool = True, nth: int = 0) -> bool:
    for t in texts:
        if tap_text(t, exact=exact, nth=nth, timeout=1.2):
            return True
    return False


def tap_chip(text: str) -> bool:
    """Horizontal chip row helper: scrolls off-screen chips into view before tapping."""
    chip_y = None
    for _ in range(8):
        c = find_candidates(text=text, exact=True, min_y=250, max_y=410)
        for n in c:
            if 35 <= n["cx"] <= screen_size()[0] - 35 and n["cy"] > 270:
                tap_xy(n["cx"], n["cy"])
                time.sleep(0.8)
                return True
        anchor = find_candidates(text="歌曲", exact=True, min_y=250, max_y=410) or find_candidates(text="Songs", exact=True, min_y=250, max_y=410)
        if anchor and chip_y is None:
            chip_y = anchor[0]["cy"]
        y = chip_y or 315
        swipe(int(screen_size()[0] * 0.82), y, int(screen_size()[0] * 0.16), y, 380)
        time.sleep(0.45)
    print(f"  [warn] tap_chip not found: {text!r}", flush=True)
    return False


def type_ascii(text: str):
    esc = text.replace(" ", "%s")
    adb("shell", "input", "text", esc)
    time.sleep(0.5)


def safe(name: str, fn):
    try:
        fn()
    except Exception as e:
        print(f"[scenario error] {name}: {e}", flush=True)
        try:
            back()
        except Exception:
            pass


def xml_prefs(values: dict) -> bytes:
    import xml.sax.saxutils as sx
    lines = ['<?xml version="1.0" encoding="utf-8" standalone="yes" ?>', "<map>"]
    int_keys = {"min_play_percent", "fade_in_ms", "fade_out_ms", "sleep_hours", "sleep_minutes", "sleep_tracks", "floating_width_dp"}
    for k, v in values.items():
        k_esc = sx.escape(str(k))
        if isinstance(v, bool):
            lines.append(f'    <boolean name="{k_esc}" value="{str(v).lower()}" />')
        elif isinstance(v, int) and k in int_keys:
            lines.append(f'    <int name="{k_esc}" value="{v}" />')
        elif isinstance(v, int):
            lines.append(f'    <long name="{k_esc}" value="{v}" />')
        elif isinstance(v, float):
            lines.append(f'    <float name="{k_esc}" value="{v}" />')
        else:
            lines.append(f'    <string name="{k_esc}">{sx.escape(str(v))}</string>')
    lines.append("</map>")
    return ("\n".join(lines) + "\n").encode("utf-8")


def push_text_to_file(local_bytes: bytes, remote_path: str, tmp_name: str):
    tmp = FIX / tmp_name
    tmp.write_bytes(local_bytes)
    adb("push", str(tmp), f"/data/local/tmp/{tmp_name}")
    shell(f"cat /data/local/tmp/{tmp_name} > {remote_path}")


def base_prefs(lang="zh", theme="dark", pack="classic", accent="ember", **extra) -> dict:
    p = {
        "language": lang, "theme": theme, "theme_pack": pack, "accent": accent,
        "online_lyrics": False, "audio_visualizer": True, "floating_lyrics": False,
        "floating_lyrics_locked": False, "lock_screen_player": True,
        "lyrics_font_size": 15.0, "lyrics_opacity": 1.0,
        "floating_font_size": 26.0, "floating_width_dp": 320,
        "library_sort": "title", "library_sort_desc": False,
        "favorite_sort": "date_added", "favorite_sort_desc": True,
        "stats_unit": "auto", "previous_always": False, "min_play_percent": 30,
        "remember_queue_positions": True, "include_only": False,
        "active_queue": 201, "speed": 1.0, "shuffle": False, "repeat_mode": "off",
    }
    p.update(extra)
    return p


SESSION = None
MEDIA_IDS = {}


def write_session(lang="zh"):
    ids = SESSION["queueMediaIds"]
    obj = {
        "version": 1, "queue": ids, "index": SESSION["index"],
        "positionMs": SESSION["positionMs"], "activeQueueId": 201, "updatedAt": NOW_MS,
    }
    push_text_to_file(json.dumps(obj).encode("utf-8"), f"{FILES_REMOTE}/playback_session.json", "session_seed.json")


def reset_app(prefs: dict | None = None, lang="zh", theme="dark", pack="classic", extra=None, wait_loaded=True):
    force_stop()
    shell(f"rm -f {DB_REMOTE}-wal {DB_REMOTE}-shm", check=False)
    p = prefs or base_prefs(lang=lang, theme=theme, pack=pack, **(extra or {}))
    push_text_to_file(xml_prefs(p), PREFS_REMOTE, "prefs_seed.xml")
    write_session(lang)
    shell(f"am start -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n {ACTIVITY} >/dev/null")
    time.sleep(3.0)
    ensure_app_foreground()
    if wait_loaded and (extra or {}).get("include_only", False) is False and SESSION is not None:
        end = time.time() + 10.0
        while time.time() < end:
            c = find_candidates(text="曲库", exact=True, min_y=250, max_y=950) or find_candidates(text="Library", exact=True, min_y=250, max_y=950)
            empty_guide = find_candidates(text="音乐被文件夹规则隐藏了", exact=True) or find_candidates(text="Your music is hidden by folder rules", exact=True)
            if c and not empty_guide:
                break
            time.sleep(0.6)
        time.sleep(0.8)


def checkpoint_and_pull_db(local_path: Path):
    shell(f"sqlite3 {DB_REMOTE} 'PRAGMA wal_checkpoint(TRUNCATE);'")
    data = adb("exec-out", "cat", DB_REMOTE)
    local_path.write_bytes(data)


def push_db_from_local(local_path: Path):
    force_stop()
    conn = sqlite3.connect(local_path)
    conn.commit()
    conn.execute("PRAGMA journal_mode=DELETE;")
    conn.close()
    tmp_remote = "/data/local/tmp/lilt_seed.db"
    adb("push", str(local_path), tmp_remote)
    uid = shell(f"stat -c '%u' /data/data/{PKG}").strip()
    shell(f"cat {tmp_remote} > {DB_REMOTE}; rm -f {DB_REMOTE}-wal {DB_REMOTE}-shm; chown {uid}:{uid} {DB_REMOTE}; chmod 660 {DB_REMOTE}; chown {uid}:{uid} /data/data/{PKG}/databases; sqlite3 {DB_REMOTE} 'PRAGMA journal_mode=DELETE;'")
    shell(f"chown {uid}:{uid} {DB_REMOTE}* 2>/dev/null; chmod 660 {DB_REMOTE}*; rm -f {tmp_remote}", check=False)
    cnt_songs = shell(f"sqlite3 {DB_REMOTE} 'SELECT COUNT(*) FROM songs;'").strip()
    print(f"  [db] pushed device DB songs count = {cnt_songs}", flush=True)
    shell(f"rm -f {DB_REMOTE}-wal {DB_REMOTE}-shm", check=False)
    chown_out = shell(f"stat -c '%u' /data/data/{PKG}").strip()
    shell(f"chown {chown_out}:{chown_out} {DB_REMOTE}; chmod 660 {DB_REMOTE}")
    chk = shell(f"sqlite3 {DB_REMOTE} 'PRAGMA integrity_check;'").strip()
    if "ok" not in chk.lower():
        raise RuntimeError(f"DB integrity check failed: {chk}")


def initial_permissions_and_push(m: dict):
    adb("install", "-r", str(APK), timeout=180)
    force_stop()
    # Dedicated disposable AVD: clear any stale package data, permission prompt and flags first.
    back()
    back()
    shell(f"pm clear {PKG}", check=False)
    back()
    time.sleep(1.0)
    shell("am start -n " + ACTIVITY + " >/dev/null")
    time.sleep(3.0)
    screenshot("00-permission-request-en")
    if tap_text("Allow audio access"):
        time.sleep(1.2)
        screenshot("01-system-audio-permission-dialog")
        denied_tapped = False
        for n in dump_nodes():
            if n["text"].strip().lower() in ("don't allow", "don’t allow", "deny", "不允许"):
                tap_xy(n["cx"], n["cy"])
                time.sleep(1.0)
                denied_tapped = True
                break
        if not denied_tapped:
            # Pick any clickable text node ending in 'allow' that is not the positive Allow button.
            for n in find_candidates():
                t = n["text"].strip()
                if t.lower() in ("don't allow", "don’t allow", "deny"):
                    tap_xy(n["cx"], n["cy"])
                    time.sleep(1.0)
                    denied_tapped = True
                    break
        if not denied_tapped:
            back()
        time.sleep(1.5)
        screenshot("02-permission-denied-en")

    shell(f"pm grant {PKG} android.permission.READ_MEDIA_AUDIO")
    shell(f"pm grant {PKG} android.permission.POST_NOTIFICATIONS")
    shell(f"appops set {PKG} SYSTEM_ALERT_WINDOW allow", check=False)

    # Push music folder as one tar archive so Unicode paths remain intact.
    tar_path = FIX / "music.tar"
    with tarfile.open(tar_path, "w") as tf:
        for p in sorted(FIX.joinpath("music").rglob("*")):
            if p.is_file():
                tf.add(p, arcname=p.relative_to(FIX / "music").as_posix())
    adb("push", str(tar_path), "/data/local/tmp/lilt_music.tar", timeout=300)
    shell("mkdir -p /sdcard/Music/LiltRef && rm -rf /sdcard/Music/LiltRef/* && tar -xf /data/local/tmp/lilt_music.tar -C /sdcard/Music/LiltRef", timeout=180)

    # Wallpaper for Custom pack.
    wp = FIX / "wallpaper.png"
    if wp.exists():
        adb("push", str(wp), "/sdcard/Pictures/lilt-ref-wallpaper.png")
        shell("am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/Pictures/lilt-ref-wallpaper.png >/dev/null", check=False)

    # Media scanner for all audio files.
    for t in m["tracks"]:
        url_path = urllib.parse.quote(t["relPath"])
        shell(f"am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/Music/LiltRef/{url_path} >/dev/null", check=False, timeout=30)
    time.sleep(5.0)

    # Launch once to create Room DB & prefs, let silent scan populate.
    shell(f"pm grant {PKG} android.permission.READ_MEDIA_AUDIO")
    # Ensure shared_prefs directory exists by starting once first.
    force_stop()
    shell(f"am start -n {ACTIVITY} >/dev/null")
    time.sleep(8.0)
    force_stop()
    shell(f"sqlite3 {DB_REMOTE} 'PRAGMA wal_checkpoint(TRUNCATE);'")
    db_local = FIX / "initial_lilt.db"
    db_local.write_bytes(adb("exec-out", "cat", DB_REMOTE))
    conn = sqlite3.connect(db_local)
    placeholders = ",".join("?" for _ in m["tracks"])
    cnt = conn.execute(f"SELECT COUNT(*) FROM songs WHERE folder LIKE '%LiltRef%' OR displayName IN ({placeholders})", [t["displayName"] for t in m["tracks"]]).fetchone()[0]
    conn.close()
    print(f"MediaStore rows matched in Room: {cnt}", flush=True)
    if cnt < 45:
        shell(f"am start -n {ACTIVITY} >/dev/null")
        time.sleep(6.0)
        force_stop()
        shell(f"sqlite3 {DB_REMOTE} 'PRAGMA wal_checkpoint(TRUNCATE);'")
        db_local.write_bytes(adb("exec-out", "cat", DB_REMOTE))

    # Now write prefs cleanly (file guaranteed to exist).
    shell(f"mkdir -p /data/data/{PKG}/shared_prefs")
    push_text_to_file(xml_prefs(base_prefs(lang="zh", online_lyrics=False)), PREFS_REMOTE, "prefs_initial.xml")

    # Rebuild track -> Room mediaId/albumId mapping from the pulled DB.
    conn = sqlite3.connect(db_local)
    conn.row_factory = sqlite3.Row
    rows = [dict(r) for r in conn.execute("SELECT mediaId, title, artist, album, albumId, folder, displayName, durationMs FROM songs")]
    conn.close()
    by_name = {}
    for r in rows:
        by_name.setdefault(r["displayName"], []).append(r)

    media_to_track = {}
    for t in m["tracks"]:
        cands = by_name.get(t["displayName"], [])
        if not cands:
            print(f"  [warn] missing Room row for {t['displayName']}", flush=True)
            continue
        # Prefer path under LiltRef.
        r = next((x for x in cands if "LiltRef" in x["folder"]), cands[0])
        t["androidMediaId"] = int(r["mediaId"])
        t["androidAlbumId"] = int(r["albumId"]) if r["albumId"] else -1
        media_to_track[int(r["mediaId"])] = t

    # Persist merged IDs into manifest and HTML fixture JS.
    (FIX / "manifest.json").write_text(json.dumps(m, ensure_ascii=False, indent=2), encoding="utf-8")
    js_path = ROOT / "prototypes/ui-lab/js/fixture-data.js"
    existing = json.loads(js_path.read_text(encoding="utf-8").split("window.LILT_FIXTURE = ", 1)[1].rstrip().rstrip(";"))
    js_by_id = {x["id"]: x for x in existing["tracks"]}
    for t in m["tracks"]:
        if t["id"] in js_by_id:
            js_by_id[t["id"]]["androidMediaId"] = t["androidMediaId"]
            js_by_id[t["id"]]["androidAlbumId"] = t["androidAlbumId"]
    js_path.write_text("/* Auto-generated by tools/make_fixture.py + native MediaStore IDs — shared fixture. */\nwindow.LILT_FIXTURE = " + json.dumps(existing, ensure_ascii=False, indent=2) + ";\n", encoding="utf-8")

    # Seed Room user-owned tables on PC local sqlite copy, then write back cleanly.
    conn = sqlite3.connect(db_local)
    cur = conn.cursor()
    for table in ["playlists", "playlist_songs", "queues", "queue_songs", "song_state", "listen_daily", "history", "bookmarks", "search_history", "lyrics", "lyrics_fetch_state", "tag_overrides", "folder_rules", "missing_songs", "removed_songs"]:
        cur.execute(f"DELETE FROM {table}")

    for t in m["tracks"]:
        mid = t.get("androidMediaId")
        if not mid:
            continue
        if not t.get("untaggedFallback"):
            cur.execute("INSERT OR REPLACE INTO tag_overrides (mediaId,title,artist,album,year,track,updatedAt) VALUES (?,?,?,?,?,?,?)",
                        (mid, t["title"], t["artist"], t["album"], int(t["year"]) if str(t["year"]).isdigit() else 0, int(t.get("track") or 0), NOW_MS))
        cur.execute("INSERT OR REPLACE INTO song_state (mediaId,favorite,playCount,lastPlayedAt,favoriteAt) VALUES (?,?,?,?,?)",
                    (mid, 1 if t["favorite"] else 0, int(t["playCount"]), int(t["lastPlayed"] * 1000) if t["lastPlayed"] else 0, int(t["favoriteAt"] * 1000) if t["favoriteAt"] else 0))
        if t.get("lyrics"):
            src = t.get("lyricsSource", "local")
            if src not in ("local", "user", "lrclib"):
                src = "local"
            cur.execute("INSERT OR REPLACE INTO lyrics (mediaId,text,offsetMs,source,provider,fetchedAt,updatedAt) VALUES (?,?,?,?,?,?,?)",
                        (mid, t["lyrics"], int(t.get("lyricsOffsetMs") or 0), src, t.get("lyricsProvider", ""), 0, NOW_MS))
        if t.get("fetchStatus") and t["fetchStatus"] != "idle" and not t.get("lyrics"):
            cur.execute("INSERT OR REPLACE INTO lyrics_fetch_state (mediaId,status,lastAttemptAt,nextRetryAt,candidateCount,candidates,error,autoDisabled) VALUES (?,?,?,?,?,?,?,0)",
                        (mid, t["fetchStatus"], NOW_MS, NOW_MS + 3600000, int(t.get("fetchCandidateCount") or 0), "[]", t.get("fetchError", "")))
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

    # History rows newest first.
    hist_tracks = [t for t in m["tracks"] if t.get("lastPlayed") and t.get("androidMediaId")]
    hist_tracks.sort(key=lambda x: x["lastPlayed"], reverse=True)
    for t in hist_tracks[:32]:
        cur.execute("INSERT INTO history (mediaId,playedAt) VALUES (?,?)", (t["androidMediaId"], int(t["lastPlayed"] * 1000)))
    for i, query in enumerate(m["recentSearches"][:12]):
        cur.execute("INSERT INTO search_history (query,searchedAt) VALUES (?,?)", (query, NOW_MS - i * 60000))

    # Folder rule: exclude Imports subtree so rule chips and counts have content without hiding our main albums.
    # Keep default folder_rules empty so visible library count matches PC reference (47).

    # Two removed_songs rows so Settings -> Data shows the Removed songs card.
    cur.execute("INSERT INTO removed_songs (folder,displayName,removedAt) VALUES (?,?,?)", ("/storage/emulated/0/Music/LiltRef/Removed", "removed-demo-01.mp3", NOW_MS - 86400000))
    cur.execute("INSERT INTO removed_songs (folder,displayName,removedAt) VALUES (?,?,?)", ("/storage/emulated/0/Music/LiltRef/Removed", "removed-demo-02.mp3", NOW_MS - 3600000))

    # Missing reference fixture with rich preserved user data.
    fake_id = 990001
    cur.execute("INSERT INTO missing_songs (mediaId,title,artist,album,folder,displayName,durationMs,lastSeen) VALUES (?,?,?,?,?,?,?,?)",
                (fake_id, "旧版现场录音（已移动）", "林岚", "夜航西飞", "/storage/emulated/0/Music/LiltRef/Old", "old-live-take.mp3", 231000, NOW_MS - 3 * 86400000))
    cur.execute("INSERT INTO song_state (mediaId,favorite,playCount,lastPlayedAt,favoriteAt) VALUES (?,?,?,?,?)", (fake_id, 1, 8, NOW_MS - 86400000, NOW_MS - 10 * 86400000))
    cur.execute("INSERT INTO playlist_songs (playlistId,mediaId,position) VALUES (?,?,?)", (101, fake_id, 99))
    cur.execute("INSERT INTO lyrics (mediaId,text,offsetMs,source,provider,fetchedAt,updatedAt) VALUES (?,?,?,?,?,?,?)", (fake_id, "[00:01.00]旧歌词", 0, "local", "", 0, NOW_MS))
    cur.execute("INSERT INTO bookmarks (mediaId,positionMs,note,createdAt) VALUES (?,?,?,?)", (fake_id, 32000, "旧现场副歌", NOW_MS - 86400000))

    conn.commit()
    conn.close()
    push_db_from_local(db_local)

    # Custom wallpaper in internal filesDir.
    uid = shell(f"stat -c '%u' /data/data/{PKG}").strip()
    shell(f"mkdir -p {FILES_REMOTE}/themes; cp /sdcard/Pictures/lilt-ref-wallpaper.png {FILES_REMOTE}/themes/custom-wallpaper.png; chown -R {uid}:{uid} {FILES_REMOTE}/themes; chmod 771 {FILES_REMOTE}/themes; chmod 660 {FILES_REMOTE}/themes/custom-wallpaper.png")
    wp_internal = f"{FILES_REMOTE}/themes/custom-wallpaper.png"

    # Named queue 201's Media3 item queue for playback_session restore.
    q201 = next(q for q in m["queues"] if q["id"] == 201)
    q_media_ids = []
    for key in q201["songs"]:
        tr = next(x for x in m["tracks"] if x["pcKey"] == key)
        q_media_ids.append(tr["androidMediaId"])
    cur_idx = next((i for i, key in enumerate(q201["songs"]) if key == next(t["pcKey"] for t in m["tracks"] if t["id"] == m["currentTrackId"])), 0)
    global SESSION
    SESSION = {"queueMediaIds": q_media_ids, "index": cur_idx, "positionMs": 23400}
    return wp_internal


def play_current_and_seek(fraction: float = 0.31):
    # Full-screen player must be open. Tap center play button, seek, then leave playing for live screenshots.
    w, h = screen_size()
    # Centered transport in PlayerScreen sits near bottom; use content-desc to find pause/play.
    if not tap_desc("播放或暂停", timeout=2) and not tap_desc("Play or pause", timeout=2):
        tap_xy(w // 2, int(h * 0.82))
    time.sleep(0.8)
    nodes = find_candidates(desc="进度", exact=False) + find_candidates(text="0:23", exact=True)
    # SeekBar has custom semantics? Fallback tap along known progress rail band above transport.
    # Find time text nodes like '0:23' and '4:12' to get rail y.
    time_nodes = [n for n in dump_nodes() if re.fullmatch(r"\d+:\d{2}", n["text"]) and n["cy"] > h * 0.55]
    if time_nodes:
        y = min(n["cy"] for n in time_nodes)
    else:
        y = int(h * 0.77)
    tap_xy(int(w * fraction), int(y))
    time.sleep(0.5)


def tap_lyric_strip():
    for n in dump_nodes():
        t = n["text"] or ""
        if ("晚风穿过" in t) or ("The evening wind" in t) or ("点击查看歌词" in t):
            tap_xy(n["cx"], n["cy"])
            time.sleep(1.2)
            return True
    w, h = screen_size()
    tap_xy(w // 2, int(h * 0.63))
    time.sleep(1.2)
    return False


def in_settings_root() -> bool:
    return bool(find_candidates(text="设置", exact=True, max_y=300)) and bool(
        find_candidates(text="通用", exact=True, min_y=330, max_y=1600)
    )


def to_settings_root() -> bool:
    ensure_app_foreground()
    for _ in range(6):
        if in_settings_root():
            return True
        if not (tap_desc("返回", min_y=60, max_y=320, timeout=1) or tap_desc("Back", min_y=60, max_y=320, timeout=1)):
            back()
        time.sleep(0.55)
    reset_app()
    tap_desc("设置", nth=0)
    return in_settings_root()


def tap_settings_cat(cat: str) -> bool:
    for _ in range(4):
        if not in_settings_root():
            to_settings_root()
        c = find_candidates(text=cat, exact=True, min_y=330, max_y=1600)
        if c:
            n = c[0]
            tap_xy(n["cx"], n["cy"])
            time.sleep(0.9)
            return True
        swipe(540, 1350, 540, 750, 380)
        time.sleep(0.5)
    return False


def tap_text_scroll(text: str, exact: bool = True, tries: int = 6, timeout_each: float = 0.8) -> bool:
    for i in range(tries):
        if tap_text(text, exact=exact, timeout=timeout_each):
            return True
        swipe(540, 1650, 540, 750, 380)
        time.sleep(0.45)
    print(f"  [warn] tap_text_scroll not found: {text!r}", flush=True)
    return False


def run_capture(m: dict, wp_internal: str):
    OUT.mkdir(parents=True, exist_ok=True)
    Z = dict(lang="zh", theme="dark", pack="classic")
    E = dict(lang="en", theme="dark", pack="classic")

    # --- Group A: default Chinese Home + library internals ---
    def group_a():
        reset_app(**Z)
        screenshot("10-home-dashboard-zh")
        swipe(540, 1480, 540, 720, 420)
        screenshot("11-home-dashboard-scrolled-zh")
        swipe(540, 720, 540, 1480, 420)
        time.sleep(0.5)

        # Favorites via quick entry.
        if tap_text("我喜欢", nth=0, min_y=300):
            screenshot("12-favorites-zh")
            # Multi-select selection bar in Favorites.
            tap_desc("多选歌曲")
            tap_xy(250, 480)
            tap_xy(250, 610)
            screenshot("13-favorites-multiselect.png")
            tap_desc("取消多选", timeout=1.5) or tap_desc("取消选择", timeout=1.0)
            to_home_dashboard()

        # Library via quick entry.
        to_home_dashboard()
        if not tap_text("曲库", exact=True, nth=0, min_y=250, timeout=2):
            tap_text("曲库", exact=True, nth=1, min_y=250)
        time.sleep(1.0)
        screenshot("14-library-songs-zh")
        tap_desc("排序")
        screenshot("15-library-sort-menu-zh")
        back()
        tap_desc("多选歌曲")
        # Tap first 3 song rows on left text area.
        for y in (470, 610, 750):
            tap_xy(300, y)
        screenshot("16-library-multiselect-bar-zh")
        tap_desc("加入歌单", nth=0)
        time.sleep(0.5)
        screenshot("17-batch-add-to-playlist-dialog.png")
        back()
        tap_desc("取消多选")

        # Library chips.
        for chip, name in [("专辑", "18-library-albums-grid"), ("艺术家", "19-library-artists"), ("最近添加", "20-library-recent"), ("排行榜", "21-library-leaderboard"), ("历史", "22-library-history"), ("书签", "23-library-bookmarks")]:
            if tap_chip(chip):
                time.sleep(0.5)
                screenshot(name)

        # Album grid/list toggle back on Albums.
        tap_chip("专辑")
        if not tap_desc("列表布局", timeout=2):
            tap_desc("List layout", timeout=1)
        screenshot("24-library-albums-list")
        # Open first album detail via tapping first album title/row area.
        tap_xy(360, 560)
        time.sleep(1.0)
        screenshot("25-album-detail-zh")

        # Back to Home and visit Playlists / Folders sections.
        to_home_dashboard()
        reset_app(**Z)
        if tap_text("歌单", exact=True, min_y=300, nth=0):
            screenshot("26-playlists-section-zh")
            tap_text("新建歌单", min_y=150)
            screenshot("27-new-playlist-dialog.png")
            back()
            # Open first playlist row below New/Import chips.
            tap_xy(420, 560)
            time.sleep(1.0)
            screenshot("28-playlist-detail-zh")
            # Playlist overflow menu.
            tap_desc("更多", nth=0)
            screenshot("29-playlist-overflow-menu")
            back()
            # Selection & reorder modes.
            tap_desc("选择歌曲") or tap_desc("多选歌曲")
            screenshot("30-playlist-selecting-zh")
            back()
            tap_desc("调整顺序")
            screenshot("31-playlist-reordering-zh")
            back()

        reset_app(**Z)
        # Folders quick entry (4th card): find label 文件夹 at y around quick entry.
        nodes = find_candidates(text="文件夹", exact=True, min_y=300, max_y=800)
        if nodes:
            n = min(nodes, key=lambda x: abs(x["cy"] - 560))
            tap_xy(n["cx"], n["cy"])
            time.sleep(1.0)
            screenshot("32-folders-section-root")
            # Open Chinese folder row 夜航西飞.
            if tap_text("夜航西飞", exact=True, timeout=2) or tap_text("华语", exact=True, timeout=2):
                screenshot("33-folders-nested")
                if tap_text("夜航西飞", exact=True, timeout=1):
                    screenshot("34-folders-album-tracks")
            # Open playback from folder Play all? Avoid audio context switch, reset below.

    safe("group_a", group_a)

    # --- Group B: Queues, details, tools, search, settings (Chinese) ---
    def group_b():
        reset_app(**Z)
        # Top Queues icon.
        tap_desc("队列", nth=0)
        screenshot("35-queues-screen-zh")
        # Open first named queue detail by clicking queue title text (not play icon).
        tap_text("当前播放", exact=False, timeout=2)
        time.sleep(1.0)
        screenshot("36-queue-detail-zh")
        tap_desc("调整顺序")
        screenshot("37-queue-reordering-zh")
        back()

        # Back to Home, artist detail via Library -> Artists.
        reset_app(**Z)
        nodes = find_candidates(text="曲库", exact=True, min_y=300, max_y=800)
        if nodes:
            tap_xy(nodes[0]["cx"], nodes[0]["cy"])
            time.sleep(0.8)
            tap_chip("艺术家")
            # Tap first artist row title area.
            tap_xy(400, 480)
            time.sleep(1.0)
            screenshot("38-artist-detail-zh")

        # Search screen with seeded history.
        reset_app(**Z)
        tap_desc("搜索", nth=0)
        time.sleep(1.0)
        # Hide soft keyboard for a clean screenshot if open, then bring it back when wanted.
        back() if False else None
        screenshot("39-search-history-autofocus")
        tap_text("晚风", exact=True, timeout=2)
        time.sleep(1.5)
        screenshot("40-search-results-highlighted")
        # Clear via clear icon content-desc 清空/Clear.
        tap_desc("清空") or tap_desc("Clear")
        if tap_text("晚风", exact=True, timeout=1):
            pass
        # Type ASCII no-match query into focused field.
        tap_xy(480, 290)
        type_ascii("zzzznotfound")
        shell("input keyevent 66")  # IME Search
        time.sleep(1.5)
        screenshot("41-search-no-matches")

        # Quark finder OFFLINE so no third-party network requests are made.
        shell("svc wifi disable", check=False)
        shell("svc data disable", check=False)
        time.sleep(1.0)
        reset_app(**Z)
        tap_desc("搜索", nth=0)
        tap_desc("在线找歌（夸克链接）") or tap_desc("在线找歌") or tap_desc("Online songs (Quark links)")
        time.sleep(4.0)
        screenshot("42-quark-finder-offline-connecting")
        if tap_text("收起网页"):
            time.sleep(0.5)
            screenshot("43-quark-finder-collapsed-intro")
            # Paste a real Quark link into bottom paste field via field focus + input text.
            w, h = screen_size()
            swipe(540, 1450, 540, 850, 350)
            time.sleep(0.5)
            screenshot("44-quark-finder-paste-area")
            # Click an OutlinedTextField near bottom; find EditText nodes via class.
            raw_nodes = dump_nodes()
            # Find text hints or focusedable nodes; fallback to coordinate near bottom paste box.
            tap_xy(w // 2, h - 330)
            type_ascii("https://pan.quark.cn/s/abc123DEF")
            shell("input keyevent 66")
            time.sleep(1.0)
            screenshot("45-quark-finder-decoded-link-card")
        # Re-enable network after Quark captures.
        shell("svc wifi enable", check=False)
        shell("svc data enable", check=False)

        # Settings categories (Chinese).
        reset_app(**Z)
        tap_desc("设置", nth=0)
        time.sleep(1.0)
        screenshot("46-settings-home-zh")
        for cat, name in [("通用", "47-settings-general-zh"), ("曲库", "48-settings-library-zh"), ("播放", "49-settings-playback-zh"), ("歌词", "50-settings-lyrics-zh"), ("数据", "51-settings-data-zh")]:
            if tap_settings_cat(cat):
                time.sleep(0.6)
                screenshot(name)
            to_settings_root()
        to_settings_root()
        # About separate route from settings root.
        if tap_text("关于", exact=True, min_y=330, max_y=1600, timeout=2):
            time.sleep(1.0)
            screenshot("52-settings-about-zh")

        # Equalizer via Playback -> Audio -> Equalizer link.
        reset_app(**Z)
        tap_desc("设置", nth=0)
        time.sleep(0.8)
        tap_settings_cat("播放")
        tap_text_scroll("均衡器", tries=5)
        time.sleep(0.8)
        screenshot("53-equalizer-zh")

        # Folder rules: seed one real excluded subfolder, restart, screenshot, then clear rule.
        force_stop()
        fr_db = FIX / 'rules_once.db'
        checkpoint_and_pull_db(fr_db)
        rconn = sqlite3.connect(fr_db)
        sample_folder = rconn.execute("SELECT folder FROM songs WHERE displayName LIKE '%.flac' AND folder LIKE '%Backups%' LIMIT 1").fetchone()
        if sample_folder:
            rconn.execute("INSERT OR REPLACE INTO folder_rules (path,kind) VALUES (?, 'exclude')", (sample_folder[0],))
            rconn.commit()
        rconn.close()
        push_db_from_local(fr_db)
        reset_app(**Z)
        tap_desc("设置", nth=0)
        time.sleep(0.8)
        tap_settings_cat("曲库")
        tap_text_scroll("文件夹规则", tries=3)
        screenshot("54-folder-rules-zh")
        force_stop()
        rconn = sqlite3.connect(fr_db)
        rconn.execute("DELETE FROM folder_rules")
        rconn.commit()
        rconn.close()
        push_db_from_local(fr_db)

        # Missing files (seeded).
        reset_app(**Z)
        tap_desc("设置", nth=0)
        time.sleep(0.8)
        tap_settings_cat("曲库")
        if tap_text_scroll("失效文件", tries=3):
            time.sleep(1.2)
            screenshot("55-missing-files-zh")
            if tap_text("重新关联…") or tap_text("重新关联") or tap_desc("重新关联…"):
                time.sleep(0.6)
                screenshot("56-missing-relink-dialog")

        # Duplicates.
        reset_app(**Z)
        tap_desc("设置", nth=0)
        time.sleep(0.8)
        tap_settings_cat("曲库")
        if tap_text_scroll("重复歌曲", tries=3):
            screenshot("57-duplicates-zh")

        # Tag editor via song row menu.
        reset_app(**Z)
        nodes = find_candidates(text="曲库", exact=True, min_y=300, max_y=800)
        if nodes:
            tap_xy(nodes[0]["cx"], nodes[0]["cy"])
            time.sleep(0.8)
            tap_desc("更多", nth=0)
            screenshot("58-song-row-menu-zh")
            tap_text("编辑标签")
            time.sleep(1.0)
            screenshot("59-tag-editor-zh")

        # Delete song dialog.
        reset_app(**Z)
        nodes = find_candidates(text="曲库", exact=True, min_y=300, max_y=800)
        if nodes:
            tap_xy(nodes[0]["cx"], nodes[0]["cy"])
            time.sleep(0.8)
            tap_desc("更多", nth=0)
            tap_text("删除", exact=True, min_y=200)
            time.sleep(0.6)
            screenshot("60-delete-song-dialog-zh")
            tap_text("同时删除本地文件")
            screenshot("61-delete-song-dialog-file-checked-zh")
            back()

    safe("group_b", group_b)

    # --- Group C: Player, Lyrics viewer/editor, sheets, search dialog, themes ---
    def group_c():
        reset_app(**Z)
        # Open full player from mini player (tap cover/title strip, not controls).
        w, h = screen_size()
        tap_xy(240, h - 115)
        time.sleep(2.0)
        screenshot("62-player-screen-zh")
        # Overflow menu open.
        tap_desc("更多", nth=0)
        screenshot("63-player-overflow-menu-zh")
        back()

        # Speed dialog via quick action 速度.
        tap_text("速度", exact=True, min_y=int(h * 0.65))
        time.sleep(0.8)
        screenshot("64-speed-dialog-zh")
        back()

        # Sleep dialog.
        tap_text("定时", exact=True, min_y=int(h * 0.65))
        time.sleep(0.8)
        screenshot("65-sleep-dialog-zh")
        back()

        # Add to playlist dialog from player quick action.
        tap_text("添加到", exact=True, min_y=int(h * 0.65))
        time.sleep(0.8)
        screenshot("66-player-add-to-dialog-zh")
        back()

        # Live queue bottom sheet from quick action 队列.
        tap_text("队列", exact=True, min_y=int(h * 0.65))
        time.sleep(1.0)
        screenshot("67-queue-bottom-sheet-zh")
        tap_text("编辑", exact=True, min_y=int(h * 0.35))
        screenshot("68-queue-sheet-editing-zh")
        back()
        time.sleep(0.5)

        # Full lyrics viewer via tapping lyric strip area above seek bar.
        tap_lyric_strip()
        time.sleep(1.5)
        screenshot("69-fullscreen-lyrics-viewer-zh")
        # Open lyrics editor via header pencil desc 编辑歌词 / Edit lyrics.
        if not tap_desc("编辑歌词") and not tap_desc("Edit lyrics"):
            # fallback pencil at right edge of header
            tap_xy(w - 85, 135)
        time.sleep(1.0)
        screenshot("70-lyrics-editor-zh")
        back()
        time.sleep(0.6)
        back()
        time.sleep(0.8)

        # Start playback for live spectrum screenshot: ensure back on PlayerScreen if still open.
        nodes = find_candidates(text="正在播放", exact=True)
        if nodes:
            # Tap play transport control near bottom center.
            if not tap_desc("播放或暂停", timeout=2):
                tap_xy(w // 2, int(h * 0.84))
            time.sleep(1.8)
            screenshot("71-player-playing-spectrum-zh")
            # Pause to keep state calm.
            tap_desc("播放或暂停", timeout=2)

        # No-lyrics & ambiguous states in full-screen viewer via playing specific tracks:
        # Search for ASCII track "Glass Transit" (fetchStatus not_found t20 is Chinese 城市轻轻晃; t20 is 城市轻轻晃 status not_found, lyrics empty; find via English Search).
        # Use database-driven direct playback through queue management? Simpler open search, query title and tap result, then mini player -> lyric strip.
        reset_app(**Z)
        tap_desc("搜索", nth=0)
        tap_xy(480, 285)
        type_ascii("City")
        time.sleep(1.5)
        # Search our Chinese track without Chinese keyboard: use seeded history? Instead set lyrics_fetch_state for current track and open viewer after playing from Home row.
        # Play '晚风经过旧车站'? It has lyrics. For empty lyrics state choose row '信号丢失之前' by tapping its library row later in an extra DB seed below.

        # Lyrics search dialog offline so no external provider requests leave emulator.
        reset_app(extra={"online_lyrics": True}, lang="zh")
        tap_xy(240, screen_size()[1] - 115)
        time.sleep(1.5)
        shell("svc wifi disable", check=False)
        shell("svc data disable", check=False)
        # Open full lyrics viewer then tap version icon QueueMusic in header or overflow -> Lyrics.
        w, h = screen_size()
        tap_lyric_strip()
        time.sleep(1.2)
        # Version icon at top right before pencil (QueueMusic desc 歌词版本).
        if tap_desc("歌词版本", timeout=2):
            time.sleep(5.0)
            screenshot("72-lyrics-search-dialog-offline-zh")
            back()
        else:
            # Use overflow in PlayerScreen -> Lyrics if not on viewer.
            press_back_twice()
        shell("svc wifi enable", check=False)
        shell("svc data enable", check=False)

        # Lyrics viewer empty states: instrumental & not-found on current track (deterministic DB seed + session current).
        shell("svc wifi disable", check=False)
        shell("svc data disable", check=False)
        st_db = FIX / "lyric_states_seed.db"
        checkpoint_and_pull_db(st_db)
        # Find current track mediaId from playback_session
        import json as _json
        sess_obj = _json.loads((FIX / "session_seed.json").read_text(encoding="utf-8")) if (FIX / "session_seed.json").exists() else None
        for st_key, st_name, st_code, st_err, st_cnt in [
            ("not_found", "73a-lyrics-not-found-zh", "not_found", "", 0),
            ("instrumental", "73b-lyrics-instrumental-zh", "instrumental", "", 0),
            ("error", "73c-lyrics-fetch-error-zh", "error", "Network is unreachable (offline capture)", 0),
        ]:
            reset_app(extra={"online_lyrics": True}, lang="zh")
            # find current mediaId by matching title 晚风经过旧车站 from songs table
            conn2 = sqlite3.connect(st_db)
            mid_row = conn2.execute("SELECT mediaId FROM songs WHERE title=? LIMIT 1", ("晚风经过旧车站",)).fetchone()
            if mid_row:
                mid_v = mid_row[0]
                conn2.execute("DELETE FROM lyrics WHERE mediaId=?", (mid_v,))
                conn2.execute("DELETE FROM lyrics_fetch_state WHERE mediaId=?", (mid_v,))
                conn2.execute("INSERT INTO lyrics_fetch_state (mediaId,status,lastAttemptAt,nextRetryAt,candidateCount,candidates,error,autoDisabled) VALUES (?,?,?,?,?,?,?,1)",
                              (mid_v, st_code, NOW_MS, NOW_MS + 3600000, st_cnt, "[]", st_err))
                conn2.commit()
            conn2.close()
            push_db_from_local(st_db)
            reset_app(extra={"online_lyrics": True, "floating_lyrics": False}, lang="zh", wait_loaded=False)
            time.sleep(2.0)
            tap_xy(240, screen_size()[1] - 115)
            time.sleep(1.5)
            tap_lyric_strip()
            time.sleep(1.2)
            screenshot(st_name)
        # Restore original lyrics for current track by re-running initial seed table row for 晚风经过旧车站
        orig_lyr = None
        for tt in m["tracks"]:
            if tt["title"] == "晚风经过旧车站":
                orig_lyr = tt
                break
        conn2 = sqlite3.connect(st_db)
        if orig_lyr and mid_row:
            conn2.execute("INSERT OR REPLACE INTO lyrics (mediaId,text,offsetMs,source,provider,fetchedAt,updatedAt) VALUES (?,?,?,?,?,?,?)",
                          (mid_row[0], orig_lyr["lyrics"], int(orig_lyr.get("lyricsOffsetMs") or 0), "local", "", 0, NOW_MS))
            conn2.execute("DELETE FROM lyrics_fetch_state WHERE mediaId=?", (mid_row[0],))
            conn2.commit()
        conn2.close()
        push_db_from_local(st_db)
        shell("svc wifi enable", check=False)
        shell("svc data enable", check=False)

        # English UI + Classic Light + Black + named skins.
        for name, lang, theme, pack, accent in [
            ("73-home-en-dark", "en", "dark", "classic", "ember"),
            ("74-library-en-light", "en", "light", "classic", "ember"),
            ("75-songs-en-black", "en", "black", "classic", "sage"),
            ("76-genshin-home", "zh", "light", "genshin", "ember"),
            ("77-zzz-songs", "zh", "dark", "zzz", "ember"),
            ("78-neon-player", "zh", "dark", "neon", "ember"),
            ("79-soft-home", "zh", "light", "soft", "sage"),
            ("80-custom-wallpaper-home", "zh", "dark", "custom", "ember"),
        ]:
            reset_app(lang=lang, theme=theme, pack=pack, accent=accent, **({"custom_theme_image": wp_internal} if pack == "custom" else {}))
            if name in ("74-library-en-light", "77-zzz-songs"):
                nodes = find_candidates(text="Library", exact=True) or find_candidates(text="曲库", exact=True)
                if nodes:
                    n = next((x for x in nodes if x["cy"] > 280), nodes[0])
                    tap_xy(n["cx"], n["cy"])
                    time.sleep(0.8)
            if name == "78-neon-player":
                w, h = screen_size()
                tap_xy(240, h - 115)
                time.sleep(1.5)
            screenshot(name)

        # Compact viewport 1080x1920 @ density 480 => 360x640dp (restored afterwards to 1080x1920@420).
        shell("wm size 1080x1920; wm density 480")
        time.sleep(1.5)
        reset_app(**Z)
        screenshot("81-compact-360x640-home")
        w, h = screen_size()
        tap_xy(240, h - 115)
        time.sleep(1.5)
        screenshot("82-compact-360x640-player")
        shell("wm size reset; wm density reset")
        time.sleep(1.5)

    safe("group_c", group_c)

    # --- Group D: system surfaces: lock screen, floating lyrics, notification, widget, empty/permission states ---
    def group_d():
        reset_app(**Z)
        # Start playback in background via tapping mini play button (right-side controls).
        w, h = screen_size()
        # Open player and start playback then home.
        tap_xy(240, h - 115)
        time.sleep(1.2)
        tap_desc("播放或暂停", timeout=2)
        time.sleep(1.5)
        home()
        time.sleep(1.0)
        screenshot("83-media-notification-shade-step0")
        # Expand notification shade.
        adb("shell", "cmd", "statusbar", "expand-notifications")
        time.sleep(2.0)
        screenshot("84-media-notification-card")

        # Lock screen preview via explicit LockScreenActivity intent (extra preview=true).
        adb("shell", "am", "start", "-n", f"{PKG}/.LockScreenActivity", "--ez", "dev.lilt.player.extra.PREVIEW", "true")
        time.sleep(3.0)
        screenshot("85-lock-screen-player-preview")
        # Swipe upward slightly to show finger-follow spring interaction or full unlock.
        swipe(w // 2, int(h * 0.65), w // 2, int(h * 0.38), 220)
        time.sleep(1.2)
        screenshot("86-after-lock-screen-swipe")

        # Floating lyrics over launcher: set prefs floating_lyrics=true while app force-stopped (playback service restarts on launch).
        force_stop()
        shell(f"settings put global stay_on_while_plugged_in 0", check=False)
        # Use sqlite/SharedPreferences update via small sed insert in XML or push modified XML.
        p = base_prefs(**Z)
        p["floating_lyrics"] = True
        p["floating_lyrics_locked"] = False
        push_text_to_file(xml_prefs(p), PREFS_REMOTE, "prefs_float.xml")
        # Keep playback session for service; launch app then HOME so overlay service shows over launcher.
        shell(f"am start -n {ACTIVITY} >/dev/null")
        time.sleep(4.0)
        # Tap mini play to start service foreground playback so floating state non-idle.
        home()
        time.sleep(2.0)
        # Open shade? Keep on launcher. Overlay may require media session started, service already running from bind.
        screenshot("87-floating-lyrics-unlocked-over-launcher")

        p["floating_lyrics_locked"] = True
        push_text_to_file(xml_prefs(p), PREFS_REMOTE, "prefs_float_lock.xml")
        time.sleep(2.0)
        screenshot("88-floating-lyrics-locked-over-launcher")

        # Reset floating off.
        force_stop()
        push_text_to_file(xml_prefs(base_prefs(**Z)), PREFS_REMOTE, "prefs_float_off.xml")

        # Try requestPinAppWidget flow through Settings -> Lyrics -> Add home screen widget.
        reset_app(**Z)
        tap_desc("设置", nth=0)
        time.sleep(0.8)
        tap_settings_cat("歌词")
        time.sleep(0.5)
        if tap_text_scroll("添加主屏小部件", tries=7, timeout_each=0.6):
            time.sleep(2.5)
            screenshot("89-widget-pin-system-dialog", allow_external=True)
            for n in dump_nodes():
                if n["text"].strip() in ("Add", "添加", "Add widget"):
                    tap_xy(n["cx"], n["cy"])
                    time.sleep(2.5)
                    home()
                    screenshot("90-widget-on-home-screen", allow_external=True)
                    break
        else:
            print("widget pin button not visible; skipping", flush=True)

        # Empty library after all rules exclude music? Use filter rule test via fresh AVD package clear then relaunch for clean empty guide & permission states.
        # Dedicated AVD is disposable: clear app data and run empty-library scan (MediaStore still has 47 songs on device, so clear MediaStore audio only via content delete on /sdcard Music/LiltRef in a temporary move).
        # Safer: create scan error state by revoking permission after previously cached library? We already captured initial permission & denied. Capture hidden-by-rules empty library by setting include_only=true with nonmatching include rule in DB.
        force_stop()
        checkpoint_db = FIX / "empty_rules.db"
        checkpoint_and_pull_db(checkpoint_db)
        conn = sqlite3.connect(checkpoint_db)
        conn.execute("DELETE FROM folder_rules")
        conn.execute("INSERT INTO folder_rules (path,kind) VALUES (?,?)", ("/storage/emulated/0/DoesNotExistFolder", "include"))
        conn.execute("PRAGMA journal_mode=DELETE;")
        conn.commit()
        conn.close()
        # Set include_only=true in prefs.
        p = base_prefs(**Z)
        p["include_only"] = True
        push_db_from_local(checkpoint_db)
        push_text_to_file(xml_prefs(p), PREFS_REMOTE, "prefs_hidden_rules.xml")
        shell(f"am start -n {ACTIVITY} >/dev/null")
        time.sleep(5.0)
        screenshot("91-empty-hidden-by-rules-zh", allow_external=True)

        # True zero-song empty-library guide: temporarily move Music folder away, clear app data, scan zero.
        shell("mv /sdcard/Music/LiltRef /sdcard/LiltRef_hidden_tmp")
        shell(f"pm clear {PKG}", check=False)
        shell(f"pm grant {PKG} android.permission.READ_MEDIA_AUDIO")
        shell(f"pm grant {PKG} android.permission.POST_NOTIFICATIONS")
        shell(f"appops set {PKG} SYSTEM_ALERT_WINDOW allow", check=False)
        shell(f"am start -n {ACTIVITY} >/dev/null")
        time.sleep(4.0)
        force_stop()
        shell(f"mkdir -p /data/data/{PKG}/shared_prefs")
        push_text_to_file(xml_prefs(base_prefs(lang="zh", online_lyrics=False)), PREFS_REMOTE, "prefs_zero.xml")
        shell(f"am start -n {ACTIVITY} >/dev/null")
        time.sleep(5.0)
        screenshot("92-empty-zero-songs-zh")
        shell("mv /sdcard/LiltRef_hidden_tmp /sdcard/Music/LiltRef", check=False)

    safe("group_d", group_d)


def press_back_twice():
    back()
    back()


def main():
    m = json.loads((FIX / "manifest.json").read_text(encoding="utf-8"))
    wp_internal = initial_permissions_and_push(m)
    run_capture(m, wp_internal)
    (OUT / "_capture-done.json").write_text(json.dumps({"doneAt": time.time(), "screens": len(list(OUT.glob('*.png')))}, indent=2), encoding="utf-8")
    print(f"Android reference capture finished: {len(list(OUT.glob('*.png')))} screenshots in {OUT}")


if __name__ == "__main__":
    main()
