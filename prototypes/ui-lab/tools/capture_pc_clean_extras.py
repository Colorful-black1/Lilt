#!/usr/bin/env python3
"""Clean RELEASE reference extras for states whose screenshot hooks are debug-only or absent."""
from __future__ import annotations

import ctypes
import os
from pathlib import Path
import time

import capture_pc_reference as base

base.EXE = Path(os.environ.get("LILT_PC_EXE", r"E:\Codeing\ai-workspace\musicolet_craft\base\app\target\release\lilt.exe"))
OUT = base.OUT
user32 = base.user32


def click_mouse(x: int, y: int):
    user32.SetCursorPos(int(x), int(y))
    time.sleep(0.12)
    user32.mouse_event(2, 0, 0, 0, 0)
    time.sleep(0.06)
    user32.mouse_event(4, 0, 0, 0, 0)
    time.sleep(0.55)


def find_rects(win, names: list[str], left_gt=None, left_lt=None, top_gt=None):
    out = []
    for c in win.descendants():
        try:
            txt = c.window_text() or ""
            if txt not in names:
                continue
            r = c.rectangle()
            if left_gt is not None and r.left <= left_gt:
                continue
            if left_lt is not None and r.left >= left_lt:
                continue
            if top_gt is not None and r.top < top_gt:
                continue
            out.append((r.top, r.left, r, c))
        except Exception:
            pass
    out.sort(key=lambda x: (x[0], x[1]))
    return out


def click_named_or_point(win, names: list[str], fallback_xy=None, **filters):
    found = find_rects(win, names, **filters)
    if found:
        r = found[0][2]
        click_mouse((r.left + r.right) // 2, (r.top + r.bottom) // 2)
        return True
    if fallback_xy:
        click_mouse(fallback_xy[0], fallback_xy[1])
        return True
    return False


def click_menu_item(win, zh: str, en: str, timeout_s: float = 1.5):
    end = time.time() + timeout_s
    while time.time() < end:
        # Menu popups may belong to same hwnd as child menus; search whole desktop within window screen region.
        for target in [win]:
            for label in (zh, en):
                found = find_rects(target, [label])
                if found:
                    r = found[0][2]
                    click_mouse((r.left + r.right) // 2, (r.top + r.bottom) // 2)
                    return True
        time.sleep(0.25)
    return False


def run_clean_uia(m: dict):
    st = base.make_state(m, {"language": "zh", "theme": "dark", "theme_pack": "classic"})
    d = base.write_state_dir("clean-release-uia", st)
    env = base.clean_env(d)
    p = __import__("subprocess").Popen([str(base.EXE), "--size", "1180x780"], cwd=str(base.APP), env=env)
    try:
        hwnd, _ = base.find_main(p.pid)
        time.sleep(5.5)
        base.foreground(hwnd, (40, 20, 1220, 840))
        win = base.uia_win(hwnd)

        def snap(name):
            r = base.foreground(hwnd)
            base.grab_rect(r, OUT / name)

        def esc():
            base.press_escape()

        def safe(label, fn):
            try:
                base.foreground(hwnd)
                fn()
            except Exception as e:
                print(f"[skip] {label}: {e}", flush=True)
            finally:
                esc()
                esc()

        def step_songs():
            r = base.foreground(hwnd)
            click_named_or_point(win, ["歌曲", "Songs"], (r[0] + 55, r[1] + 201), left_lt=r[0] + 235)

        safe("35-queue-drawer", lambda: (
            step_songs(),
            time.sleep(0.5),
            click_named_or_point(win, ["队列", "Queue"], (base.foreground(hwnd)[0] + 1090, base.foreground(hwnd)[1] + 790), left_gt=base.foreground(hwnd)[0] + 700),
            time.sleep(0.8),
            snap("35-queue-drawer.png"),
        ))

        def add_to():
            step_songs()
            time.sleep(0.5)
            r = base.foreground(hwnd)
            # More menu on first song row: screenshot 73 x~1070, y~329 when window at (0,0). Use relative offset.
            click_mouse(r[0] + 1072, r[1] + 329)
            time.sleep(0.4)
            if not click_menu_item(win, "加入歌单", "Add to playlist"):
                # Alternative accessible label search
                click_named_or_point(win, ["加入歌单", "Add to playlist"], (r[0] + 950, r[1] + 482))
            time.sleep(0.6)
            snap("48-modal-add-to-playlist.png")

        safe("48-add-to-playlist", add_to)

        # Launch a dedicated instance for playlist detail to avoid coordinate guessing for Add songs.
        p2 = None
        try:
            st2 = base.make_state(m, {"language": "zh", "theme": "dark", "theme_pack": "classic"})
            d2 = base.write_state_dir("clean-release-playlist-addsongs", st2)
            env2 = base.clean_env(d2)
            env2["LILT_DETAIL"] = "playlist:夜里循环 · Late Night"
            import subprocess
            p2 = subprocess.Popen([str(base.EXE), "--size", "1180x780"], cwd=str(base.APP), env=env2)
            hwnd2, _ = base.find_main(p2.pid)
            time.sleep(5.5)
            r2 = base.foreground(hwnd2, (30, 20, 1210, 840))
            win2 = base.uia_win(hwnd2)
            base.grab_rect(r2, OUT / "13-playlist-detail.png")
            # Find Add songs button accessible text via labels or click near header action row (look at 13 screenshot).
            ok = click_named_or_point(win2, ["添加歌曲", "Add songs"], None)
            if not ok:
                # Print accessible button names for diagnostics and click candidate near top right below title.
                names = [(c.element_info.control_type, c.window_text()) for c in win2.descendants() if c.window_text()]
                print("playlist detail labels:", [x for x in names if "歌单" in x[1] or "添加" in x[1] or "Add" in x[1]][-25:], flush=True)
                click_mouse(r2[0] + 960, r2[1] + 240)
            time.sleep(0.8)
            base.grab_rect(base.foreground(hwnd2), OUT / "49-modal-add-songs.png")
        finally:
            if p2 is not None:
                p2.terminate()
                try:
                    p2.wait(timeout=8)
                except Exception:
                    p2.kill()

        # Back in first instance, remaining supplemental dialogs.
        def bookmark_and_delete():
            step_songs()
            time.sleep(0.5)
            r = base.foreground(hwnd)
            # Open first row more menu and click Add bookmark via menu item.
            click_mouse(r[0] + 1072, r[1] + 329)
            time.sleep(0.4)
            click_menu_item(win, "添加书签", "Add bookmark")
            time.sleep(0.5)
            snap("clean-modal-bookmark.png")
            esc()

            click_mouse(r[0] + 1072, r[1] + 329)
            time.sleep(0.4)
            click_menu_item(win, "删除", "Delete")
            time.sleep(0.5)
            snap("clean-modal-delete-song.png")
            esc()

        safe("bookmark & delete", bookmark_and_delete)

        def new_queue():
            r = base.foreground(hwnd)
            click_named_or_point(win, ["队列", "Queues"], (r[0] + 55, r[1] + 508), left_lt=r[0] + 235)
            time.sleep(0.5)
            click_named_or_point(win, ["新建队列", "New queue"], None)
            time.sleep(0.5)
            snap("clean-modal-new-queue.png")

        safe("new queue", new_queue)

        def folder_detail():
            # Folders root first-row second card (Aurora Drift) at offset x~650, y~394.
            r = base.foreground(hwnd)
            click_named_or_point(win, ["文件夹", "Folders"], (r[0] + 55, r[1] + 135), left_lt=r[0] + 235)
            time.sleep(0.6)
            click_mouse(r[0] + 650, r[1] + 394)
            time.sleep(0.8)
            snap("clean-folder-nested.png")

        safe("folder nested", folder_detail)

        def now_drawer():
            r = base.foreground(hwnd)
            click_named_or_point(win, ["展开", "打开播放页", "Open player"], (r[0] + 1155, r[1] + 790), left_gt=r[0] + 1050)
            time.sleep(1.2)
            click_mouse(r[0] + 1138, r[1] + 62)
            time.sleep(0.8)
            snap("clean-now-playing-queue-drawer.png")

        safe("now queue drawer", now_drawer)
    finally:
        p.terminate()
        try:
            p.wait(timeout=8)
        except Exception:
            p.kill()


def main():
    m = base.load_manifest()
    run_clean_uia(m)
    print("Clean release PC extras finished")


if __name__ == "__main__":
    main()
