"""Final small targeted top-up for remaining Android reference items."""
import json
import sqlite3
import time

import capture_android_reference as cap

FIX = cap.FIX
PKG = cap.PKG
ACT = cap.ACTIVITY
OUT = cap.OUT


def prefs_for(lang="zh", theme="dark", pack="classic", accent="ember", extra=None):
    return cap.base_prefs(lang=lang, theme=theme, pack=pack, accent=accent, **(extra or {}))


def R(lang="zh", theme="dark", pack="classic", accent="ember", extra=None, wait_loaded=True):
    cap.reset_app(prefs=prefs_for(lang, theme, pack, accent, extra), lang=lang, theme=theme, pack=pack, extra=extra, wait_loaded=wait_loaded)


def open_home_quick(txt):
    nodes = cap.find_candidates(text=txt, exact=True, min_y=280, max_y=1100)
    if nodes:
        n = min(nodes, key=lambda x: abs(x["cy"] - 790))
        cap.tap_xy(n["cx"], n["cy"]); time.sleep(1.2)
        return True
    return False


def main():
    m = json.loads((FIX / "manifest.json").read_text(encoding="utf-8"))
    cap.shell("wm size 1080x2400; wm density 420", check=False)
    cap.shell("cmd statusbar collapse", check=False)
    cap.shell("svc wifi enable", check=False)
    cap.shell("svc data enable", check=False)

    # Rebuild default session (current topup ended with final clean session for queue 201 already, ensure SESSION global non-null).
    q201 = next(q for q in m["queues"] if q["id"] == 201)
    q_media_ids = [next(x for x in m["tracks"] if x["pcKey"] == key)["androidMediaId"] for key in q201["songs"]]
    cur_t = next(t for t in m["tracks"] if t["id"] == m.get("currentTrackId", "t11"))
    cur_idx = next((i for i, key in enumerate(q201["songs"]) if key == cur_t["pcKey"]), 0)
    cap.SESSION = {"queueMediaIds": q_media_ids, "index": cur_idx, "positionMs": 23400}

    # 1. Folders deep navigation (Android folder paths start Music/LiltRef/...).
    R()
    if open_home_quick("文件夹"):
        cap.screenshot("32-folders-section-root")
        # Click first folder row in list (below breadcrumb+play buttons; around y=560..900, look for text nodes)
        nodes = [n for n in cap.dump_nodes() if n["cy"] > 480 and n["cy"] < 1600 and n["text"] and n["text"] not in ("曲库", "文件夹", "全部播放", "随机")]
        # Pick folder title-like row at y around 560-1000 by tapping x=380, y=640 then further subfolders
        cap.tap_xy(380, 640); time.sleep(1.2)
        cap.screenshot("33-folders-nested")
        cap.tap_xy(380, 620); time.sleep(1.2)
        cap.screenshot("34-folders-album-tracks")

    # 2. Artist detail via tapping artist name text directly in Library -> Artists.
    R()
    open_home_quick("曲库")
    cap.tap_chip("艺术家"); time.sleep(1.0)
    artist_names = ["林岚", "北岸乐队", "Lumen Field", "Aimer", "苏遥", "Elis Rowan"]
    tapped = False
    for nm in artist_names:
        if cap.tap_text(nm, exact=True, min_y=520, max_y=1950, timeout=1.2):
            tapped = True
            break
    time.sleep(1.2)
    print("[topup2] artist tapped:", tapped, flush=True)
    cap.screenshot("38-artist-detail-zh")

    # 3. Playlist add-songs AlertDialog & rename dialog.
    R()
    open_home_quick("歌单")
    cap.tap_text("夜里循环", exact=False, timeout=2); time.sleep(1.0)
    if cap.tap_desc("添加歌曲", max_y=330, timeout=2):
        time.sleep(0.8)
        cap.screenshot("31b-add-songs-alertdialog-zh.png")
        cap.back()
    if cap.tap_desc("更多", max_y=330, timeout=2):
        if cap.tap_text("重命名", exact=True, timeout=1.5):
            time.sleep(0.6)
            cap.screenshot("31c-rename-playlist-dialog-zh.png")
            cap.back()

    # 4. Lyrics search full-screen dialog offline with online_lyrics=True so header versions icon exists.
    cap.shell("svc wifi disable", check=False); cap.shell("svc data disable", check=False)
    R(extra={"online_lyrics": True, "floating_lyrics": False})
    w, h = cap.screen_size()
    cap.tap_xy(240, h - 130); time.sleep(1.8)
    cap.tap_desc("更多", nth=0, timeout=2); time.sleep(0.5)
    cands = [n for n in cap.find_candidates(text="歌词", exact=True) if n["cy"] > 220]
    if cands:
        cap.tap_xy(cands[0]["cx"], cands[0]["cy"]); time.sleep(1.8)
    cap.screenshot("69-fullscreen-lyrics-viewer-zh")
    if cap.tap_desc("歌词版本", max_y=350, timeout=2.5):
        time.sleep(5.0)
        cap.screenshot("72-lyrics-search-dialog-offline-zh")
    else:
        print("[topup2] versions icon still missing; nodes:", [(n["desc"], n["cy"]) for n in cap.dump_nodes() if n["desc"]][:30], flush=True)
    cap.shell("svc wifi enable", check=False); cap.shell("svc data enable", check=False)

    # 5. Floating lyrics over launcher — write prefs while force-stopped, start playback so service is foreground, HOME.
    def shoot_float(locked, name):
        cap.force_stop()
        cap.shell(f"am stopservice -n {PKG}/.playback.PlaybackService", check=False)
        p = prefs_for(extra={"floating_lyrics": True, "floating_lyrics_locked": locked, "lock_screen_player": False})
        cap.push_text_to_file(cap.xml_prefs(p), cap.PREFS_REMOTE, "prefs_fl_seed.xml")
        cap.shell(f"appops set {PKG} SYSTEM_ALERT_WINDOW allow", check=False)
        cap.shell(f"am start -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n {ACT} >/dev/null")
        time.sleep(4.5)
        # Start real playback via mini play icon so PlaybackService foreground notification starts and stays alive.
        if not cap.tap_desc("播放或暂停", timeout=2):
            cap.tap_xy(int(w * 0.82), h - 130)
        time.sleep(2.0)
        cap.home(); time.sleep(1.5)
        cap.shell("cmd statusbar collapse", check=False)
        # Root start-service refresh works even from background.
        cap.shell(f"am start-service -n {PKG}/.playback.PlaybackService -a dev.lilt.player.FLOATING_REFRESH", check=False)
        time.sleep(2.5)
        win_list = cap.shell("dumpsys window windows | grep 'dev.lilt.player' || true", check=False)
        print(f"[topup2] windows for {name}: {win_list.strip()[:500]}", flush=True)
        cap.screenshot(name, allow_external=True)

    shoot_float(False, "87-floating-lyrics-unlocked-over-launcher")
    shoot_float(True, "88-floating-lyrics-locked-over-launcher")

    # Clean up: stop floating, restore clean paused baseline state on Home.
    cap.force_stop()
    cap.shell(f"am stopservice -n {PKG}/.playback.PlaybackService", check=False)
    cap.push_text_to_file(cap.xml_prefs(prefs_for(extra={"floating_lyrics": False, "floating_lyrics_locked": False})), cap.PREFS_REMOTE, "prefs_fl_clean.xml")
    R()
    print("[topup2] done", flush=True)


if __name__ == "__main__":
    main()
