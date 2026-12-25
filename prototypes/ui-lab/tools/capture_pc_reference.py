#!/usr/bin/env python3
"""Capture current HEAD Windows reference screenshots without touching user app data.

Run with the temp venv python (Pillow + pywinauto installed). Uses isolated LILT_DATA_DIR per run.
Outputs to base/app/checks/ui-html-lab/reference/pc/ (gitignored).
"""
from __future__ import annotations

import copy
import ctypes
from ctypes import wintypes
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
APP = ROOT / "base" / "app"
EXE = Path(os.environ.get("LILT_PC_EXE", str(APP / "target" / "debug" / "lilt.exe")))
FIX = Path(os.environ.get("LILT_FIXTURE_WORK", r"C:\Users\abcd\AppData\Local\Temp\opencode\lilt-ui-fixture"))
OUT = ROOT / "base" / "app" / "checks" / "ui-html-lab" / "reference" / "pc"
STATES = FIX / "pc-states"


def load_manifest() -> dict:
    return json.loads((FIX / "manifest.json").read_text(encoding="utf-8"))


def base_settings(m: dict, **extra) -> dict:
    s = {
        "theme": "dark",
        "accent": "ember",
        "theme_pack": "classic",
        "language": "en",
        "online_lyrics": False,
        "audio_visualizer": True,
        "scan_on_start": True,
        "close_to_tray": False,
        "minimize_to_tray": False,
        "global_hotkeys": False,
        "developer_mode": False,
        "desktop_lyrics": False,
        "mini_player": False,
        "main_window_position": [40.0, 40.0],
        "main_window_size": [1180.0, 780.0],
        "main_window_maximized": False,
        "desktop_lyrics_position": [60.0, 500.0],
        "desktop_lyrics_size": [900.0, 190.0],
        "mini_player_position": [980.0, 40.0],
        "mini_player_size": [420.0, 176.0],
        "lyrics_font_size": 14.0,
        "lyrics_opacity": 100,
    }
    s.update(extra)
    return s


def make_state(m: dict, settings_patch: dict | None = None, state_patch=None) -> dict:
    songs = {}
    for t in m["tracks"]:
        e = {}
        if t.get("lyrics"):
            e["lyrics"] = t["lyrics"]
            src = t.get("lyricsSource", "local")
            e["lyrics_source"] = src if src in ("local", "user", "lrclib", "ai") else "local"
            e["lyrics_provider"] = t.get("lyricsProvider", "")
        if t.get("lyricsOffsetMs"):
            e["lyrics_offset_ms"] = t["lyricsOffsetMs"]
        if t.get("favorite"):
            e["favorite"] = True
            e["favorite_at"] = t["favoriteAt"]
        if t.get("playCount"):
            e["play_count"] = t["playCount"]
            e["last_played"] = t["lastPlayed"] or m["generatedAt"]
        if t.get("lastPlayed"):
            e["last_played"] = t["lastPlayed"]
        if t.get("bookmarks"):
            e["bookmarks"] = t["bookmarks"]
        if e:
            songs[t["pcKey"]] = e

    st = {
        "version": 1,
        "settings": base_settings(m, **(settings_patch or {})),
        "library_roots": [m["musicRootPC"]],
        "excluded": [],
        "included": [],
        "removed_songs": [],
        "playlists": m["playlists"],
        "queues": m["queues"],
        "active_queue": m["activeQueueId"],
        "songs": songs,
        "eq_profiles": {},
        "next_id": 300,
        "starter_library": False,
        "recent_searches": m["recentSearches"],
        "first_run": False,
        "listen_days": m["listenDays"],
    }
    if state_patch:
        state_patch(st)
    return st


def write_state_dir(name: str, state: dict) -> Path:
    d = STATES / name
    if d.exists():
        shutil.rmtree(d)
    d.mkdir(parents=True, exist_ok=True)
    (d / "state.json").write_text(json.dumps(state, ensure_ascii=False), encoding="utf-8")
    return d


def make_wallpaper_png() -> Path:
    out = FIX / "wallpaper.png"
    w, h = 1600, 1000
    im = Image.new("RGB", (w, h))
    px = im.load()
    for y in range(h):
        for x in range(w):
            t = (x / w) * 0.55 + (y / h) * 0.45
            r = int(22 + 198 * t)
            g = int(38 + 106 * t)
            b = int(68 + 40 * (1 - abs(t - 0.55)))
            px[x, y] = (r, min(255, g), b)
    d = ImageDraw.Draw(im, "RGBA")
    d.ellipse((860, 130, 1220, 490), fill=(255, 218, 168, 210))
    d.polygon([(0, 640), (260, 510), (590, 600), (860, 480), (1190, 610), (1600, 470), (1600, 1000), (0, 1000)], fill=(42, 66, 84, 225))
    d.polygon([(0, 760), (340, 620), (740, 715), (1080, 590), (1390, 690), (1600, 630), (1600, 1000), (0, 1000)], fill=(20, 32, 44, 245))
    im.save(out)
    return out


def clean_env(data_dir: Path) -> dict:
    env = {k: v for k, v in os.environ.items() if not k.startswith("LILT_")}
    env["LILT_DATA_DIR"] = str(data_dir)
    env["PYTHONIOENCODING"] = "utf-8"
    return env


def scenarios(m: dict) -> list[dict]:
    zh = {"language": "zh"}
    paused = {"LILT_AUTOPLAY": "1", "LILT_SEEK": "23.4", "LILT_PAUSE_AFTER_SEEK": "1"}
    playing = {"LILT_AUTOPLAY": "1", "LILT_SEEK": "23.4"}
    wp = str(make_wallpaper_png())

    def clear_favs(st):
        for e in st["songs"].values():
            e.pop("favorite", None)
            e.pop("favorite_at", None)

    def empty_root(st):
        empty_dir = FIX / "empty_music"
        empty_dir.mkdir(parents=True, exist_ok=True)
        st["library_roots"] = [str(empty_dir)]
        st["starter_library"] = False

    def empty_rules(st):
        empty_root(st)
        # Point root at music dir but exclude it, producing zero visible files with rules text.
        st["library_roots"] = [m["musicRootPC"]]
        st["excluded"] = [m["musicRootPC"]]

    return [
        {"name": "01-folders-default-en", "size": "1180x780"},
        {"name": "02-folders-default-zh", "size": "1180x780", "settings": zh},
        {"name": "03-playlists", "size": "1180x780", "env": {"LILT_PAGE": "playlists"}},
        {"name": "04-songs", "size": "1180x780", "env": {"LILT_START_PAGE": "songs", **paused}},
        {"name": "05-favorites-zh", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "favorites"}},
        {"name": "06-favorites-empty", "size": "1180x780", "settings": zh, "patch": clear_favs, "env": {"LILT_START_PAGE": "favorites"}},
        {"name": "07-albums", "size": "1180x780", "env": {"LILT_START_PAGE": "albums"}},
        {"name": "08-album-detail", "size": "1180x780", "env": {"LILT_DETAIL": "album:Aurora Drift", **paused}},
        {"name": "09-artists", "size": "1180x780", "env": {"LILT_START_PAGE": "artists"}},
        {"name": "10-artist-detail", "size": "1180x780", "settings": zh, "env": {"LILT_DETAIL": "artist:林岚"}},
        {"name": "11-queues", "size": "1180x780", "env": {"LILT_PAGE": "queues"}},
        {"name": "12-queue-detail", "size": "1180x780", "settings": zh, "env": {"LILT_DETAIL": "queue:first"}},
        {"name": "13-playlist-detail", "size": "1180x780", "settings": zh, "env": {"LILT_DETAIL": "playlist:夜里循环 · Late Night", **paused}},
        {"name": "14-leaderboard", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "most"}},
        {"name": "15-recent", "size": "1180x780", "env": {"LILT_START_PAGE": "recent"}},
        {"name": "16-history", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "history"}},
        {"name": "17-bookmarks", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "bookmarks"}},
        {"name": "18-equalizer", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "equalizer"}},
        {"name": "19-sort-artist-rail", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "songs", "LILT_SORT": "artist"}},
        {"name": "20-sort-menu-open", "size": "1180x780", "env": {"LILT_START_PAGE": "songs", "LILT_SORT_MENU": "1"}},
        {"name": "21-search-overview", "size": "1180x780", "settings": zh, "env": {"LILT_SEARCH": "a"}},
        {"name": "22-search-no-results", "size": "1180x780", "settings": zh, "env": {"LILT_SEARCH": "zzzz-no-match"}},
        {"name": "23-search-group-albums", "size": "1180x780", "env": {"LILT_SEARCH": "a"}},
        {"name": "24-settings-general", "size": "1180x780", "env": {"LILT_PAGE": "settings"}},
        {"name": "25-settings-library", "size": "1180x780", "settings": zh, "env": {"LILT_PAGE": "settings", "LILT_SETTINGS_TAB": "library"}},
        {"name": "26-settings-lyrics-raw-defect", "size": "1180x780", "settings": zh, "env": {"LILT_PAGE": "settings", "LILT_SETTINGS_TAB": "lyrics"}},
        {"name": "27-settings-desktop", "size": "1180x780", "settings": zh, "env": {"LILT_PAGE": "settings", "LILT_SETTINGS_TAB": "desktop"}},
        {"name": "28-settings-data", "size": "1180x780", "settings": zh, "env": {"LILT_PAGE": "settings", "LILT_SETTINGS_TAB": "data"}},
        {"name": "29-settings-about", "size": "1180x780", "settings": zh, "env": {"LILT_PAGE": "settings", "LILT_SETTINGS_TAB": "about"}},
        {"name": "30-now-wide-playing", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "now", **playing}, "wait": "3.0"},
        {"name": "31-now-wide-paused", "size": "1180x780", "env": {"LILT_START_PAGE": "now", **paused}},
        {"name": "32-now-details", "size": "1180x780", "env": {"LILT_START_PAGE": "now", "LILT_PLAYER_DETAILS": "1", **paused}},
        {"name": "33-now-single-col", "size": "800x800", "settings": zh, "env": {"LILT_START_PAGE": "now", **paused}},
        {"name": "34-now-min-720x540", "size": "720x540", "env": {"LILT_START_PAGE": "now", **paused}},
        {"name": "35-queue-drawer", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "songs", "LILT_QUEUE_DRAWER": "1", **paused}},
        {"name": "36-modal-new-playlist", "size": "1180x780", "env": {"LILT_MODAL": "playlist"}},
        {"name": "37-modal-load-queue", "size": "1180x780", "env": {"LILT_MODAL": "load_queue"}},
        {"name": "38-modal-speed", "size": "1180x780", "env": {"LILT_MODAL": "speed"}},
        {"name": "39-modal-sleep", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "sleep"}},
        {"name": "40-modal-tag", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "tag"}},
        {"name": "41-modal-lyrics-editor", "size": "1180x780", "env": {"LILT_MODAL": "lyrics"}},
        {"name": "42-modal-quark-empty", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "quark"}},
        {"name": "43-modal-quark-result", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "quark", "LILT_QUARK_PASTE": "夸克网盘 https://pan.quark.cn/s/abc123DEF 提取码：x7k2"}},
        {"name": "44-modal-about", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "about"}},
        {"name": "45-modal-shortcuts", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "shortcuts"}},
        {"name": "46-modal-duplicates", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "duplicates"}},
        {"name": "47-modal-missing", "size": "1180x780", "settings": zh, "env": {"LILT_MODAL": "missing"}},
        {"name": "48-modal-add-to-playlist", "size": "1180x780", "settings": zh, "env": {"LILT_ADD_TO_PLAYLIST": "1"}},
        {"name": "49-modal-add-songs", "size": "1180x780", "settings": zh, "env": {"LILT_ADD_SONGS_TO_PLAYLIST": "101"}},
        {"name": "50-theme-classic-light", "size": "1180x780", "settings": {"language": "zh", "theme": "light"}, "env": {"LILT_START_PAGE": "songs"}},
        {"name": "51-theme-classic-black", "size": "1180x780", "settings": {"language": "zh", "theme": "black"}, "env": {"LILT_START_PAGE": "songs"}},
        {"name": "52-theme-genshin-songs", "size": "1180x780", "env": {"LILT_START_PAGE": "songs", "LILT_THEME_PACK": "genshin"}},
        {"name": "53-theme-genshin-player", "size": "1180x780", "env": {"LILT_START_PAGE": "now", "LILT_THEME_PACK": "genshin", **paused}},
        {"name": "54-theme-zzz-songs", "size": "1180x780", "env": {"LILT_START_PAGE": "songs", "LILT_THEME_PACK": "zzz"}},
        {"name": "55-theme-zzz-player", "size": "1180x780", "env": {"LILT_START_PAGE": "now", "LILT_THEME_PACK": "zzz", **paused}},
        {"name": "56-theme-neon-songs", "size": "1180x780", "env": {"LILT_START_PAGE": "songs", "LILT_THEME_PACK": "neon"}},
        {"name": "57-theme-neon-player", "size": "1180x780", "env": {"LILT_START_PAGE": "now", "LILT_THEME_PACK": "neon", **paused}},
        {"name": "58-theme-soft-songs", "size": "1180x780", "env": {"LILT_START_PAGE": "songs", "LILT_THEME_PACK": "soft"}},
        {"name": "59-theme-soft-player", "size": "1180x780", "env": {"LILT_START_PAGE": "now", "LILT_THEME_PACK": "soft", **paused}},
        {"name": "60-theme-custom-wallpaper", "size": "1180x780", "env": {"LILT_START_PAGE": "songs", "LILT_CUSTOM_WALLPAPER": wp}},
        {"name": "61-empty-library-fresh", "size": "1180x780", "settings": zh, "patch": empty_root},
        {"name": "62-empty-library-rules", "size": "1180x780", "settings": zh, "patch": empty_rules},
        {"name": "63-narrow-songs-720", "size": "720x540", "settings": zh, "env": {"LILT_START_PAGE": "songs", **paused}},
        {"name": "64-narrow-volume-popup", "size": "960x700", "env": {"LILT_START_PAGE": "songs", "LILT_VOLUME_POPUP": "1", **paused}},
        {"name": "65-theme-menu-open", "size": "1180x780", "env": {"LILT_THEME_MENU": "1"}},
        {"name": "66-ab-loop-stop-after-speed", "size": "1180x780", "settings": zh, "env": {"LILT_START_PAGE": "now", "LILT_AB_A": "12", "LILT_AB_B": "28", "LILT_STOP_AFTER": "1", "LILT_SLEEP_SECS": "900", **paused}},
    ]


def run_headless_batch(m: dict) -> list[dict]:
    OUT.mkdir(parents=True, exist_ok=True)
    STATES.mkdir(parents=True, exist_ok=True)
    results = []
    for sc in scenarios(m):
        out = OUT / f"{sc['name']}.png"
        if out.exists() and out.stat().st_size > 10_000 and os.environ.get("LILT_REF_FORCE") != "1":
            results.append({"name": sc["name"], "ok": True, "cached": True})
            continue
        st = make_state(m, sc.get("settings"), sc.get("patch"))
        d = write_state_dir(sc["name"], st)
        env = clean_env(d)
        env.update(sc.get("env", {}))
        if "wait" in sc:
            env["LILT_SCREENSHOT_WAIT"] = sc["wait"]
        cmd = [str(EXE), "--screenshot", str(out), "--size", sc["size"]]
        t0 = time.time()
        try:
            subprocess.run(cmd, cwd=str(APP), env=env, timeout=75, check=True, capture_output=True)
            ok = out.exists() and out.stat().st_size > 10_000
        except Exception as e:
            ok = False
            print(f"FAIL {sc['name']}: {e}", flush=True)
        dt_s = round(time.time() - t0, 2)
        print(f"[{'OK' if ok else 'FAIL'}] {sc['name']} ({dt_s}s)", flush=True)
        results.append({"name": sc["name"], "ok": ok, "seconds": dt_s, "size": sc["size"]})
    (OUT / "_batch-results.json").write_text(json.dumps(results, indent=2), encoding="utf-8")
    return results


# ---- Win32 / UIA helpers for interactive companion windows and remaining dialogs ----

user32 = ctypes.windll.user32
EnumWindowsProc = ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)


def all_windows() -> list[tuple[int, str, tuple[int, int, int, int], int]]:
    found = []

    def cb(hwnd, lparam):
        if not user32.IsWindowVisible(hwnd):
            return True
        length = user32.GetWindowTextLengthW(hwnd)
        buf = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, buf, length + 1)
        title = buf.value
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        r = wintypes.RECT()
        user32.GetWindowRect(hwnd, ctypes.byref(r))
        found.append((int(hwnd), title, (r.left, r.top, r.right, r.bottom), int(pid.value)))
        return True

    user32.EnumWindows(EnumWindowsProc(cb), 0)
    return found


def pid_windows(pid: int, title: str | None = None):
    out = [w for w in all_windows() if w[3] == pid and (title is None or w[1] == title)]
    return out


def find_main(pid: int, timeout: float = 15):
    end = time.time() + timeout
    while time.time() < end:
        ws = pid_windows(pid, "Lilt")
        if ws:
            return ws[0][0], ws[0][2]
        time.sleep(0.2)
    raise RuntimeError("Main window not found")


def foreground(hwnd: int, rect=None) -> tuple[int, int, int, int]:
    user32.ShowWindow(hwnd, 9)  # SW_RESTORE
    if rect:
        user32.MoveWindow(hwnd, rect[0], rect[1], rect[2] - rect[0], rect[3] - rect[1], True)
        time.sleep(0.15)
        r = wintypes.RECT()
        user32.GetWindowRect(hwnd, ctypes.byref(r))
        rect = (r.left, r.top, r.right, r.bottom)
    user32.SetForegroundWindow(hwnd)
    user32.BringWindowToTop(hwnd)
    time.sleep(0.35)
    if not rect:
        r = wintypes.RECT()
        user32.GetWindowRect(hwnd, ctypes.byref(r))
        rect = (r.left, r.top, r.right, r.bottom)
    return rect


def grab_rect(rect, path: Path):
    path.parent.mkdir(parents=True, exist_ok=True)
    from PIL import ImageGrab
    im = ImageGrab.grab(bbox=rect, all_screens=True)
    im.save(path)


def press_escape():
    user32.keybd_event(0x1B, 0, 0, 0)
    user32.keybd_event(0x1B, 0, 2, 0)
    time.sleep(0.45)


def launch_interactive(name: str, m: dict, settings_patch: dict | None = None, env_extra: dict | None = None, size="1180x780"):
    st = make_state(m, settings_patch)
    d = write_state_dir("interactive-" + name, st)
    env = clean_env(d)
    env.update(env_extra or {})
    p = subprocess.Popen([str(EXE), "--size", size], cwd=str(APP), env=env)
    hwnd, rect = find_main(p.pid)
    time.sleep(5.0)
    return p, hwnd, rect


def uia_win(hwnd: int):
    from pywinauto import Application
    app = Application(backend="uia").connect(handle=hwnd)
    return app.window(handle=hwnd)


def click_control(win, name: str, left_lt: float | None = None, left_gt: float | None = None, nth: int = 0, partial: bool = False):
    candidates = []
    for c in win.descendants():
        try:
            txt = c.window_text()
            if not txt:
                continue
            match = (name in txt) if partial else (txt == name)
            if not match:
                continue
            r = c.rectangle()
            if left_lt is not None and r.left >= left_lt:
                continue
            if left_gt is not None and r.left <= left_gt:
                continue
            candidates.append((r.left, r.top, c))
        except Exception:
            pass
    candidates.sort(key=lambda x: (x[0], x[1]))
    if len(candidates) <= nth:
        raise RuntimeError(f"UIA control not found: {name!r} (found {len(candidates)})")
    candidates[nth][2].click_input()
    time.sleep(0.55)


def run_interactive(m: dict):
    OUT.mkdir(parents=True, exist_ok=True)
    # 1) Companion windows: unlocked lyrics + mini player together, then locked + hover puck.
    for locked in (False, True):
        tag = "locked" if locked else "unlocked"
        p, hwnd, rect = launch_interactive(f"companion-{tag}", m, {
            "language": "zh", "desktop_lyrics": True, "desktop_lyrics_locked": locked,
            "mini_player": True, "desktop_lyrics_position": [80.0, 620.0],
            "desktop_lyrics_size": [960.0, 190.0], "mini_player_position": [1060.0, 390.0],
        })
        try:
            rect = foreground(hwnd, (40, 30, 1220, 850))
            # Move cursor to main window top-left away from lyrics so hover unlock state is controlled.
            user32.SetCursorPos(rect[0] + 500, rect[1] + 80)
            time.sleep(0.8)
            time.sleep(1.0)
            wins = {title: (wh, wr) for wh, title, wr, wp in pid_windows(p.pid) if title != "Lilt"}
            if not locked:
                for title, suffix in [("Lilt Lyrics", "companion-desktop-lyrics-unlocked"), ("Lilt Mini Player", "companion-mini-player")]:
                    if title in wins:
                        wr = wins[title][1]
                        # Grab slightly padded area to include shadows without losing context.
                        grab_rect((wr[0] - 12, wr[1] - 12, wr[2] + 12, wr[3] + 12), OUT / f"67-{suffix}.png")
                grab_rect((0, 0, 1600, 920), OUT / "69-desktop-scene-unlocked.png")
            else:
                grab_rect((40, 610, 1060, 830), OUT / "70-desktop-lyrics-locked-clean.png")
                lr = wins.get("Lilt Lyrics", (None, None))[1]
                if lr:
                    # Move pointer over lyrics to summon unlock puck.
                    user32.SetCursorPos((lr[0] + lr[2]) // 2, (lr[1] + lr[3]) // 2)
                    time.sleep(1.2)
                    grab_rect((40, 600, 1060, 830), OUT / "71-desktop-lyrics-unlock-puck.png")
        finally:
            p.terminate()
            try:
                p.wait(timeout=8)
            except Exception:
                p.kill()

    # 2) UIA-driven dialogs & menus not exposed by LILT_MODAL.
    p, hwnd, rect = launch_interactive("uia-modals", m, {"language": "en"})
    try:
        win = uia_win(hwnd)
        rect = foreground(hwnd, (40, 25, 1220, 845))

        def snap(name):
            r = foreground(hwnd)
            grab_rect(r, OUT / name)

        # Nested Chinese folder view via folder card text.
        try:
            click_control(win, "华语", left_gt=200, partial=True)
            time.sleep(0.6)
            snap("72-folder-nested-zh.png")
            press_escape()
            # Navigate via sidebar Folders to reset root.
            click_control(win, "Folders", left_lt=230)
        except Exception as e:
            print("folder nested skip:", e, flush=True)

        # Songs page, open row more menu -> Bookmark dialog.
        click_control(win, "Songs", left_lt=230)
        time.sleep(0.7)
        try:
            # Row more menu buttons expose '···' text; choose the first row's.
            click_control(win, "···", nth=0)
            time.sleep(0.4)
            snap("73-row-more-menu.png")
            click_control(win, "Add bookmark", partial=True)
            time.sleep(0.5)
            snap("74-modal-bookmark.png")
            press_escape()
        except Exception as e:
            print("bookmark path fallback:", e, flush=True)
            press_escape()

        # Delete song confirmation dialog from row menu.
        try:
            click_control(win, "···", nth=0)
            click_control(win, "Delete", partial=False)
            time.sleep(0.5)
            snap("75-modal-delete-song-keep.png")
            # Toggle 'Also delete local file' via checkbox/text click.
            click_control(win, "Also delete local file", partial=True)
            snap("76-modal-delete-song-file.png")
            press_escape()
        except Exception as e:
            print("delete song skip:", e, flush=True)
            press_escape()

        # New queue / Rename queue / Delete playlist confirm.
        click_control(win, "Queues", left_lt=230)
        click_control(win, "New queue", partial=True)
        time.sleep(0.4)
        snap("77-modal-new-queue.png")
        press_escape()

        click_control(win, "Rename", partial=False)
        snap("78-modal-rename-queue.png")
        press_escape()

        click_control(win, "Playlists", left_lt=230)
        time.sleep(0.5)
        # Click first playlist card title.
        click_control(win, "夜里循环", partial=True)
        time.sleep(0.6)
        snap("79-playlist-detail-en.png")
        # Open Add songs modal from button.
        try:
            click_control(win, "Add songs", partial=True)
            time.sleep(0.5)
            snap("80-modal-add-songs-en.png")
            press_escape()
        except Exception as e:
            print("add songs uia skip:", e, flush=True)
            press_escape()

        # Clear history confirmation dialog on History page.
        click_control(win, "History", left_lt=230)
        click_control(win, "Clear history", partial=True)
        snap("81-modal-confirm-clear-history.png")
        press_escape()

        # Lyrics status when online lyrics disabled and track has no lyrics (choose row with no lyrics via search).
        try:
            click_control(win, "Songs", left_lt=230)
            # Focus top search by Ctrl+F and type a no-lyric title.
            win.type_keys("^f")
            time.sleep(0.2)
            win.type_keys("Static Weather", with_spaces=True)
            time.sleep(0.8)
            snap("82-search-no-lyrics-en.png")
            # Clear search with Escape, open Now Playing via bottom expand icon name.
            press_escape()
            press_escape()
            click_control(win, "Open player", left_gt=700, nth=0)
            # Click Details tab if desired already covered headless; open Lyrics tab and switch current to no-lyric not trivial, skip.
        except Exception as e:
            print("extra search skip:", e, flush=True)
            press_escape()
    finally:
        p.terminate()
        try:
            p.wait(timeout=8)
        except Exception:
            p.kill()


def main():
    m = load_manifest()
    batch_ok = True
    if "--interactive-only" not in sys.argv:
        res = run_headless_batch(m)
        batch_ok = all(r["ok"] for r in res)
    if "--batch-only" not in sys.argv:
        run_interactive(m)
    print(f"PC reference capture complete; batch_ok={batch_ok}; out={OUT}")


if __name__ == "__main__":
    main()
