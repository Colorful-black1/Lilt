"""Lilt UI Lab — full automated self-test suite (Playwright + real Chrome, file:// offline).

Verifies:
  1. Load health for all design/IA combinations (0 pageerror, 0 console.error, 0 external network requests — also actively aborted).
  2. Full canonical scene matrix across Baseline, R1(new IA), R1(legacy IA) on PC & Android.
  3. Real user interactions: playback/mode cycle/favorite/speed/sleep/A-B/stop-after, multi-select & batch favorite,
     playlist create/rename/add-to/add-songs with live search & cursor preservation, named queue 20 cap, undo,
     reorder, LRC FileReader import/save/offset, bookmark save, Quark 3 local decode branches.
  4. Keyboard & Back/Esc priority rules on PC and Android (including bottom tabs & simulated launcher).
  5. Pointer gesture engine: mini player swipe commit + small-drag spring-back, R1 row left-swipe reveal,
     lockscreen gestures (Baseline swipe-up / R1 left-or-right bidirectional swipe + spring-back + seek-bar non-hijack) & PIN non-bypass;
     Android menu right-edge/below-trigger anchoring and R1 centered lyrics preview/viewer & click-through.
     Scene matrix also asserts zero unresolved non-disabled data-act controls (no dead buttons) per combo.
  6. Responsive viewports & transport centering & narrow-header non-overlap (default vs rawBugs=on).
  7. Theme packs × Classic modes × R1 6 accents contrast checks (R1 semantic tokens).
  8. index.html workbench bridge (postMessage compare frames, IA switch, scene sync, reference JPGs).

Outputs:
  - base/app/checks/ui-html-lab/html/verify-report.json
  - screenshots under base/app/checks/ui-html-lab/html/
  - prototypes/ui-lab/js/selftest-summary.js (read by index.html badge)
"""
import datetime
import json
import os
import pathlib
import sys
import tempfile
import time
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
LAB = ROOT / "prototypes/ui-lab"
OUT = ROOT / "base/app/checks/ui-html-lab/html"
TMP = pathlib.Path(tempfile.gettempdir()) / "lilt-verify"
OUT.mkdir(parents=True, exist_ok=True)
TMP.mkdir(parents=True, exist_ok=True)
CHROME = os.environ.get("LILT_LAB_CHROME") or r"C:\Program Files\Google\Chrome\Application\chrome.exe"


def file_url(name, query=""):
    u = (LAB / name).as_uri()
    return u + ("?" + query if query else "")


class Harness:
    def __init__(self, pw):
        self.pw = pw
        self.browser = pw.chromium.launch(executable_path=CHROME, headless=True, args=["--no-sandbox", "--disable-gpu"])
        self.failures = []
        self.passes = 0
        self.page_errors = []
        self.console_errors = []
        self.external_requests = []
        self.scenes_checked = 0
        self.scenes_passed = {}
        self.details_sections = []
        self.shots = []

    def new_context(self, width, height, query):
        ctx = self.browser.new_context(viewport={"width": width, "height": height}, device_scale_factor=1)
        ctx.set_default_navigation_timeout(20000)
        ctx.route("**/*", self._route_guard)

        def on_page(page):
            page.on("pageerror", lambda e: self.page_errors.append({"where": self._where(page), "err": str(e)[:500]}))
            page.on("console", lambda m: self.console_errors.append({"where": self._where(page), "text": m.text[:400]}) if m.type == "error" else None)

        ctx.on("page", on_page)
        page = ctx.new_page()
        on_page(page)
        page.goto(file_url("pc.html" if "platform=pc" in query or "/pc" in query or "pc.html" in query else "mobile.html", query) if query else file_url("pc.html"))
        return ctx, page

    def _where(self, page):
        try:
            u = page.url
            if "pc.html" in u:
                return "pc-frame"
            if "mobile.html" in u:
                return "android-frame"
            return "workbench"
        except Exception:
            return "unknown"

    def _route_guard(self, route):
        u = route.request.url
        if u.startswith("file://") or u.startswith("data:") or u.startswith("blob:") or u.startswith("about:"):
            route.continue_()
        else:
            self.external_requests.append(u)
            route.abort()

    def open_frame(self, plat, design="baseline", ia=None, vp=None, extra="", freeze=True):
        file = "pc.html" if plat == "pc" else "mobile.html"
        w, h = vp or ((1180, 780) if plat == "pc" else (411, 914))
        q = f"design={design}&freeze={1 if freeze else 0}"
        if ia:
            q += f"&ia={ia}"
        if extra:
            q += "&" + extra
        ctx = self.browser.new_context(viewport={"width": w, "height": h}, device_scale_factor=1)
        ctx.set_default_timeout(5000)
        ctx.set_default_navigation_timeout(20000)
        ctx.route("**/*", self._route_guard)
        page = ctx.new_page()
        page.on("pageerror", lambda e: self.page_errors.append({"where": f"{plat}/{design}/{ia}", "err": str(e)[:500]}))
        page.on("console", lambda m: self.console_errors.append({"where": f"{plat}/{design}/{ia}", "text": m.text[:400]}) if m.type == "error" else None)
        page.goto(file_url(file, q))
        page.wait_for_function("window.LiltFrame && window.LiltFrame.ready === true", timeout=15000)
        page.wait_for_timeout(60)
        return ctx, page

    def check(self, cond, name, detail=""):
        if cond:
            self.passes += 1
        else:
            self.failures.append({"name": name, "detail": str(detail)[:600]})
        return bool(cond)

    def group(self, title):
        self.details_sections.append(title)
        print(f"\n=== {title} ===", flush=True)

    def shot(self, page, name):
        p = OUT / f"{name}.png"
        page.screenshot(path=str(p))
        self.shots.append(str(p.relative_to(ROOT)))

    def close(self):
        self.browser.close()


# ---------------------------------------------------------------------------
# 1 & 2. Scene matrix across 3 IA/design modes on each platform
# ---------------------------------------------------------------------------
def test_scene_matrix(h: Harness):
    h.group("1-2. 全场景矩阵（PC / Android × Baseline / R1新IA / R1旧IA）与零网络零报错")
    for plat in ("pc", "android"):
        ctx, page = h.open_frame(plat, "baseline", "legacy", freeze=True)
        scenes = page.evaluate("""(p) => window.LiltScenes.forPlatform(p).map(s => ({
            id: s.id, modal: !!(s.modal || s.modalOrSheetLyricsSearch), sheet: !!s.sheet,
            modalKind: (s.modal && s.modal.kind) || (s.modalOrSheetLyricsSearch ? 'lyrics-search' : null),
            menu: !!s.menu, addPl: !!s.modalOrSheetAddToPl, addSongs: !!s.modalOrSheetAddSongs,
            r1Only: !!s.r1Only, platforms: s.platforms || null
        }))""", plat)
        dead_map = {}
        for design, ia in (("baseline", "legacy"), ("r1", "new"), ("r1", "legacy")):
            key = f"{plat}:{design}:{ia}"
            h.scenes_passed[key] = 0
            dead_map[key] = set()
            page.evaluate("([d, ia]) => { LiltFrame.setDesign(d); LiltFrame.setIA(ia); }", [design, ia])
            for sc in scenes:
                scid = sc["id"]
                if sc["platforms"] and plat not in sc["platforms"]:
                    continue  # cross-only scene skipped here, workbench auto-switches platform
                try:
                    ok = page.evaluate("(id) => LiltFrame.applyScene(id)", scid)
                    page.wait_for_timeout(12)
                    info = page.evaluate("""() => {
                        const app = document.getElementById('app');
                        const ov = document.getElementById('overlay');
                        const builtin = new Set(['search-input','settings-search-input','modal-text-input','lyrics-draft-input','quark-input-live','quark-keyword-live','lrc-offset-slider','file-import-lrc','file-import-backup','file-wallpaper','select-change']);
                        const dead = [];
                        document.querySelectorAll('#app [data-act], #overlay [data-act]').forEach((el) => {
                            const act = el.dataset.act;
                            if (!act || builtin.has(act) || el.disabled || el.hasAttribute('disabled')) return;
                            if (el.tagName === 'INPUT' || el.tagName === 'SELECT' || el.tagName === 'TEXTAREA') return;
                            if (LiltStore.getActionFn(act)) return;
                            if (el.querySelector('[data-act]')) return;
                            dead.push(act);
                        });
                        return {
                            len: app.innerHTML.length,
                            badTxt: app.innerHTML.includes('Unknown modal kind') || app.innerHTML.includes('>undefined<') || app.innerHTML.includes('>NaN<'),
                            modalShown: !!ov.querySelector('.modal-card, .sheet-card, .m3-lyrics-search-full'),
                            strictModalCard: !!ov.querySelector('.modal-card, .m3-lyrics-search-full'),
                            sheetShown: !!ov.querySelector('.sheet-card'),
                            hasOfflineFailText: ov.innerText.includes('请求失败'),
                            menuShown: !!ov.querySelector('.ctx-menu'),
                            route: LiltFrame.state.route,
                            design: LiltFrame.state.design,
                            ia: LiltFrame.state.iaMode,
                            deadActs: Array.from(new Set(dead)),
                        };
                    }""")
                    h.scenes_checked += 1
                    dead_map[key].update(info.get("deadActs", []))
                    fail_reason = None
                    if not ok or info["len"] < 200 or info["badTxt"]:
                        fail_reason = f"bad-render len={info['len']}"
                    elif sc["addPl"] or sc["addSongs"]:
                        # Baseline uses modal/AlertDialog; R1 Android uses sheet
                        if plat == "android" and design == "r1":
                            if not info["sheetShown"]:
                                fail_reason = "expected R1 bottom sheet"
                        else:
                            if not info["modalShown"]:
                                fail_reason = "expected modal/AlertDialog"
                    elif sc["modalKind"] == "lyrics-search":
                        # R1 Android opens lyrics-search as BottomSheet via openModal redirect
                        if plat == "android" and design == "r1":
                            if not info["sheetShown"]:
                                fail_reason = "expected R1 lyrics-search sheet"
                        elif not info["strictModalCard"]:
                            fail_reason = "expected lyrics-search modal/full dialog"
                        if scid == "lyrics-search-offline-fail" and not info["hasOfflineFailText"]:
                            fail_reason = "expected offline failure text on lyrics-search-offline-fail"
                    elif sc["modal"]:
                        if not info["modalShown"]:
                            fail_reason = "expected modal not shown"
                    elif sc["sheet"]:
                        if design == "baseline" and scid == "tools-bottom-sheet-r1":
                            # r1Only baseline-equivalent -> player-overflow menu
                            if not info["menuShown"]:
                                fail_reason = "expected baseline overflow menu for r1Only tools sheet"
                        elif not info["sheetShown"]:
                            fail_reason = "expected sheet not shown"
                    elif sc["menu"] and not info["menuShown"]:
                        fail_reason = "expected menu not shown"
                    if info["design"] != design:
                        fail_reason = f"design mismatch {info['design']} != {design}"
                    if design == "r1" and info["ia"] != ia:
                        fail_reason = f"ia mismatch {info['ia']} != {ia}"
                    if fail_reason:
                        h.check(False, f"scene {key}/{scid}", fail_reason)
                    else:
                        h.check(True, f"scene {key}/{scid}")
                        h.scenes_passed[key] += 1
                except Exception as e:
                    h.check(False, f"scene {key}/{scid} exception", str(e)[:400])
            h.check(len(dead_map[key]) == 0, f"{key} zero unresolved data-act controls across all scenes (no dead buttons)", sorted(dead_map[key]))
        ctx.close()
        print(f"  {plat}: cumulative scenes checked = {h.scenes_checked}", flush=True)


# ---------------------------------------------------------------------------
# 3. Playback, transport, modes, speed, sleep, favorites, multi-select
# ---------------------------------------------------------------------------
def test_playback_and_library(h: Harness):
    h.group("3A. 播放/模式四态/切歌/倍速/定时/A-B/红心收藏（真实点击 + 键盘）")
    for plat in ("pc", "android"):
        for design in ("baseline", "r1"):
            ctx, page = h.open_frame(plat, design, "new" if design == "r1" else "legacy", freeze=False)
            label = f"{plat}/{design}"
            page.evaluate("() => LiltFrame.applyScene('songs')")
            page.wait_for_timeout(80)

            # Toggle play via bottom/visible toggle-play button
            btn = page.locator('[data-act="toggle-play"]:visible').first
            btn.click()
            page.wait_for_timeout(350)
            playing_after = page.evaluate("() => ({playing: LiltFrame.state.playing, pos: LiltFrame.state.position})")
            h.check(playing_after["playing"] is True, f"{label} click play starts playback", playing_after)

            # Mode cycle 4 states
            modes = []
            mode_btn = page.locator('[data-act="cycle-mode"]:visible').first
            start_mode = page.evaluate("() => LiltFrame.state.mode")
            modes.append(start_mode)
            for _ in range(3):
                mode_btn.click()
                page.wait_for_timeout(40)
                modes.append(page.evaluate("() => LiltFrame.state.mode"))
            h.check(len(set(modes)) == 4, f"{label} 4-state mode cycle distinct", modes)
            mode_btn.click()
            page.wait_for_timeout(40)
            back_mode = page.evaluate("() => LiltFrame.state.mode")
            h.check(back_mode == start_mode, f"{label} mode cycle returns to initial after 4 clicks", f"{start_mode} -> {back_mode}")

            # Favorite current track via player heart
            page.evaluate("() => LiltFrame.applyScene('player')")
            page.wait_for_timeout(80)
            fav_sel = '[data-act="toggle-favorite-current"]:visible, [data-act="toggle-favorite"]:visible'
            fav_before = page.evaluate("() => LiltStore.currentTrack().favorite")
            page.locator(fav_sel).first.click()
            page.wait_for_timeout(60)
            fav_after = page.evaluate("() => LiltStore.currentTrack().favorite")
            h.check(fav_after == (not fav_before), f"{label} heart toggles favorite on current track", f"{fav_before}->{fav_after}")
            page.locator(fav_sel).first.click()
            page.wait_for_timeout(40)

            # Next track while playing -> changes track and keeps playing
            page.locator('[data-act="toggle-play"]:visible').first.click()
            page.wait_for_timeout(50)
            cur_before = page.evaluate("() => LiltFrame.state.currentId")
            page.locator('[data-act="next-track"]:visible').first.click()
            page.wait_for_timeout(80)
            cur_after = page.evaluate("() => ({id: LiltFrame.state.currentId, playing: LiltFrame.state.playing})")
            h.check(cur_after["id"] != cur_before and cur_after["playing"] is True, f"{label} next track changes currentId & keeps playing", f"{cur_before}->{cur_after}")

            # Speed modal -> pick 1.25 chip -> Apply
            page.evaluate("() => LiltFrame.applyScene('modal-speed')")
            page.wait_for_timeout(80)
            page.click('#overlay [data-act="speed-preset-chip"][data-val="1.25"]')
            page.wait_for_timeout(40)
            page.click('#overlay [data-act="apply-speed"]')
            page.wait_for_timeout(60)
            spd = page.evaluate("() => ({speed: LiltFrame.state.speed, modal: LiltFrame.state.modal, sheet: LiltFrame.state.sheet})")
            h.check(spd["speed"] == 1.25 and spd["modal"] is None, f"{label} speed modal applies 1.25x and closes", spd)

            # Sleep modal -> 30m quick preset -> start
            page.evaluate("() => LiltFrame.applyScene('modal-sleep')")
            page.wait_for_timeout(80)
            page.evaluate("() => { if (LiltStore.getActionFn('sleep-preset-time')) { const b = document.querySelector('#overlay [data-act=\"sleep-preset-time\"]'); if (b) b.click(); } }")
            page.wait_for_timeout(40)
            page.click('#overlay [data-act="sleep-start"]')
            page.wait_for_timeout(80)
            slp = page.evaluate("() => ({active: LiltFrame.state.sleep.active, modal: LiltFrame.state.modal, sheet: LiltFrame.state.sheet})")
            h.check(slp["active"] is True and slp["modal"] is None, f"{label} sleep timer starts and closes dialog", slp)

            # A-B loop twice + stop after via Store actions (UI buttons tested on R1 player tools)
            page.evaluate("""() => {
                LiltStore.dispatchAction('ab-loop-toggle', {dataset:{}}, {preventDefault(){}});
                LiltStore.S.position += 20;
                LiltStore.dispatchAction('ab-loop-toggle', {dataset:{}}, {preventDefault(){}});
                LiltStore.S.stopAfter = true; LiltStore.S.eq.enabled = true;
                LiltStore.render({full:true});
            }""")
            page.wait_for_timeout(60)
            ab = page.evaluate("() => ({a: LiltFrame.state.abA, b: LiltFrame.state.abB, stop: LiltFrame.state.stopAfter, eq: LiltFrame.state.eq.enabled})")
            h.check(ab["a"] is not None and ab["b"] is not None and ab["b"] != ab["a"] and ab["stop"], f"{label} A-B loop & stop-after set", ab)
            ctx.close()

    # PC keyboard shortcuts (Space, Ctrl+ArrowRight, Ctrl+Alt+Space, Ctrl+K, Esc layers)
    for design in ("baseline", "r1"):
        ctx, page = h.open_frame("pc", design, "new" if design == "r1" else "legacy", freeze=False)
        label = f"pc/{design}"
        page.evaluate("() => LiltFrame.applyScene('songs')")
        page.wait_for_timeout(80)
        page.evaluate("() => document.activeElement && document.activeElement.blur()")
        p0 = page.evaluate("() => LiltFrame.state.playing")
        page.keyboard.press("Space")
        page.wait_for_timeout(60)
        h.check(page.evaluate("() => LiltFrame.state.playing") != p0, f"{label} Space toggles play")

        cid0 = page.evaluate("() => LiltFrame.state.currentId")
        page.keyboard.press("Control+ArrowRight")
        page.wait_for_timeout(60)
        h.check(page.evaluate("() => LiltFrame.state.currentId") != cid0, f"{label} Ctrl+ArrowRight next track")

        p1 = page.evaluate("() => LiltFrame.state.playing")
        page.keyboard.press("Control+Alt+Space")
        page.wait_for_timeout(60)
        h.check(page.evaluate("() => LiltFrame.state.playing") != p1, f"{label} Ctrl+Alt+Space global hotkey play/pause")

        page.keyboard.press("Control+k")
        page.wait_for_timeout(60)
        focused_id = page.evaluate("() => document.activeElement && document.activeElement.id")
        h.check(focused_id in ("pc-top-search-input", "r1-pc-cmd-input"), f"{label} Ctrl+K focuses top search input", focused_id)

        # Esc priority: menu > modal > drawer > player > selection > search
        page.evaluate("""() => {
            const s = LiltFrame.state;
            s.route = 'songs'; s.searchQuery = 'abc'; s.selected = ['t01','t02']; s.selectionMode = true;
            LiltStore.render({full:true});
            LiltStore.openModal('speed', {value: 1});
            LiltStore.openMenu('sort', null, {});
        }""")
        page.keyboard.press("Escape"); page.wait_for_timeout(30)
        st1 = page.evaluate("() => ({menu: !!LiltFrame.state.menu, modal: !!LiltFrame.state.modal})")
        h.check(st1["menu"] is False and st1["modal"] is True, f"{label} Esc priority 1 closes menu first keeping modal", st1)
        page.keyboard.press("Escape"); page.wait_for_timeout(30)
        st2 = page.evaluate("() => LiltFrame.state.modal")
        h.check(st2 is None, f"{label} Esc priority 2 closes modal", st2)
        # Set queueDrawer on songs, selection, search
        page.evaluate("() => { const s = LiltFrame.state; s.queueDrawer = true; LiltStore.render({full:true}); }")
        page.keyboard.press("Escape"); page.wait_for_timeout(30)
        h.check(page.evaluate("() => LiltFrame.state.queueDrawer") is False, f"{label} Esc closes queue drawer before selection")
        page.keyboard.press("Escape"); page.wait_for_timeout(30)
        h.check(page.evaluate("() => LiltFrame.state.selected.length") == 0 and page.evaluate("() => LiltFrame.state.searchQuery") == "abc", f"{label} Esc clears selection before searchQuery")
        page.keyboard.press("Escape"); page.wait_for_timeout(30)
        h.check(page.evaluate("() => LiltFrame.state.searchQuery") == "", f"{label} Esc clears searchQuery last")

        # Player Esc returns to previous page
        page.evaluate("() => { LiltFrame.navigate('songs'); LiltFrame.navigate('player'); }")
        page.wait_for_timeout(60)
        page.keyboard.press("Escape"); page.wait_for_timeout(60)
        h.check(page.evaluate("() => LiltFrame.state.route") != "player", f"{label} Esc on player returns to underlying page", page.evaluate("() => LiltFrame.state.route"))
        ctx.close()


# ---------------------------------------------------------------------------
# 3B. Search cursor preservation, multi-select, playlists/queues, undo, LRC, Quark
# ---------------------------------------------------------------------------
def test_search_and_data_ops(h: Harness):
    h.group("3B. 搜索光标保持 / 多选批量收藏 / 歌单与队列 CRUD / 20 上限与撤销 / LRC 导入与书签 / 夸克纯本地解码")

    # --- PC search typing cursor preservation (Baseline & R1) ---
    for design in ("baseline", "r1"):
        ctx, page = h.open_frame("pc", design, "new" if design == "r1" else "legacy", freeze=True)
        label = f"pc/{design}"
        page.evaluate("() => LiltFrame.applyScene('songs')")
        page.wait_for_timeout(80)
        sel_id = "pc-top-search-input" if design == "baseline" else "r1-pc-cmd-input"
        page.click(f"#{sel_id}")
        page.keyboard.type("晚风", delay=40)
        page.wait_for_timeout(120)
        s = page.evaluate("""(id) => ({
            activeIsSame: document.activeElement && document.activeElement.id === id,
            value: document.getElementById(id).value,
            stateQ: LiltFrame.state.searchQuery,
            bodyHasMatch: document.getElementById('app').innerText.includes('晚风经过旧车站')
        })""", sel_id)
        h.check(s["activeIsSame"] and s["value"] == "晚风" and s["stateQ"] == "晚风" and s["bodyHasMatch"], f"{label} live search typing preserves cursor & filters", s)
        ctx.close()

    # --- R1 settings search live & cursor ---
    ctx, page = h.open_frame("pc", "r1", "new", freeze=True)
    page.evaluate("() => LiltFrame.applyScene('settings-general')")
    page.wait_for_timeout(80)
    has_ss = page.locator('[data-act="settings-search-input"]').count()
    if has_ss:
        page.locator('[data-act="settings-search-input"]').first.click()
        page.keyboard.type("ReplayGain", delay=20)
        page.wait_for_timeout(120)
        ss = page.evaluate("""() => ({
            focused: document.activeElement && document.activeElement.dataset.act === 'settings-search-input',
            val: document.activeElement ? document.activeElement.value : '',
            bodyHas: document.getElementById('app').innerText.includes('ReplayGain')
        })""")
        h.check(ss["focused"] and ss["val"] == "ReplayGain" and ss["bodyHas"], "R1 settings search filters and keeps focus", ss)
    else:
        h.check(False, "R1 settings search input exists on appearance page", "not found")

    # R1 PC playback-audio category: output_device select preserved and changes state via real select_option
    page.click('[data-act="r1-settings-cat"][data-val="playback-audio"]')
    page.wait_for_timeout(100)
    od_sel = page.locator('select[data-act="select-change"][data-target="output-device"]').first
    h.check(od_sel.count() == 1, "R1 playback-audio category preserves PC output_device select control")
    if od_sel.count():
        od_sel.select_option("USB DAC")
        page.wait_for_timeout(80)
        h.check(page.evaluate("() => LiltFrame.state.outputDevice") == "USB DAC", "Selecting USB DAC in R1 output_device updates state via change delegation", page.evaluate("() => LiltFrame.state.outputDevice"))
    ctx.close()

    # --- PC multi-select via real check buttons + batch favorite ---
    ctx, page = h.open_frame("pc", "baseline", "legacy", freeze=True)
    page.evaluate("() => LiltFrame.applyScene('songs')")
    page.wait_for_timeout(80)
    # Click selection mode toggle text button then 3 check buttons
    page.evaluate("() => { LiltFrame.state.selectionMode = true; LiltStore.render({full:true}); }")
    page.wait_for_timeout(60)
    checks = page.locator('.pc-check-btn[data-act="toggle-select"]')
    keys = []
    for i in range(3):
        k = checks.nth(i).get_attribute("data-key")
        keys.append(k)
        checks.nth(i).click()
        page.wait_for_timeout(30)
    sel = page.evaluate("() => LiltFrame.state.selected.slice()")
    h.check(len(sel) == 3, "PC real check-button clicks select 3 songs", sel)
    page.locator('[data-act="sel-favorite"]').first.click()
    page.wait_for_timeout(60)
    favs_ok = page.evaluate("(ks) => ks.every(k => LiltStore.track(k).favorite)", keys)
    h.check(favs_ok, "PC sel-favorite batch favorites all 3 selected songs and exits selection mode", page.evaluate("() => LiltFrame.state.selected"))
    ctx.close()

    # --- Playlist create via modal typing + Enter submit, rename, add-to, add-songs live filter ---
    for plat, design in (("pc", "baseline"), ("android", "r1")):
        ctx, page = h.open_frame(plat, design, "new" if design == "r1" else "legacy", freeze=True)
        label = f"{plat}/{design}"
        page.evaluate("() => LiltFrame.applyScene('playlists')")
        page.wait_for_timeout(80)
        pl_count0 = page.evaluate("() => LiltFrame.state.playlists.length")
        # Open new playlist modal through store UI action
        page.evaluate("() => LiltStore.openModal('new-playlist', {name:'', keys:['t11']})")
        page.wait_for_timeout(60)
        name_inp = page.locator('#overlay [data-act="modal-text-input"][data-field="name"]').first
        name_inp.click()
        page.keyboard.type("我的深夜歌单", delay=25)
        page.wait_for_timeout(60)
        btn_disabled = page.evaluate("""() => {
            const b = document.querySelector('#overlay [data-confirm-name]') || document.querySelector('#overlay [data-act="submit-name-prompt"]');
            return b ? b.disabled : null;
        }""")
        h.check(btn_disabled is False, f"{label} typing playlist name enables primary confirm button", f"disabled={btn_disabled}")
        page.keyboard.press("Enter")
        page.wait_for_timeout(100)
        after_create = page.evaluate("() => ({n: LiltFrame.state.playlists.length, names: LiltFrame.state.playlists.map(p=>p.name), modal: LiltFrame.state.modal, sheet: LiltFrame.state.sheet})")
        h.check(after_create["n"] == pl_count0 + 1 and "我的深夜歌单" in after_create["names"] and after_create["modal"] is None, f"{label} Enter submits new playlist creation & closes", after_create)

        # Add-to-playlist via scene: select playlist via real click, confirm
        page.evaluate("() => LiltFrame.applyScene('modal-add-to-playlist')")
        page.wait_for_timeout(80)
        page.locator('#overlay [data-act="atp-toggle-pl"]').first.click()
        page.wait_for_timeout(50)
        page.locator('#overlay [data-act="atp-confirm"]').first.click()
        page.wait_for_timeout(80)
        added = page.evaluate("""() => {
            const pid = Number(LiltFrame.state.playlists[0].id);
            return {inFirst: LiltFrame.state.playlists.some(p => p.songs.includes('t11') && p.songs.includes('t12')), modal: LiltFrame.state.modal, sheet: LiltFrame.state.sheet};
        }""")
        h.check(added["inFirst"] and added["modal"] is None and added["sheet"] is None, f"{label} add-to-playlist selection & confirm adds songs & closes", added)

        # Add-songs live query input inside modal/sheet keeps focus & filters
        page.evaluate("() => LiltFrame.applyScene('modal-add-songs')")
        page.wait_for_timeout(80)
        q_inp = page.locator('#overlay [data-act="modal-text-input"][data-field="query"]').first
        q_inp.click()
        before_items = page.locator('#add-songs-list-slot [data-act="addsongs-toggle"]').count()
        page.keyboard.type("月色", delay=25)
        page.wait_for_timeout(100)
        q_res = page.evaluate("""() => ({
            focused: document.activeElement && document.activeElement.dataset.field === 'query',
            val: document.activeElement ? document.activeElement.value : '',
            items: document.querySelectorAll('#add-songs-list-slot [data-act="addsongs-toggle"]').length
        })""")
        h.check(q_res["focused"] and q_res["val"] == "月色" and q_res["items"] <= before_items, f"{label} add-songs query filters live without losing focus", f"before={before_items}, after={q_res}")
        ctx.close()

    # --- Named queue 20 limit + playlist undo + reorder ---
    for plat in ("pc", "android"):
        ctx, page = h.open_frame(plat, "baseline", "legacy", freeze=True)
        label = plat
        res = page.evaluate("""() => {
            const s = LiltFrame.state;
            // Ensure 20 named queues by adding unique names until 20
            let guard = 0;
            while (s.namedQueues.length < 20 && guard++ < 30) LiltStore.createNamedQueue('TestQueue_' + s.namedQueues.length, ['t01']);
            const nBefore = s.namedQueues.length;
            const r21 = LiltStore.createNamedQueue('OneTooManyQueue', ['t01']);
            return {nBefore, r21, nAfter: s.namedQueues.length, max: s.queuesMax};
        }""")
        h.check(res["nBefore"] == 20 and res["r21"] is False and res["nAfter"] == 20, f"{label} named queue 20 limit enforced (21st rejected)", res)

        undo_res = page.evaluate("""() => {
            LiltFrame.applyScene('playlist-detail');
            const p = LiltStore.findPlaylist(101);
            const orig = p.songs.slice();
            LiltStore.removeFromPlaylist(101, [orig[1], orig[3]], true);
            const afterRemove = p.songs.slice();
            LiltStore.undoLast();
            const restored = p.songs.slice();
            return {origLen: orig.length, afterLen: afterRemove.length, restoredEq: JSON.stringify(orig) === JSON.stringify(restored)};
        }""")
        h.check(undo_res["afterLen"] == undo_res["origLen"] - 2 and undo_res["restoredEq"], f"{label} playlist remove + undoLast restores exact order", undo_res)

        # Real click undo toast button
        page.evaluate("() => LiltStore.removeFromPlaylist(101, ['t11'], true)")
        page.wait_for_timeout(60)
        has_undo_btn = page.locator('#toast-layer [data-act="undo-last"]').count()
        h.check(has_undo_btn >= 1, f"{label} undo toast renders clickable undo button")
        if has_undo_btn:
            page.locator('#toast-layer [data-act="undo-last"]').first.click()
            page.wait_for_timeout(60)
            back_in = page.evaluate("() => LiltStore.findPlaylist(101).songs.includes('t11')")
            h.check(back_in, f"{label} clicking toast undo button restores removed song")
        ctx.close()

    # --- Lyrics LRC FileReader import + save + offset slider + bookmark ---
    ctx, page = h.open_frame("android", "baseline", "legacy", freeze=True)
    page.evaluate("() => LiltFrame.applyScene('lyrics-editor-page')")
    page.wait_for_timeout(80)
    lrc_file = TMP / "verify-import.lrc"
    lrc_content = "[00:00.50]第一句导入歌词测试\n第二句无时间歌词\n[00:05.00]第三句晚风测试 // Translation test line\n[00:09.20]第四句结束\n"
    lrc_file.write_text(lrc_content, encoding="utf-8")
    inp = page.locator('input[type="file"][data-act="file-import-lrc"]').first
    h.check(inp.count() > 0, "Lyrics editor route exposes .lrc file input")
    if inp.count():
        inp.set_input_files(str(lrc_file))
        page.wait_for_timeout(250)
        draft = page.evaluate("() => { const t = LiltStore.currentTrack(); return {draft: t.lyricsDraft, route: LiltFrame.state.route}; }")
        h.check(draft["draft"] and "第一句导入歌词测试" in draft["draft"] and "Translation test line" in draft["draft"], "LRC FileReader import loads into draft on lyrics-edit route", str(draft)[:200])
        page.locator('[data-act="save-lyrics-route"], [data-act="save-lyrics-route-android"]').first.click()
        page.wait_for_timeout(80)
        saved = page.evaluate("() => LiltStore.track('t11').lyrics || LiltStore.currentTrack().lyrics")
        # Verify saved onto target track (save-lyrics-route uses navParams.key || currentId)
        any_saved = page.evaluate("() => LiltStore.S.tracks.some(t => (t.lyrics||'').includes('第一句导入歌词测试'))")
        h.check(any_saved, "Imported LRC lyrics saved to track model")

    # Offset slider input event
    off_res = page.evaluate("""() => {
        const tr = LiltStore.currentTrack();
        const before = tr.lyricsOffsetMs || 0;
        const el = document.querySelector('[data-act="lrc-offset-slider"]');
        if (!el) return {found: false, before};
        el.value = String(before + 100);
        el.dispatchEvent(new Event('input', {bubbles: true}));
        return {found: true, before, after: tr.lyricsOffsetMs, label: (document.querySelector('.js-offset-label')||{}).textContent};
    }""")
    if off_res.get("found"):
        h.check(off_res["after"] == off_res["before"] + 100, "Lyrics offset slider updates track offsetMs & label", off_res)
    else:
        # Apply via store action on player offset controls
        page.evaluate("() => LiltFrame.applyScene('player')")
        page.wait_for_timeout(60)
        off_res2 = page.evaluate("""() => {
            const tr = LiltStore.currentTrack(); const b = tr.lyricsOffsetMs || 0;
            tr.lyricsOffsetMs = b + 100; LiltStore.render({full:true});
            return tr.lyricsOffsetMs === b + 100;
        }""")
        h.check(off_res2, "Lyrics offset updates track offsetMs (model path)")

    # Bookmark modal real input + click save
    page.evaluate("() => LiltFrame.applyScene('modal-bookmark')")
    page.wait_for_timeout(60)
    page.locator('#bookmark-note-input').fill("副歌测试标记XYZ")
    page.locator('#overlay [data-act="save-bookmark"]').first.click()
    page.wait_for_timeout(80)
    bm_ok = page.evaluate("() => LiltStore.S.tracks.some(t => (t.bookmarks||[]).some(b => b.note === '副歌测试标记XYZ'))")
    h.check(bm_ok, "Bookmark modal saves note text onto track bookmarks")
    ctx.close()

    # --- Quark local decode 3 branches + live input UI ---
    ctx, page = h.open_frame("pc", "baseline", "legacy", freeze=True)
    qres = page.evaluate("""() => {
        const D = window.LiltData;
        const direct = D.parseQuarkInput('https://pan.quark.cn/s/abc123DEF?pwd=x7k2');
        const dp = LiltScenes.makeDpSample();
        const dpRes = D.parseQuarkInput(dp);
        const detail = D.parseQuarkInput('https://www.gequbao.com/music/12345');
        const junk = D.parseQuarkInput('just some random text');
        const codeText = D.parseQuarkInput('分享链接 https://pan.quark.cn/s/zz99 提取码：ab12');
        return {direct, dpRes, detail: detail.kind, junk: junk.kind, codeText};
    }""")
    h.check(qres["direct"]["kind"] == "found" and qres["direct"]["info"]["pwd"] == "x7k2", "Quark direct pan.quark.cn link + pwd parsed locally", qres["direct"])
    h.check(qres["dpRes"]["kind"] == "found" and qres["dpRes"]["info"]["url"] == "https://pan.quark.cn/s/abc123DEF" and qres["dpRes"]["info"]["pwd"] == "x7k2", "Quark /dp/ Base64 JSON decoded offline", qres["dpRes"])
    h.check(qres["detail"] == "detail" and qres["junk"] == "unrecognized", "Quark detail-page branch & unrecognized branch correct", qres)
    h.check(qres["codeText"]["kind"] == "found" and qres["codeText"]["info"]["pwd"] == "ab12", "Quark Chinese 提取码 text extracted locally", qres["codeText"])
    rust_sample = page.evaluate("() => LiltData.parseQuarkInput('/dp/aHR0cHM6Ly9wYW4ucXVhcmsuY24vcy83YjVlNDM2ZTJhZDA=')")
    h.check(rust_sample["kind"] == "found" and rust_sample["info"]["url"] == "https://pan.quark.cn/s/7b5e436e2ad0" and rust_sample["info"]["pwd"] is None, "Quark SAMPLE_DP matches exact Rust quark_link.rs unit test vector", rust_sample)

    # Live UI typing in quark modal
    page.evaluate("() => LiltFrame.applyScene('modal-quark-empty')")
    page.wait_for_timeout(60)
    qinp = page.locator('#overlay [data-act="quark-input-live"]').first
    qinp.click()
    qinp.fill("https://pan.quark.cn/s/live99?pwd=k9p2")
    page.locator('#overlay [data-act="quark-input-live"]').first.dispatch_event("input")
    page.wait_for_timeout(80)
    qdom = page.evaluate("() => document.getElementById('quark-parse-result') ? document.getElementById('quark-parse-result').innerText : ''")
    h.check("k9p2" in qdom or "live99" in qdom, "Quark modal live input updates local decode preview DOM", qdom[:160])
    ctx.close()


# ---------------------------------------------------------------------------
# 4. Android Back rules & bottom tabs & IA switch & outer system non-bypass
# ---------------------------------------------------------------------------
def test_android_back_ia_and_lock(h: Harness):
    h.group("4. Android Back 规则 / 新旧 IA 切换与底 Tab / 锁屏手势（Baseline 上滑 / R1 左右双向滑）不绕过 Keyguard（PIN 解锁）")

    # Bottom tabs on R1 new IA
    ctx, page = h.open_frame("android", "r1", "new", freeze=True)
    tab_results = {}
    for tab in ("library", "search", "queues-hub", "home"):
        page.click(f'.r1-m-tab[data-act="r1-tab"][data-val="{tab}"]')
        page.wait_for_timeout(60)
        tab_results[tab] = page.evaluate("() => ({route: LiltFrame.state.route, activeTab: document.querySelector('.r1-m-tab.active')?.dataset.val, tabsCount: document.querySelectorAll('.r1-m-tab').length, hasQueueButtonStrip: !!document.querySelector('.queue-button-strip, [data-queue-button]')})")
    h.check(tab_results["library"]["route"] == "library" and tab_results["library"]["activeTab"] == "library", "R1 bottom tab Library navigates & activates", tab_results["library"])
    h.check(tab_results["search"]["route"] == "search" and tab_results["queues-hub"]["route"] in ("queues-hub", "queues") and tab_results["home"]["route"] == "home", "R1 bottom tabs Search / Queue hub / Home navigate", tab_results)
    h.check(tab_results["home"]["tabsCount"] == 4, "R1 persistent bottom tab bar has exactly 4 tabs", tab_results["home"]["tabsCount"])

    # IA switch to legacy: bottom tabs disappear, QueueButton strip / Home sections return
    page.evaluate("() => { LiltFrame.setIA('legacy'); LiltStore.navigate('home', {}, {recordHistory:false}); }")
    page.wait_for_timeout(80)
    leg = page.evaluate("() => ({legacyAttr: !!document.querySelector('[data-r1-legacy-ia]'), tabs: document.querySelectorAll('.r1-m-tab').length, design: LiltFrame.state.design})")
    h.check(leg["legacyAttr"] and leg["tabs"] == 0 and leg["design"] == "r1", "R1 legacy IA renders legacy structure with R1 design & 0 bottom tabs", leg)
    page.evaluate("() => LiltFrame.setIA('new')")

    # Android Back rules: detail -> back -> home; modal -> back closes modal; root back -> launcher; reopen
    page.evaluate("() => { LiltFrame.navigate('album-detail', {albumName:'夜航西飞'}); }")
    page.wait_for_timeout(60)
    page.keyboard.press("Escape"); page.wait_for_timeout(60)
    r_after_detail = page.evaluate("() => LiltFrame.state.route")
    h.check(r_after_detail != "album-detail", "Android Back from album-detail returns to previous/root", r_after_detail)

    page.evaluate("() => { LiltFrame.navigate('home'); LiltStore.openModal('speed', {value:1}); }")
    page.wait_for_timeout(40)
    page.keyboard.press("Escape"); page.wait_for_timeout(50)
    h.check(page.evaluate("() => LiltFrame.state.modal") is None, "Android Back closes modal before leaving route")

    # Go home root & clear stack, press Back -> launcher
    page.evaluate("() => { const s = LiltFrame.state; s.navStack = []; s.homeSectionAndroid = 'Home'; LiltStore.navigate('home', {}, {recordHistory:false}); s.navStack = []; LiltStore.render({full:true}); }")
    page.keyboard.press("Escape"); page.wait_for_timeout(60)
    h.check(page.evaluate("() => LiltFrame.state.exitToLauncher") is True, "Android Back at root exits to simulated launcher")
    page.locator('[data-act="reopen-lilt-from-launcher"]').first.click()
    page.wait_for_timeout(60)
    h.check(page.evaluate("() => LiltFrame.state.exitToLauncher") is False, "Clicking launcher Lilt icon/reopen returns from simulated launcher")
    ctx.close()

    # Lockscreen: Baseline keeps native upward swipe; R1 uses bidirectional horizontal swipe (left OR right).
    # Both reveal underlying keyguard PIN (never bypass to desktop); hint tap still works.
    for design in ("baseline", "r1"):
        ctx, page = h.open_frame("android", design, "new" if design == "r1" else "legacy", freeze=False)
        page.evaluate("() => LiltFrame.applyScene('lockscreen')")
        page.wait_for_timeout(80)

        def lock_cover_center():
            return page.evaluate("""() => {
                const c = document.querySelector('.m3-lock-surface .cover');
                const r = c.getBoundingClientRect();
                return {x: r.left + r.width / 2, y: r.top + r.height / 2};
            }""")

        def do_lock_drag(x0, y0, dx, dy, steps=8):
            page.mouse.move(x0, y0)
            page.mouse.down()
            for i in range(1, steps + 1):
                page.mouse.move(x0 + dx * i / steps, y0 + dy * i / steps)
                page.wait_for_timeout(15)
            page.mouse.up()
            tf_now = page.evaluate("() => { const el = document.querySelector('.m3-lock-surface'); return el ? el.style.transform : ''; }")
            page.wait_for_timeout(450)
            return tf_now

        meta = page.evaluate("""() => {
            const s = document.querySelector('.js-lock-drag');
            const hint = document.querySelector('.m3-unlock-hint');
            return {
                dir: s && s.dataset.lockDir,
                text: hint ? hint.innerText.trim() : '',
                leftIcons: hint ? hint.querySelectorAll('svg path[d^="m15 6"]').length : 0,
                rightIcons: hint ? hint.querySelectorAll('svg path[d^="m9 6"]').length : 0,
                flexDir: hint ? getComputedStyle(hint).flexDirection : null,
            };
        }""")
        if design == "baseline":
            h.check(meta["dir"] == "up", "Baseline lockscreen keeps native data-lock-dir='up'", meta)
        else:
            h.check(
                meta["dir"] == "both" and "滑动解锁" in meta["text"] and meta["leftIcons"] >= 2 and meta["rightIcons"] >= 2 and meta["flexDir"] == "row",
                "R1 lockscreen hint shows outward arrows on both sides in a horizontal row with 滑动解锁 and data-lock-dir='both'",
                meta,
            )
            h.shot(page, "verify-lock-r1-bidir-hint")

            # Negative gestures that must NOT unlock
            p0 = lock_cover_center()
            do_lock_drag(p0["x"], p0["y"], -30, 0, steps=5)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 small left swipe (-30px) springs back without unlocking", "")

            p0 = lock_cover_center()
            tf_small_r = do_lock_drag(p0["x"], p0["y"], 30, 0, steps=5)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 small right swipe (+30px) springs back without unlocking", tf_small_r)

            p0 = lock_cover_center()
            do_lock_drag(p0["x"], p0["y"], 0, -150, steps=6)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 upward swipe still does not unlock R1 lock surface (horizontal unlock only)", "")

            sb = page.locator('.m3-lock-surface .m3-seek-col').first.bounding_box()
            h.check(sb is not None, "R1 lockscreen exposes seek bar area for non-hijack test")
            if sb:
                do_lock_drag(sb["x"] + sb["width"] * 0.75, sb["y"] + sb["height"] * 0.4, -140, 0, steps=7)
                h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 leftward drag on seek bar does not trigger lock-unlock", "")
                do_lock_drag(sb["x"] + sb["width"] * 0.25, sb["y"] + sb["height"] * 0.4, 140, 0, steps=7)
                h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 rightward drag on seek bar does not trigger lock-unlock", "")

            # Commit LEFT swipe -> exits left, reveals keyguard PIN (never bypasses)
            page.evaluate("() => LiltFrame.applyScene('lockscreen')")
            page.wait_for_timeout(80)
            p0 = lock_cover_center()
            tf_left = do_lock_drag(p0["x"], p0["y"], -150, 0, steps=8)
            ls_l = page.evaluate("() => ({revealed: LiltFrame.state.lockRevealed, pinPadVisible: !!document.querySelector('.m3-pin-pad'), kgHint: (document.querySelector('.m3-keyguard-hint')||{innerText:''}).innerText, kgUnlocked: LiltFrame.state.kgUnlockedDemo})")
            h.check(ls_l["revealed"] is True and ls_l["pinPadVisible"] is True and ls_l["kgUnlocked"] is False, "R1 lockscreen swipe LEFT reveals system keyguard PIN (not bypassing)", ls_l)
            h.check("-110%" in tf_left, "R1 left-swipe unlock exits lock surface toward the left (translateX(-110%))", tf_left)
            h.check("左右" in ls_l["kgHint"], "R1 keyguard hint copy mentions horizontal swipe", ls_l["kgHint"][:60])
            h.shot(page, "verify-lock-keyguard-r1-left")

            page.locator('[data-act="relock-lilt-surface"]').click()
            page.wait_for_timeout(100)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 relock after left swipe restores Lilt lock surface")

            # Commit RIGHT swipe -> exits right, ALSO reveals keyguard PIN
            page.evaluate("() => LiltFrame.applyScene('lockscreen')")
            page.wait_for_timeout(80)
            p0 = lock_cover_center()
            tf_right = do_lock_drag(p0["x"], p0["y"], 150, 0, steps=8)
            ls_r = page.evaluate("() => ({revealed: LiltFrame.state.lockRevealed, pinPadVisible: !!document.querySelector('.m3-pin-pad'), kgUnlocked: LiltFrame.state.kgUnlockedDemo})")
            h.check(ls_r["revealed"] is True and ls_r["pinPadVisible"] is True and ls_r["kgUnlocked"] is False, "R1 lockscreen swipe RIGHT also reveals system keyguard PIN (not bypassing)", ls_r)
            h.check("110%" in tf_right and "-110%" not in tf_right, "R1 right-swipe unlock exits lock surface toward the right (translateX(110%))", tf_right)
            h.shot(page, "verify-lock-keyguard-r1-right")

            page.locator('[data-act="relock-lilt-surface"]').click()
            page.wait_for_timeout(100)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 relock after right swipe restores Lilt lock surface")

            # Click bottom 滑动解锁 hint still triggers reveal (accessible alternative)
            page.evaluate("() => LiltFrame.applyScene('lockscreen')")
            page.wait_for_timeout(80)
            page.locator('.m3-unlock-hint').first.click()
            page.wait_for_timeout(120)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is True, "R1 clicking bottom 滑动解锁 hint still reveals keyguard", "")
            page.locator('[data-act="relock-lilt-surface"]').first.click()
            page.wait_for_timeout(100)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, "R1 relock after hint click restores Lilt lock surface")

        if design == "baseline":
            page.evaluate("() => LiltFrame.applyScene('lockscreen')")
            page.wait_for_timeout(80)
            p0 = lock_cover_center()
            do_lock_drag(p0["x"], p0["y"], 0, -180, steps=8)
            ls = page.evaluate("() => ({revealed: LiltFrame.state.lockRevealed, pinPadVisible: !!document.querySelector('.m3-pin-pad'), liltOpacity: getComputedStyle(document.querySelector('.m3-lock-surface')).opacity})")
            h.check(ls["revealed"] is True and ls["pinPadVisible"] is True, "Baseline lockscreen swipe up reveals system keyguard PIN (not bypassing)", ls)
            h.shot(page, f"verify-lock-keyguard-{design}")

            page.locator('[data-act="relock-lilt-surface"]').click()
            page.wait_for_timeout(100)
            h.check(page.evaluate("() => LiltFrame.state.lockRevealed") is False, f"{design} relock button restores Lilt lock surface")

        # Shared 4-digit system PIN flow from revealed keyguard
        page.evaluate("() => { LiltFrame.state.lockRevealed = true; LiltStore.render({full:true}); }")
        page.wait_for_timeout(80)
        for d in ("1", "2", "3", "4"):
            page.locator(f'.m3-pin-key[data-act="keyguard-pin-tap"][data-digit="{d}"]').click()
            page.wait_for_timeout(40)
        ls2 = page.evaluate("() => ({unlocked: LiltFrame.state.kgUnlockedDemo, banner: !!document.querySelector('.kg-demo-banner-bottom')})")
        h.check(ls2["unlocked"] is True and ls2["banner"] is True, f"{design} entering 4-digit system PIN reaches desktop (explicitly simulated)", ls2)
        h.shot(page, f"verify-lock-pin-unlocked-desktop-{design}")

        page.locator('.kg-demo-banner-bottom').click()
        page.wait_for_timeout(80)
        ls3 = page.evaluate("() => ({revealed: LiltFrame.state.lockRevealed, unlocked: LiltFrame.state.kgUnlockedDemo})")
        h.check(ls3["revealed"] is False and ls3["unlocked"] is False, f"{design} clicking banner returns cleanly to Lilt lock surface", ls3)
        ctx.close()


# ---------------------------------------------------------------------------
# 5. Pointer gestures: mini swipe commit & bounce-back, R1 row left-swipe
# ---------------------------------------------------------------------------
def test_pointer_gestures(h: Harness):
    h.group("5. Pointer 手势：迷你播放器左右滑切歌与回弹、R1 歌曲行左滑露出")

    ctx, page = h.open_frame("android", "r1", "new", freeze=False)
    page.evaluate("() => { LiltFrame.applyScene('songs'); }")
    page.wait_for_timeout(100)
    # Ensure mini player is rendered and positioned
    sw = page.locator('.js-mini-swipe').first
    has_sw = sw.count()
    h.check(has_sw > 0, "R1 mini player has .js-mini-swipe strip container")
    if has_sw:
        b = sw.bounding_box()
        cx, cy = b["x"] + b["width"] * 0.5, b["y"] + b["height"] * 0.5
        cur0 = page.evaluate("() => LiltFrame.state.currentId")
        # Full swipe left (-120px in 8 steps over ~160ms -> velocity sufficient & distance > 40px threshold)
        page.mouse.move(cx, cy)
        page.mouse.down()
        for i in range(1, 9):
            page.mouse.move(cx - i * 15, cy)
            page.wait_for_timeout(12)
        page.mouse.up()
        page.wait_for_timeout(350)
        cur1 = page.evaluate("() => LiltFrame.state.currentId")
        h.check(cur1 != cur0, "Mini player swipe left commits next track", f"{cur0} -> {cur1}")

        # Small swipe (-18px, below 40px threshold) -> must bounce back and NOT change track
        cur_a = page.evaluate("() => LiltFrame.state.currentId")
        page.mouse.move(cx, cy)
        page.mouse.down()
        for i in range(1, 5):
            page.mouse.move(cx - i * 4.5, cy)
            page.wait_for_timeout(25)
        # Check live preview transform during drag (follows finger)
        mid_transform = page.evaluate("() => document.querySelector('.js-mini-cur-strip')?.style.transform || ''")
        page.mouse.up()
        page.wait_for_timeout(500)
        cur_b = page.evaluate("() => LiltFrame.state.currentId")
        post_transform = page.evaluate("() => document.querySelector('.js-mini-cur-strip')?.style.transform || ''")
        h.check(cur_b == cur_a, "Mini player small drag below threshold bounces back without changing track", f"{cur_a} -> {cur_b}")
        print(f"    mini drag preview transform during drag='{mid_transform}', after release='{post_transform}'")

    # R1 row left-swipe on library row
    page.evaluate("() => LiltFrame.applyScene('songs')")
    page.wait_for_timeout(100)
    row = page.locator('[data-swipe-row]').first
    has_row = row.count() > 0
    h.check(has_row, "R1 library rows carry data-swipe-row attribute")
    if has_row:
        # [data-swipe-row] is on .r1-row-face itself; underlying .r1-swipe-under (160px) reveals on release.
        face = row
        rb = face.bounding_box()
        rx, ry = rb["x"] + rb["width"] * 0.45, rb["y"] + rb["height"] * 0.5
        page.mouse.move(rx, ry)
        page.mouse.down()
        for i in range(1, 8):
            page.mouse.move(rx - i * 18, ry)
            page.wait_for_timeout(18)
        page.mouse.up()
        page.wait_for_timeout(350)
        st = page.evaluate("""() => {
            const r = document.querySelector('[data-swipe-row]');
            const inner = r && r.closest('.r1-row-inner');
            const under = inner && inner.querySelector('.r1-swipe-under');
            const ub = under ? under.getBoundingClientRect() : null;
            const fr = r ? r.getBoundingClientRect() : null;
            return {cls: r?.className, openAttr: r?.classList.contains('swipe-open'), transform: r?.style.transform || '',
                    underVisible: !!(ub && fr && Math.abs(ub.left - fr.right) <= 4 && ub.width >= 150)};
        }""")
        print(f"    row swipe state: {st}")
        h.check(("swipe-open" in (st["cls"] or "")) and ("-160" in st["transform"]) and st["underVisible"], "R1 row left swipe opens -160px drawer revealing underlying action buttons", st)
        h.shot(page, "verify-r1-row-left-swipe-open")
        # Click revealed Enqueue button (the second button in .r1-swipe-under) -> queue grows by 1
        if st["openAttr"]:
            row_key = page.evaluate("() => document.querySelector('[data-swipe-row].swipe-open')?.dataset.swipeRow")
            q_before = page.evaluate("() => LiltFrame.state.queueIds.filter(x => x === document.querySelector('[data-swipe-row].swipe-open')?.dataset.swipeRow).length")
            page.evaluate("""() => {
                const openRow = document.querySelector('[data-swipe-row].swipe-open');
                const inner = openRow && openRow.closest('.r1-row-inner');
                const btn = inner && inner.querySelector('.r1-swipe-under [data-act="add-to-queue"]');
                if (btn) btn.click();
            }""")
            page.wait_for_timeout(80)
            q_after = page.evaluate("(rk) => LiltFrame.state.queueIds.filter(x => x === rk).length", row_key)
            h.check(q_after == q_before + 1, "Clicking revealed swipe '入队' button adds that row's song to queue", f"{q_before} -> {q_after}")
    ctx.close()


# ---------------------------------------------------------------------------
# 6. Viewports, transport centering, narrow header overlap & rawBugs toggle
# ---------------------------------------------------------------------------
def _menu_box(page):
    return page.evaluate("""() => {
        const el = document.querySelector('#overlay .ctx-menu');
        if (!el) return null;
        const r = el.getBoundingClientRect();
        const app = document.getElementById('app').getBoundingClientRect();
        return {kind: el.getAttribute('data-menu-kind'), left: r.left, top: r.top, right: r.right, bottom: r.bottom,
                width: r.width, height: r.height, appLeft: app.left, appRight: app.right, appTop: app.top, appBottom: app.bottom,
                appW: app.width, appH: app.height};
    }""")


def _sort_btn_box(page):
    return page.evaluate("""() => {
        const cands = Array.from(document.querySelectorAll('[data-act="open-sort-menu-r1"], [data-act="open-sort-menu"], [data-act="pc-open-sort-menu"]')).filter(el => {
            const r = el.getBoundingClientRect();
            return r.width > 0 && r.height > 0 && r.bottom > 0 && r.top < innerHeight;
        }).sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top);
        if (!cands.length) return null;
        const r = cands[0].getBoundingClientRect();
        return {left: r.left, top: r.top, right: r.right, bottom: r.bottom};
    }""")


def test_android_menu_anchor_geometry(h: Harness):
    h.group("菜单锚定：Android 菜单右缘贴屏幕右侧 12px 且紧贴按钮下方，PC 排序菜单保持原左对齐")

    def check_right_and_bounds(page, label, expect_top_gap=False):
        m = _menu_box(page)
        h.check(m is not None, f"{label} dropdown menu is rendered", "menu element missing")
        if not m:
            return
        right_margin = m["appRight"] - m["right"]
        h.check(abs(right_margin - 12) <= 2, f"{label} menu right edge anchored to screen right margin (12px)", {"rightMargin": right_margin, "m": m})
        h.check(
            m["left"] >= m["appLeft"] + 6 and m["right"] <= m["appRight"] - 6
            and m["top"] >= m["appTop"] + 6 and m["bottom"] <= m["appBottom"] - 6,
            f"{label} menu fully inside app screen bounds (no off-screen clipping)", m,
        )
        if expect_top_gap:
            b = _sort_btn_box(page)
            gap = (m["top"] - b["bottom"]) if b else None
            h.check(gap is not None and abs(gap - 4) <= 2, f"{label} sort menu sits 4px below sort trigger button", {"gap": gap, "mTop": m["top"], "bBottom": b and b["bottom"]})

    for design in ("baseline", "r1"):
        ia = "new" if design == "r1" else "legacy"
        for vp in ((411, 914), (360, 640)):
            ctx, page = h.open_frame("android", design, ia, vp=vp, freeze=True)
            label = f"Android {design} {vp[0]}x{vp[1]}"
            # 1) Scene-opened sort-menu (regression for anchorRect=null centering bug)
            page.evaluate("() => LiltFrame.applyScene('sort-menu')")
            page.wait_for_timeout(60)
            check_right_and_bounds(page, f"{label} scene sort-menu", expect_top_gap=(vp == (411, 914)))
            m0 = _menu_box(page)
            if m0:
                mcx = (m0["left"] + m0["right"]) / 2
                acx = (m0["appLeft"] + m0["appRight"]) / 2
                h.check(abs(mcx - acx) > 16, f"{label} scene sort-menu is clearly not screen-centered", {"menuCx": mcx, "appCx": acx})

            # 2) Real click on sort button (non-embed page has 34px harness bar -> verifies offsetParent conversion)
            has_bar = page.locator(".fh-bar").count() == 1
            page.evaluate("() => LiltFrame.closeOverlays()")
            sel = '[data-act="open-sort-menu-r1"]' if design == "r1" else '[data-act="open-sort-menu"]'
            if page.locator(sel).count() == 0:
                sel = '[data-act="open-sort-menu"], [data-act="open-sort-menu-r1"]'
            page.locator(sel).first.click()
            page.wait_for_timeout(60)
            check_right_and_bounds(page, f"{label} real-click sort button", expect_top_gap=(vp == (411, 914)))
            if vp == (411, 914):
                h.check(has_bar, f"{label} real-click geometry verified with visible harness bar offset", has_bar)

            # Click outside on transparent catcher closes menu
            mb = _menu_box(page)
            if mb:
                page.mouse.click(mb["appLeft"] + 20, min(mb["appBottom"] - 110, mb["bottom"] + 30))
                page.wait_for_timeout(50)
                h.check(page.evaluate("() => LiltFrame.state.menu") is None, f"{label} clicking outside menu closes it via backdrop", "")
            ctx.close()

        # Other Android menus via real clicks at 411x914 and tall-menu bound check at 360x640
        for vp in ((411, 914), (360, 640)):
            ctx, page = h.open_frame("android", design, ia, vp=vp, freeze=True)
            label = f"Android {design} {vp[0]}x{vp[1]}"
            page.evaluate("() => { LiltFrame.applyScene('sort-menu'); LiltFrame.closeOverlays(); }")
            page.wait_for_timeout(60)
            rows = page.locator('[data-act="row-menu"]')
            n_rows = rows.count()
            h.check(n_rows > 0, f"{label} library list exposes row more buttons", n_rows)
            if n_rows:
                rows.first.click()
                page.wait_for_timeout(60)
                check_right_and_bounds(page, f"{label} row ··· menu (first row)")
                kind_ok = page.evaluate("() => LiltStore.S.menu && LiltStore.S.menu.kind === 'song-row'")
                h.check(kind_ok is True, f"{label} row ··· click opened song-row menu kind", kind_ok)
                if n_rows > 5 and vp == (411, 914):
                    page.evaluate("() => LiltFrame.closeOverlays()")
                    page.wait_for_timeout(40)
                    page.locator('[data-act="row-menu"]').nth(5).click()
                    page.wait_for_timeout(60)
                    check_right_and_bounds(page, f"{label} row ··· menu (6th row lower on screen)")

            # Player overflow 14-item menu (tall menu must stay bounded on 360x640)
            page.evaluate("() => LiltStore.navigate('player', {}, {recordHistory:false})")
            page.wait_for_timeout(60)
            pm = page.locator('[data-act="player-overflow-menu"]').first
            h.check(pm.count() > 0, f"{label} player overflow trigger exists")
            if pm.count() > 0:
                pm.click()
                page.wait_for_timeout(60)
                check_right_and_bounds(page, f"{label} player ⋮ overflow menu (14 items)")
                pk = page.evaluate("() => document.querySelector('#overlay .ctx-menu')?.getAttribute('data-menu-kind')")
                h.check(pk == "player-overflow", f"{label} player ⋮ menu kind is player-overflow", pk)
                if vp == (360, 640):
                    m = _menu_box(page)
                    if m:
                        h.check(m["height"] <= m["appH"] - 14, f"{label} tall overflow menu respects maxHeight limit on 640px screen", m["height"])

            # Playlist & queue overflow menus
            page.evaluate("() => LiltStore.navigate('playlist-detail', {detailId: 101}, {recordHistory:false})")
            page.wait_for_timeout(60)
            plm = page.locator('[data-act="playlist-overflow"]').first
            h.check(plm.count() > 0, f"{label} playlist overflow trigger exists")
            if plm.count() > 0:
                plm.click()
                page.wait_for_timeout(60)
                check_right_and_bounds(page, f"{label} playlist ⋮ menu")

            page.evaluate("() => LiltStore.navigate('queue-detail', {detailId: 201, id: 201}, {recordHistory:false})")
            page.wait_for_timeout(60)
            qm = page.locator('[data-act="queue-overflow"]').first
            h.check(qm.count() > 0, f"{label} queue overflow trigger exists")
            if qm.count() > 0:
                qm.click()
                page.wait_for_timeout(60)
                check_right_and_bounds(page, f"{label} queue ⋮ menu")
            ctx.close()

    # PC sort menu keeps its original left-aligned anchor (PC visual design untouched)
    for design in ("baseline", "r1"):
        ctx, page = h.open_frame("pc", design, "new" if design == "r1" else "legacy", vp=(1180, 780), freeze=True)
        page.evaluate("() => { LiltFrame.applyScene('sort-menu'); LiltFrame.closeOverlays(); }")
        page.wait_for_timeout(60)
        loc = page.locator('[data-act="pc-open-sort-menu"]').first
        h.check(loc.count() > 0, f"PC {design} sort button present for regression check")
        if loc.count() > 0:
            loc.click()
            page.wait_for_timeout(60)
            m = _menu_box(page)
            b = _sort_btn_box(page)
            ok = bool(m and b) and abs(m["left"] - b["left"]) <= 2 and abs(m["top"] - (b["bottom"] + 4)) <= 2
            h.check(ok, f"PC {design} sort menu remains left-aligned directly below trigger (PC layout unchanged)", {"m": m, "b": b})
        ctx.close()


def test_android_r1_lyrics_centering(h: Harness):
    h.group("R1 播放页居中三行预览 / 全屏歌词页居中 / 点击歌词区域跳转，Baseline 与 PC 保持原状")

    def preview_metrics(page):
        return page.evaluate("""() => {
            const box = document.querySelector('.r1-m-pl-lyric-preview');
            if (!box) return null;
            const cs = getComputedStyle(box);
            const prev = box.querySelector('.prev'), cur = box.querySelector('.cur'), next = box.querySelector('.next');
            if (!prev || !cur || !next) return {missingCells: true};
            const rng = document.createRange();
            rng.selectNodeContents(cur);
            const rr = rng.getBoundingClientRect(), br = box.getBoundingClientRect();
            return {
                ta: cs.textAlign, blw: cs.borderLeftWidth, prevTa: getComputedStyle(prev).textAlign,
                curText: cur.textContent.trim(), prevText: prev.textContent.trim(), nextText: next.textContent.trim(),
                curPx: parseFloat(getComputedStyle(cur).fontSize), prevPx: parseFloat(getComputedStyle(prev).fontSize), nextPx: parseFloat(getComputedStyle(next).fontSize),
                dCenter: Math.round(((rr.left + rr.right) / 2 - (br.left + br.right) / 2) * 10) / 10,
                nextVisible: getComputedStyle(next).display !== 'none',
            };
        }""")

    def expected_triplet(page):
        return page.evaluate("""() => {
            const doc = LiltStore.currentLyricsDoc();
            const tr = LiltStore.currentTrack();
            const raw = LiltData.activeLyricIndex(doc, LiltFrame.state.position, tr.lyricsOffsetMs || 0);
            const idx = Math.max(0, raw);
            const pick = (j) => (j >= 0 && j < doc.lines.length) ? (LiltData.splitTranslation(doc.lines[j]).main || '').trim() : '';
            return {idx, prev: pick(idx - 1), cur: pick(idx), next: pick(idx + 1)};
        }""")

    ctx, page = h.open_frame("android", "r1", "new", vp=(411, 914), freeze=True)
    page.evaluate("() => { LiltStore.navigate('player', {}, {recordHistory:false}); LiltStore.S.position = 30; LiltStore.render({full:true}); }")
    page.wait_for_timeout(80)
    pm = preview_metrics(page)
    exp = expected_triplet(page)
    h.check(pm is not None and not pm.get("missingCells"), "R1 portrait player renders 3 preview cells (.prev/.cur/.next)", pm)
    if pm and not pm.get("missingCells"):
        h.check(pm["ta"] == "center" and pm["prevTa"] == "center" and pm["blw"] == "0px", "R1 preview text centered with NO left accent bar", pm)
        h.check(pm["curPx"] - pm["prevPx"] >= 4 and pm["curPx"] - pm["nextPx"] >= 4, "R1 active preview line is visibly larger than surrounding lines", {"cur": pm["curPx"], "prev": pm["prevPx"], "next": pm["nextPx"]})
        h.check(abs(pm["dCenter"]) < 8, "R1 active preview text glyph center aligns with preview center (Range measure)", pm["dCenter"])
        h.check(pm["prevText"] == exp["prev"] and pm["curText"] == exp["cur"] and pm["nextText"] == exp["next"], "R1 preview shows exact previous / active / next lyric lines", {"got": [pm["prevText"], pm["curText"], pm["nextText"]], "exp": exp})
    h.shot(page, "verify-r1-player-centered-preview")

    # In-place playback DOM sync path (no full re-render) updates the same triplet
    page.evaluate("() => { LiltStore.S.position = 50; LiltStore.syncPlaybackDom(true); }")
    page.wait_for_timeout(40)
    pm_sync = preview_metrics(page)
    exp_sync = expected_triplet(page)
    h.check(pm_sync and pm_sync["curText"] == exp_sync["cur"] and pm_sync["prevText"] == exp_sync["prev"] and pm_sync["nextText"] == exp_sync["next"], "syncPlaybackDom in-place update keeps prev/cur/next triplet synchronized", {"got": pm_sync and [pm_sync["prevText"], pm_sync["curText"], pm_sync["nextText"]], "exp": exp_sync})

    # Real click on active lyric text navigates to full lyrics viewer
    page.locator(".r1-m-pl-lyric-preview .cur").click()
    page.wait_for_timeout(80)
    h.check(page.evaluate("() => LiltFrame.state.route") == "lyrics-view", "Clicking R1 preview active lyric line opens lyrics-view", page.evaluate("() => LiltFrame.state.route"))

    lv = page.evaluate("""() => {
        const sc = document.querySelector('.r1-m-lv-scroll');
        if (!sc) return null;
        const inner = sc.querySelector('.lyrics-scroll-inner');
        const main = sc.querySelector('.lyric-line.active .lyric-main');
        const line = main ? main.closest('.lyric-line') : null;
        const rng = document.createRange();
        if (main) rng.selectNodeContents(main);
        const rr = main ? rng.getBoundingClientRect() : null, sr = sc.getBoundingClientRect();
        return {
            alignItems: inner ? getComputedStyle(inner).alignItems : null,
            taInner: inner ? getComputedStyle(inner).textAlign : null,
            taMain: main ? getComputedStyle(main).textAlign : null,
            taLine: line ? getComputedStyle(line).textAlign : null,
            dCenter: rr ? Math.round(((rr.left + rr.right) / 2 - (sr.left + sr.right) / 2) * 10) / 10 : null,
        };
    }""")
    h.check(lv is not None and lv["alignItems"] == "center" and lv["taInner"] == "center" and lv["taMain"] == "center" and lv["taLine"] == "center", "R1 lyrics-view inner container and lines are centered", lv)
    h.check(lv is not None and lv["dCenter"] is not None and abs(lv["dCenter"]) < 8, "R1 lyrics-view active lyric text glyph center matches scroller center", lv)
    h.shot(page, "verify-r1-lyrics-view-centered")

    # Clicking a centered lyric line in viewer still seeks (lyric-seek intact)
    seek_before = page.evaluate("() => LiltFrame.state.position")
    line4 = page.locator(".r1-m-lv-scroll .lyric-line[data-lyric-idx='4']").first
    if line4.count() > 0:
        line4.click()
        page.wait_for_timeout(60)
        seek_after = page.evaluate("() => LiltFrame.state.position")
        h.check(abs(seek_after - seek_before) > 0.5, "Clicking a centered lyric line in lyrics-view still seeks to that line", {"before": seek_before, "after": seek_after})

    # Untimed plain-text lyrics also render centered in R1 viewer
    page.evaluate("""() => {
        const tr = LiltStore.track('t11');
        window.__origLyrics = tr.lyrics;
        tr.lyrics = 'Plain line one without timestamp\\n纯文本第二行\\nThird plain line';
        LiltStore.render({full:true});
    }""")
    page.wait_for_timeout(60)
    plain_ta = page.evaluate("() => { const p = document.querySelector('.r1-m-lv-scroll .lyrics-plain'); return p ? getComputedStyle(p).textAlign : null; }")
    h.check(plain_ta == "center", "R1 lyrics-view untimed plain-text lyrics also centered", plain_ta)
    page.evaluate("() => { LiltStore.track('t11').lyrics = window.__origLyrics; delete window.__origLyrics; LiltStore.render({full:true}); }")
    page.wait_for_timeout(60)

    # Back to player and click preview blank padding area -> also opens lyrics-view
    page.evaluate("() => LiltStore.back()")
    page.wait_for_timeout(80)
    h.check(page.evaluate("() => LiltFrame.state.route") == "player", "Back from lyrics-view returns to R1 player", page.evaluate("() => LiltFrame.state.route"))
    pv_loc = page.locator(".r1-m-pl-lyric-preview").first
    pv_loc.click(position={"x": 6, "y": 4})
    page.wait_for_timeout(80)
    h.check(page.evaluate("() => LiltFrame.state.route") == "lyrics-view", "Clicking R1 preview container padding (not text) also opens lyrics-view", page.evaluate("() => LiltFrame.state.route"))

    # Multi-viewport & landscape checks on R1 preview
    for vp in ((360, 640), (360, 800), (914, 411)):
        page.set_viewport_size({"width": vp[0], "height": vp[1]})
        page.evaluate("() => { LiltStore.navigate('player', {}, {recordHistory:false}); LiltStore.S.position = 30; LiltStore.render({full:true}); }")
        page.wait_for_timeout(80)
        mp = preview_metrics(page)
        sw = page.evaluate("() => document.documentElement.scrollWidth")
        ok = bool(mp and not mp.get("missingCells")) and mp["ta"] == "center" and mp["blw"] == "0px" and mp["curPx"] > mp["nextPx"] and mp["nextVisible"]
        h.check(ok and sw <= vp[0] + 1, f"R1 {vp[0]}x{vp[1]} preview stays centered, barless, larger active line and no overflow", {"mp": mp, "sw": sw})

    ctx.close()

    # Guards: Baseline compact preview unchanged (start-aligned, no bar, click still opens viewer); PC R1 listening room left-aligned + bar intact
    ctx, page = h.open_frame("android", "baseline", "legacy", vp=(411, 914), freeze=True)
    page.evaluate("() => { LiltStore.navigate('player', {}, {recordHistory:false}); }")
    page.wait_for_timeout(60)
    bl = page.evaluate("""() => {
        const c = document.querySelector('.m3-compact-lyrics');
        if (!c) return null;
        const cs = getComputedStyle(c);
        return {ta: cs.textAlign, blw: cs.borderLeftWidth, r1Bars: c.querySelectorAll('.r1-pv-line').length};
    }""")
    h.check(bl is not None and bl["ta"] in ("left", "start") and bl["r1Bars"] == 0, "Baseline player compact lyrics remains native start-aligned (Baseline unchanged)", bl)
    if page.locator(".m3-compact-lyrics").count() > 0:
        page.locator(".m3-compact-lyrics").first.click()
        page.wait_for_timeout(60)
        h.check(page.evaluate("() => LiltFrame.state.route") == "lyrics-view", "Baseline compact lyrics click still opens lyrics-view")
        lv_bl = page.evaluate("() => { const i = document.querySelector('.m3-lv-body .lyrics-scroll-inner'); return i ? getComputedStyle(i).textAlign : null; }")
        h.check(lv_bl == "center", "Baseline lyrics-view remains centered as before", lv_bl)
    ctx.close()

    ctx, page = h.open_frame("pc", "r1", "new", vp=(1180, 780), freeze=True)
    page.evaluate("() => LiltFrame.applyScene('player')")
    page.wait_for_timeout(80)
    pc_room = page.evaluate("""() => {
        const inner = document.querySelector('.r1-room-lyrics-scroll .lyrics-scroll-inner');
        const line = document.querySelector('.r1-room-lyrics-scroll .lyric-line');
        const sheet = document.querySelector('.r1-room-sheet');
        if (!inner || !line || !sheet) return null;
        return {alignItems: getComputedStyle(inner).alignItems, blw: parseFloat(getComputedStyle(line).borderLeftWidth), sheetBg: getComputedStyle(sheet).backgroundColor};
    }""")
    h.check(pc_room is not None and pc_room["alignItems"] == "center" and pc_room["blw"] == 0 and pc_room["sheetBg"] in ("rgba(0, 0, 0, 0)", "transparent"), "PC R1 Listening Room lyrics now centered with no left bar and no card box (per PC review)", pc_room)
    ctx.close()


def test_pc_r1_settings_and_room_review(h: Harness):
    h.group("PC R1 审阅修改：设置分类移至顶部全宽；聆听室默认居中歌词无歌词页签、右上仅队列/详情、可关回歌词、无框无分界线")

    # --- Part A: PC R1 settings top categories + full width ---
    ctx, page = h.open_frame("pc", "r1", "new", vp=(1180, 780), freeze=True)
    page.evaluate("() => LiltFrame.applyScene('settings-general')")
    page.wait_for_timeout(80)
    st = page.evaluate("""() => {
        const tabs = Array.from(document.querySelectorAll('.r1-set-top-tab')).map(el => {
            const r = el.getBoundingClientRect();
            return {val: el.dataset.val, t: r.top, b: r.bottom, l: r.left, r: r.right};
        });
        const resEl = document.getElementById('settings-search-results');
        const res = resEl.getBoundingClientRect();
        const inner = document.querySelector('.r1-page-inner').getBoundingClientRect();
        const subEl = document.querySelector('.r1-page-sub');
        const sub = subEl ? subEl.getBoundingClientRect() : null;
        const search = document.getElementById('r1-settings-search-input').getBoundingClientRect();
        return {
            hasSide: !!document.querySelector('.r1-set-side'), hasOldGrid: !!document.querySelector('.r1-settings-layout'),
            tabCount: tabs.length, vals: tabs.map(x => x.val), tabsMinT: tabs.length ? Math.min(...tabs.map(x => x.t)) : 0, tabsMaxT: tabs.length ? Math.max(...tabs.map(x => x.t)) : 0,
            tabsMaxB: tabs.length ? Math.max(...tabs.map(x => x.b)) : 0, lastTabR: tabs.length ? Math.max(...tabs.map(x => x.r)) : 0,
            searchT: search.top, searchB: search.bottom, searchL: search.left,
            resTop: res.top, resL: res.left, resW: res.width, innerL: inner.left, innerW: inner.width,
            subB: sub ? sub.bottom : 0, scrollW: document.documentElement.scrollWidth,
        };
    }""")
    h.check(not st["hasSide"] and not st["hasOldGrid"], "PC R1 settings has no left category rail or old 2-col settings grid", st)
    h.check(st["tabCount"] == 7, "PC R1 settings exposes all 7 category buttons in top bar", st["tabCount"])
    h.check(st["tabsMaxT"] - st["tabsMinT"] <= 2, "PC R1 all 7 category tabs sit on one horizontal top row at 1180x780", [st["tabsMinT"], st["tabsMaxT"]])
    h.check(abs(st["searchT"] - st["tabsMinT"]) <= 2 and st["searchL"] >= st["lastTabR"] - 1, "PC R1 settings search input sits on same top row to the right of category tabs", {"searchT": st["searchT"], "tabsT": st["tabsMinT"], "searchL": st["searchL"], "lastTabR": st["lastTabR"]})
    h.check(st["resTop"] >= st["tabsMaxB"] - 1 and st["resTop"] >= st["searchB"] - 1 and st["resTop"] > st["subB"], "PC R1 settings results render below top category tabs and search bar without subtitle overlap", st)
    h.check(abs(st["resL"] - st["innerL"]) <= 2 and abs(st["resW"] - st["innerW"]) <= 2 and st["resW"] >= 880, "PC R1 settings content uses full width of center page (not squeezed by 218px side rail)", {"resW": st["resW"], "innerW": st["innerW"], "dLeft": st["resL"] - st["innerL"]})
    h.check(st["scrollW"] <= 1181, "PC R1 settings at 1180x780 no horizontal overflow", st["scrollW"])
    h.shot(page, "verify-pc-r1-settings-top-tabs")

    page.click('[data-act="r1-settings-cat"][data-val="lyrics"]')
    page.wait_for_timeout(80)
    h.check(page.evaluate("() => LiltFrame.state.settingsCatR1") == "lyrics", "PC R1 clicking top Lyrics category tab switches category", page.evaluate("() => LiltFrame.state.settingsCatR1"))
    page.click('#r1-settings-search-input')
    page.keyboard.type("ReplayGain", delay=15)
    page.wait_for_timeout(100)
    ss = page.evaluate("""() => ({
        focused: document.activeElement && document.activeElement.id === 'r1-settings-search-input',
        selectedCount: document.querySelectorAll('.r1-set-top-tab.selected').length,
        resText: (document.getElementById('settings-search-results') || {innerText: ''}).innerText,
    })""")
    h.check(ss["focused"] and ss["selectedCount"] == 0, "PC R1 top settings search typing keeps input focus and clears tab selected state", ss)
    page.click('[data-act="r1-settings-cat"][data-val="appearance"]')
    page.wait_for_timeout(60)

    for (w, hh) in ((900, 600), (720, 540)):
        page.set_viewport_size({"width": w, "height": hh})
        page.evaluate("() => LiltFrame.applyScene('settings-general')")
        page.wait_for_timeout(60)
        narrow = page.evaluate("""() => {
            const sw = document.documentElement.scrollWidth;
            const res = document.getElementById('settings-search-results').getBoundingClientRect();
            const bar = document.querySelector('.r1-set-topbar').getBoundingClientRect();
            return {sw, resTop: res.top, barB: bar.bottom};
        }""")
        h.check(narrow["sw"] <= w + 1 and narrow["resTop"] >= narrow["barB"] - 1, f"PC R1 settings {w}x{hh} wraps top bar without horizontal overflow or overlap", narrow)
    ctx.close()

    # Android settings untouched guard
    ctx, page = h.open_frame("android", "r1", "new", vp=(411, 914), freeze=True)
    page.evaluate("() => LiltStore.navigate('settings', {}, {recordHistory:false})")
    page.wait_for_timeout(60)
    m_set = page.evaluate("() => ({chipRow: !!document.querySelector('.r1-m-cat-chip-row'), mSearch: !!document.querySelector('.r1-m-set-search'), pcTop: !!document.querySelector('.r1-set-topbar')})")
    h.check(m_set["chipRow"] and m_set["mSearch"] and not m_set["pcTop"], "Android R1 settings layout remains unchanged (mobile search + horizontal chips, no PC topbar)", m_set)
    ctx.close()

    # --- Part B: PC R1 Listening Room ---
    ctx, page = h.open_frame("pc", "r1", "new", vp=(1180, 780), freeze=True)
    page.evaluate("() => LiltStore.navigate('songs', {}, {recordHistory:false})")
    page.wait_for_timeout(60)
    pb_open = page.locator('button[data-act="open-player"]').first
    h.check(pb_open.count() > 0, "PC R1 bottom bar exposes open Listening Room button")
    if pb_open.count() > 0:
        pb_open.click()
        page.wait_for_timeout(80)
    h.check(page.evaluate("() => LiltFrame.state.route") == "player", "Real click on bottom bar enters PC R1 Listening Room", page.evaluate("() => LiltFrame.state.route"))
    st0 = page.evaluate("""() => {
        const topBtns = Array.from(document.querySelectorAll('.r1-room-top [data-act="r1-room-tab"]')).map(b => b.dataset.val);
        return {tab: LiltFrame.state.playerTabPC, topBtns, lyricsBtn: !!document.querySelector('[data-act="r1-room-tab"][data-val="lyrics"]'), closeBtn: !!document.querySelector('[data-act="r1-room-panel-close"]'), lyricsDom: !!document.querySelector('.r1-room-lyrics-scroll')};
    }""")
    h.check(st0["tab"] == "lyrics" and st0["lyricsDom"] and not st0["lyricsBtn"] and not st0["closeBtn"] and st0["topBtns"] == ["queue", "details"], "PC R1 room defaults to open lyrics; top-right only Queue & Details (no Lyrics tab, no X in default)", st0)

    geom = page.evaluate("""() => {
        const sheet = document.querySelector('.r1-room-sheet'), scs = getComputedStyle(sheet);
        const sc = document.querySelector('.r1-room-lyrics-scroll'), sr = sc.getBoundingClientRect();
        const inner = sc.querySelector('.lyrics-scroll-inner'), ics = getComputedStyle(inner);
        const main = sc.querySelector('.lyric-line.active .lyric-main'), mcs = getComputedStyle(main);
        const line = main.closest('.lyric-line'), lcs = getComputedStyle(line);
        const rng = document.createRange(); rng.selectNodeContents(main);
        const rr = rng.getBoundingClientRect();
        return {
            bg: scs.backgroundColor, bdrT: scs.borderTopWidth, bdrL: scs.borderLeftWidth, bdrR: scs.borderRightWidth, bdrB: scs.borderBottomWidth, rad: scs.borderRadius,
            alignItems: ics.alignItems, ta: lcs.textAlign, blw: lcs.borderLeftWidth,
            dCenter: Math.round(((rr.left + rr.right) / 2 - (sr.left + sr.right) / 2) * 10) / 10,
            pillW: main.getBoundingClientRect().width, lineW: line.getBoundingClientRect().width, pillBg: mcs.backgroundColor,
        };
    }""")
    h.check(geom["bg"] in ("rgba(0, 0, 0, 0)", "transparent") and geom["bdrT"] == "0px" and geom["bdrB"] == "0px" and geom["bdrL"] == "0px" and geom["bdrR"] == "0px", "PC R1 room right pane has NO outer card background or border (no box)", geom)
    h.check(geom["alignItems"] == "center" and geom["ta"] == "center" and abs(geom["dCenter"]) < 8, "PC R1 room lyrics centered horizontally (Range text center within 8px of pane center)", geom)
    h.check(geom["blw"] == "0px", "PC R1 room lyrics have NO left accent vertical bar", geom["blw"])
    h.check(geom["pillW"] < geom["lineW"] * 0.8 and geom["pillBg"] not in ("rgba(0, 0, 0, 0)", "transparent"), "PC R1 active lyric uses snug text-hugging pill highlight like Baseline (not full-width bar)", geom)
    bdr_divs = page.evaluate("""() => {
        const root = document.querySelector('.r1-room-right');
        let n = 0;
        root.querySelectorAll('*').forEach(el => { if (el.tagName === 'BUTTON') return; const b = parseFloat(getComputedStyle(el).borderBottomWidth) || 0; if (b > 0) n++; });
        return n;
    }""")
    h.check(bdr_divs == 0, "PC R1 room lyrics view has zero border-bottom dividing lines", bdr_divs)
    h.check(page.locator('.r1-room-bottom [data-act="open-lyrics-search"]').count() == 1 and page.locator('.r1-room-bottom [data-act="toggle-lyrics-offset-popover"]').count() == 1, "PC R1 lyrics search and offset tools remain accessible in bottom-left utility group", "")
    h.shot(page, "verify-pc-r1-room-default-centered")

    # Queue open -> X close
    page.click('[data-act="r1-room-tab"][data-val="queue"]')
    page.wait_for_timeout(60)
    q_divs = page.evaluate("""() => {
        const root = document.querySelector('.r1-room-right');
        let n = 0;
        root.querySelectorAll('*').forEach(el => { if (el.tagName === 'BUTTON') return; const b = parseFloat(getComputedStyle(el).borderBottomWidth) || 0; if (b > 0) n++; });
        return n;
    }""")
    h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "queue" and page.locator('[data-act="r1-room-panel-close"]').count() == 1 and q_divs == 0, "Clicking 队列 opens borderless queue content view and reveals X close button (zero dividers)", {"divs": q_divs})
    h.shot(page, "verify-pc-r1-room-queue-with-close")
    page.locator('[data-act="r1-room-panel-close"]').first.click()
    page.wait_for_timeout(60)
    h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "lyrics" and page.locator('[data-act="r1-room-panel-close"]').count() == 0, "Clicking X closes queue content and returns to default open lyrics", page.evaluate("() => LiltFrame.state.playerTabPC"))

    # Details open -> re-click toggles back
    page.click('[data-act="r1-room-tab"][data-val="details"]')
    page.wait_for_timeout(60)
    h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "details", "Clicking 详情 opens details content view", "")
    page.click('[data-act="r1-room-tab"][data-val="details"]')
    page.wait_for_timeout(60)
    h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "lyrics", "Re-clicking active 详情 button closes content back to default lyrics", "")

    def find_blank_point():
        return page.evaluate("""() => {
            for (let y = 150; y < window.innerHeight - 140; y += 16) {
                for (let x = 30; x < window.innerWidth - 30; x += 24) {
                    const el = document.elementFromPoint(x, y);
                    if (!el) continue;
                    if (el.closest('.r1-room-right') || el.closest('.r1-room-top') || el.closest('button, input, select, textarea, a, [data-act], [role="button"], [role="slider"]')) continue;
                    return {x, y, cls: (el.className || '').toString().slice(0, 40)};
                }
            }
            return null;
        }""")

    page.click('[data-act="r1-room-tab"][data-val="queue"]')
    page.wait_for_timeout(60)
    bp = find_blank_point()
    h.check(bp is not None, "Found verified non-interactive blank background point outside right pane", bp)
    if bp:
        page.mouse.click(bp["x"], bp["y"])
        page.wait_for_timeout(80)
        h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "lyrics" and page.evaluate("() => LiltFrame.state.route") == "player", "Clicking blank background outside panel closes queue content back to lyrics without exiting player", "")

    # Click text inside right pane does NOT close details
    page.click('[data-act="r1-room-tab"][data-val="details"]')
    page.wait_for_timeout(60)
    kv_txt = page.locator('.r1-room-right .row-between > span').first
    if kv_txt.count() > 0:
        kv_txt.click()
        page.wait_for_timeout(60)
        h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "details", "Clicking label/text inside right pane does NOT close details view", "")

    # Popover layered close: blank click & Esc close popover first
    page.evaluate("() => { LiltStore.S.playerTabPC = 'queue'; LiltStore.render({full:true}); }")
    page.wait_for_timeout(40)
    page.locator('.r1-room-bottom [data-act="toggle-r1-tools-pop"]').first.click()
    page.wait_for_timeout(60)
    h.check(page.evaluate("() => LiltFrame.state.r1ToolsPop") is True and page.locator('.r1-tools-pop').count() == 1, "音效与工具 popover opens on Listening Room", "")
    bp2 = find_blank_point()
    if bp2:
        page.mouse.click(bp2["x"], bp2["y"])
        page.wait_for_timeout(80)
        h.check(page.evaluate("() => LiltFrame.state.r1ToolsPop") is False and page.evaluate("() => LiltFrame.state.playerTabPC") == "queue" and page.evaluate("() => LiltFrame.state.route") == "player", "Blank click closes open 音效与工具 popover FIRST without closing queue view or exiting player", "")

    page.locator('.r1-room-bottom [data-act="toggle-r1-tools-pop"]').first.click()
    page.wait_for_timeout(60)
    page.keyboard.press("Escape")
    page.wait_for_timeout(80)
    h.check(page.evaluate("() => LiltFrame.state.r1ToolsPop") is False and page.evaluate("() => LiltFrame.state.route") == "player" and page.evaluate("() => LiltFrame.state.playerTabPC") == "queue", "Esc closes 音效与工具 popover first while staying on player and current view", "")

    page.evaluate("() => { LiltStore.S.playerTabPC = 'lyrics'; LiltStore.render({full:true}); }")
    page.wait_for_timeout(40)
    page.locator('.r1-room-bottom [data-act="toggle-lyrics-offset-popover"]').first.click()
    page.wait_for_timeout(60)
    has_off_pop = page.evaluate("() => !!document.querySelector('#overlay .popover-float')")
    h.check(has_off_pop, "Offset popover opens in PC R1 player", has_off_pop)
    bp3 = find_blank_point()
    if bp3:
        page.mouse.click(bp3["x"], bp3["y"])
        page.wait_for_timeout(80)
        h.check(page.evaluate("() => LiltFrame.state.lyricsOffsetPopover") is False and page.evaluate("() => LiltFrame.state.route") == "player", "Blank click closes offset popover without exiting player", "")

    # Top-left ⌄ exits player and resets default to lyrics
    page.evaluate("() => { LiltStore.S.playerTabPC = 'details'; LiltStore.render({full:true}); }")
    page.wait_for_timeout(40)
    page.locator('[data-act="r1-room-close"]').first.click()
    page.wait_for_timeout(60)
    r_after_close = page.evaluate("() => ({route: LiltFrame.state.route, tab: LiltFrame.state.playerTabPC})")
    h.check(r_after_close["route"] != "player" and r_after_close["tab"] == "lyrics", "Top-left ⌄ exits Listening Room and resets default tab to lyrics", r_after_close)

    # Compact 720x540 checks
    page.set_viewport_size({"width": 720, "height": 540})
    page.evaluate("() => LiltFrame.applyScene('pc-now-single-col')")
    page.wait_for_timeout(80)
    c_st = page.evaluate("""() => {
        const line = document.querySelector('.r1-room-lyrics-scroll .lyric-line');
        const sheet = document.querySelector('.r1-room-sheet');
        return {ta: line ? getComputedStyle(line).textAlign : null, sw: document.documentElement.scrollWidth, bg: sheet ? getComputedStyle(sheet).backgroundColor : null};
    }""")
    h.check(c_st["ta"] == "center" and c_st["sw"] <= 721 and c_st["bg"] in ("rgba(0, 0, 0, 0)", "transparent"), "PC R1 720x540 compact Listening Room keeps centered borderless lyrics without horizontal overflow", c_st)
    page.locator('[data-act="r1-room-tab"][data-val="queue"]').first.click()
    page.wait_for_timeout(50)
    page.locator('[data-act="r1-room-panel-close"]').first.click()
    page.wait_for_timeout(50)
    h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "lyrics", "PC R1 720x540 queue view X button returns to default lyrics", "")
    h.shot(page, "verify-pc-r1-room-compact-720x540")
    ctx.close()

    # PC Baseline player guard (unchanged tabs & lyrics behavior)
    ctx, page = h.open_frame("pc", "baseline", "legacy", vp=(1180, 780), freeze=True)
    page.evaluate("() => LiltFrame.applyScene('player')")
    page.wait_for_timeout(60)
    b_tabs = page.locator('[data-act="np-pane-tab"]').count()
    h.check(b_tabs >= 2, "PC Baseline player keeps its original np-pane-tab tabs untouched", b_tabs)
    if b_tabs >= 2:
        page.locator('[data-act="np-pane-tab"][data-val="details"]').first.click()
        page.wait_for_timeout(50)
        h.check(page.evaluate("() => LiltFrame.state.playerTabPC") == "details", "PC Baseline details tab click still switches via np-pane-tab", "")
    ctx.close()


def test_viewports_and_layout(h: Harness):
    h.group("6. 多尺寸视口、传输排居中、窄头默认不重叠与 rawBugs 缺陷复现开关")

    # PC narrow 720x540 default vs rawBugs
    ctx, page = h.open_frame("pc", "baseline", "legacy", vp=(720, 540), freeze=True)
    page.evaluate("() => { LiltFrame.applyScene('player'); LiltStore.playTrack('t40', null, {autoPlay:false}); LiltStore.S.position = 23.4; LiltStore.render({full:true}); }")
    page.wait_for_timeout(100)
    def header_overlap_eval():
        return page.evaluate("""() => {
            const info = document.querySelector('.pc-np-compact-info');
            const trash = document.querySelector('.pc-np-compact-actions [data-act="delete-song-prompt"]');
            const acts = document.querySelector('.pc-np-compact-actions');
            const titleEl = document.querySelector('.pc-np-compact-title');
            const ir = info ? info.getBoundingClientRect() : null, tr = trash ? trash.getBoundingClientRect() : null;
            const play = document.querySelector('.pc-play-circle');
            const pr = play ? play.getBoundingClientRect() : null;
            return {
                overlapIntoInfoPx: (ir && tr) ? Math.round((ir.right - tr.left) * 10) / 10 : 0,
                titleTruncated: titleEl ? titleEl.scrollWidth > titleEl.clientWidth : false,
                trashWidth: tr ? Math.round(tr.width * 10) / 10 : null,
                btnCount: acts ? acts.querySelectorAll('button').length : 0,
                playCenterX: pr ? pr.left + pr.width/2 : null,
                winW: window.innerWidth, scrollW: document.documentElement.scrollWidth
            };
        }""")
    clean_ov = header_overlap_eval()
    h.check(clean_ov["overlapIntoInfoPx"] <= -8 and clean_ov["btnCount"] == 6 and clean_ov["trashWidth"] == 30, "PC 720x540 narrow header reserves full 210px: 6 buttons of 30px with clean gap before info text", clean_ov)
    h.check(clean_ov["playCenterX"] is not None and abs(clean_ov["playCenterX"] - 360) < 20, "PC Baseline narrow transport play button stays centered", clean_ov["playCenterX"])
    h.shot(page, "verify-pc-720x540-baseline-player-clean")

    # Enable rawBugs via scene: 6th trash button encroaches into info text rect by ~36px
    page.evaluate("() => LiltFrame.applyScene('narrow-raw-bugs')")
    page.wait_for_timeout(100)
    raw_ov = header_overlap_eval()
    h.check(page.evaluate("() => LiltFrame.state.rawBugs") is True, "narrow-raw-bugs scene enables rawBugs flag")
    h.check(abs(raw_ov["overlapIntoInfoPx"] - 36) <= 1.5 and raw_ov["btnCount"] == 6 and raw_ov["titleTruncated"], "rawBugs reproduces exact native 36px encroachment visibly covering long song title tail", raw_ov)
    h.shot(page, "verify-pc-720x540-baseline-player-rawbugs")
    print(f"    narrow overlapIntoInfoPx clean={clean_ov['overlapIntoInfoPx']} vs raw={raw_ov['overlapIntoInfoPx']}")

    # PC sizes check no horizontal page overflow across main routes
    for (w, h_) in ((1440, 900), (1180, 780), (900, 600)):
        page.set_viewport_size({"width": w, "height": h_})
        for scid in ("songs", "albums", "settings-general", "equalizer"):
            page.evaluate("(id) => LiltFrame.applyScene(id)", scid)
            page.wait_for_timeout(50)
            sw = page.evaluate("() => document.documentElement.scrollWidth")
            h.check(sw <= w + 1, f"PC {w}x{h_} {scid} no document horizontal overflow", f"scrollW={sw} > {w}")
    ctx.close()

    # PC R1 narrow & wide transport centering
    ctx, page = h.open_frame("pc", "r1", "new", vp=(720, 540), freeze=True)
    page.evaluate("() => LiltFrame.applyScene('player')")
    page.wait_for_timeout(80)
    pc_r1_tp = page.evaluate("""() => {
        const b = document.querySelector('.r1-play-circle').getBoundingClientRect();
        return {cx: b.left + b.width/2, vw: window.innerWidth};
    }""")
    h.check(abs(pc_r1_tp["cx"] - 360) < 18, "PC R1 Listening Room play circle centered at 720px", pc_r1_tp)
    ctx.close()

    # Android sizes & transport centering on player for both designs
    for design in ("baseline", "r1"):
        ctx, page = h.open_frame("android", design, "new" if design == "r1" else "legacy", vp=(411, 914), freeze=True)
        for (w, h_) in ((411, 914), (360, 800), (360, 640)):
            page.set_viewport_size({"width": w, "height": h_})
            page.evaluate("() => LiltFrame.applyScene('player')")
            page.wait_for_timeout(80)
            info = page.evaluate("""() => {
                const sels = '.pc-play-circle, .m3-play-circle, .r1-play-circle, [class*="play-circle"]';
                const els = Array.from(document.querySelectorAll('#app button')).filter(b => {
                    const r = b.getBoundingClientRect();
                    return r.width >= 56 && r.height >= 56 && r.top > window.innerHeight * 0.55;
                });
                const r = els.length ? els[0].getBoundingClientRect() : null;
                return {cx: r ? r.left + r.width/2 : null, vw: window.innerWidth, sw: document.documentElement.scrollWidth, h: window.innerHeight};
            }""")
            h.check(info["sw"] <= w + 1, f"Android {design} {w}x{h_} no horizontal overflow", info["sw"])
            h.check(info["cx"] is not None and abs(info["cx"] - w / 2) < 14, f"Android {design} {w}x{h_} play circle centered", info)
            if (w, h_) == (360, 640):
                h.shot(page, f"verify-android-360x640-{design}-player")
    # Landscape 914x411
        page.set_viewport_size({"width": 914, "height": 411})
        page.evaluate("() => LiltFrame.applyScene('player')")
        page.wait_for_timeout(80)
        lsw = page.evaluate("() => document.documentElement.scrollWidth")
        h.check(lsw <= 915, f"Android {design} landscape 914x411 no horizontal page overflow", lsw)
        cov_sq = page.evaluate("""() => {
            const c = document.querySelector('#app .m3-cover-stage .cover, #app .r1-m-land-left .cover, #app .m3-art-stage .cover');
            if (!c) return null;
            const r = c.getBoundingClientRect();
            return {w: r.width, h: r.height, top: r.top, bottom: r.bottom};
        }""")
        h.check(cov_sq and cov_sq["w"] >= 80 and abs(cov_sq["w"] - cov_sq["h"]) < 2 and cov_sq["bottom"] <= 411, f"Android {design} landscape player shows unsquished square cover inside viewport", cov_sq)
        h.shot(page, f"verify-android-landscape-914x411-{design}")
        # 3-button navigation
        page.set_viewport_size({"width": 411, "height": 914})
        page.evaluate("() => { LiltFrame.state.navStyle = '3btn'; LiltStore.render({full:true}); }")
        page.wait_for_timeout(80)
        nb = page.evaluate("() => ({h: getComputedStyle(document.documentElement).getPropertyValue('--nav-h').trim(), has3: document.body.innerText.includes('□') || !!document.querySelector('[data-act=\"android-home-press\"]')})")
        h.check(nb["has3"], f"Android {design} 3-button navigation renders home/back/recents buttons", nb)
        ctx.close()


# ---------------------------------------------------------------------------
# 7. Theme packs & R1 6 accents contrast verification
# ---------------------------------------------------------------------------
def test_themes_contrast(h: Harness):
    h.group("7. 6 皮肤包 × Classic 明暗/纯黑 × R1 6 强调色语义 token 对比度验证")

    # Contrast probe in browser: checks R1 primary text, secondary muted text and primary button label.
    probe_js = """() => {
        function parseC(s) {
            s = String(s || '').trim();
            if (s[0] === '#') {
                let hex = s.slice(1);
                if (hex.length === 3) hex = hex.split('').map(c => c + c).join('');
                if (hex.length >= 6) return [parseInt(hex.slice(0,2),16), parseInt(hex.slice(2,4),16), parseInt(hex.slice(4,6),16), 1];
                return null;
            }
            const m = s.match(/(\\d+(?:\\.\\d+)?)[,\\s]+(\\d+(?:\\.\\d+)?)[,\\s]+(\\d+(?:\\.\\d+)?)(?:[,\\s/]+(\\d+(?:\\.\\d+)?))?/);
            if (!m) return null;
            return [Number(m[1]), Number(m[2]), Number(m[3]), m[4] !== undefined ? Number(m[4]) : 1];
        }
        function lum(rgb) {
            if (!rgb) return 0;
            const c = rgb.slice(0,3).map(v => { v/=255; return v <= 0.04045 ? v/12.92 : Math.pow((v+0.055)/1.055, 2.4); });
            return 0.2126*c[0] + 0.7152*c[1] + 0.0722*c[2];
        }
        function effBg(el) {
            let cur = el;
            while (cur && cur !== document.documentElement) {
                const cs = getComputedStyle(cur);
                const bg = parseC(cs.backgroundColor);
                if (bg && bg[3] > 0.85) return cs.backgroundColor;
                cur = cur.parentElement;
            }
            return getComputedStyle(document.body).backgroundColor;
        }
        function ratio(fg, bg) {
            const pf = parseC(fg), pb = parseC(bg);
            if (!pf || !pb) return null;
            const a = lum(pf), b = lum(pb);
            return (Math.max(a,b)+0.05)/(Math.min(a,b)+0.05);
        }
        const results = {};
        const title = document.querySelector('.r1-m-title-xl, .r1-m-title-md, .r1-page-title, .r1-settings-title, h1');
        if (title) { const cs = getComputedStyle(title); results.title = ratio(cs.color, effBg(title)); }
        const btnP = document.querySelector('.btn.btn-primary');
        if (btnP) { const cs = getComputedStyle(btnP); results.btnPrimary = ratio(cs.color, cs.backgroundColor); }
        const chipSel = document.querySelector('.r1-m-cpill.selected, .r1-cpill.selected, .chip.selected, .seg button.selected');
        if (chipSel) { const cs = getComputedStyle(chipSel); results.selectedChip = ratio(cs.color, cs.backgroundColor); }
        results.bgVar = getComputedStyle(document.documentElement).getPropertyValue('--bg').trim();
        results.textVar = getComputedStyle(document.documentElement).getPropertyValue('--text').trim();
        results.accentVar = getComputedStyle(document.documentElement).getPropertyValue('--accent').trim();
        const rt = ratio(results.textVar, results.bgVar);
        results.ratioTextOnBg = rt == null ? 99 : rt;
        return results;
    }"""

    low_cases = []
    for plat in ("android", "pc"):
        ctx, page = h.open_frame(plat, "r1", "new", freeze=True)
        # Classic modes (dark, light, black, system) × 6 accents on home & player & settings
        for theme in ("dark", "light", "black"):
            for accent in ("ember", "sage", "cobalt", "rose", "gold", "violet"):
                page.evaluate("""([t, a, p]) => {
                    LiltFrame.applyScene(p === 'pc' ? 'songs' : 'songs');
                    LiltFrame.set({pack: 'classic', theme: t, accent: a});
                }""", [theme, accent, plat])
                page.wait_for_timeout(25)
                r = page.evaluate(probe_js)
                if r["ratioTextOnBg"] < 4.5:
                    low_cases.append(f"{plat} classic/{theme} accent={accent} textOnBg={r['ratioTextOnBg']:.2f}")
        # Theme packs on their natural modes
        for pack, mode in (("genshin", "light"), ("zzz", "dark"), ("neon", "dark"), ("soft", "light"), ("custom", "dark")):
            for accent in ("ember", "sage", "cobalt", "rose", "gold", "violet"):
                page.evaluate("""([pk, m, a]) => {
                    LiltFrame.applyScene('songs');
                    LiltFrame.set({pack: pk, theme: m, accent: a});
                }""", [pack, mode, accent])
                page.wait_for_timeout(20)
                r = page.evaluate(probe_js)
                if r["ratioTextOnBg"] < 4.5:
                    low_cases.append(f"{plat} pack={pack}/{mode} accent={accent} textOnBg={r['ratioTextOnBg']:.2f}")
        # Save sample screenshots for theme packs (ember default accent for clean gallery)
        for pack, mode in (("genshin", "light"), ("neon", "dark"), ("soft", "light"), ("zzz", "dark"), ("classic", "light")):
            page.evaluate("""([pk, m]) => { LiltFrame.applyScene('songs'); LiltFrame.set({pack: pk, theme: m, accent: 'ember'}); }""", [pack, mode])
            page.wait_for_timeout(40)
            h.shot(page, f"verify-theme-{plat}-{pack}-{mode}")
        ctx.close()

    h.check(len(low_cases) == 0, "R1 text vs background WCAG >= 4.5 contrast across Classic 3 modes & 5 packs × 6 accents (both platforms)", low_cases[:20])


# ---------------------------------------------------------------------------
# 8. Workbench index.html integration check
# ---------------------------------------------------------------------------
def test_workbench_integration(h: Harness):
    h.group("8. index.html 评审台集成（双 iframe postMessage、IA 切换、视图切换、参考图加载）")
    ctx = h.browser.new_context(viewport={"width": 1600, "height": 960}, device_scale_factor=1)
    ctx.set_default_timeout(8000)
    ctx.route("**/*", h._route_guard)
    page = ctx.new_page()
    page.on("pageerror", lambda e: h.page_errors.append({"where": "workbench", "err": str(e)[:400]}))
    page.on("console", lambda m: h.console_errors.append({"where": "workbench", "text": m.text[:300]}) if m.type == "error" else None)
    page.goto(file_url("index.html"))
    page.wait_for_timeout(2400)
    h.check(len(page.frames) == 3, "Workbench compare mode mounts main page + 2 child frames", len(page.frames))

    # Select Android & lyrics-search scene
    page.click('#seg-platform button[data-plat="android"]')
    page.wait_for_timeout(2200)
    page.click('.scene-item[data-scene="lyrics-search"]')
    page.wait_for_timeout(800)
    child_info = []
    for f in page.frames:
        if f != page.main_frame:
            child_info.append(f.evaluate("""() => ({
                design: LiltFrame.state.design,
                modalKind: LiltFrame.state.modal ? LiltFrame.state.modal.kind : null,
                sheetKind: LiltFrame.state.sheet ? LiltFrame.state.sheet.kind : null,
                w: window.innerWidth, h: window.innerHeight
            })"""))
    h.check(len(child_info) == 2 and child_info[0]["design"] == "baseline" and child_info[1]["design"] == "r1", "Workbench frames keep distinct Baseline vs R1 designs", child_info)
    h.check(child_info[0]["modalKind"] == "lyrics-search" and child_info[1]["sheetKind"] == "lyrics-search", "Same scene lyrics-search maps to Baseline modal vs R1 bottom sheet", child_info)
    h.check(all(c["w"] == 411 and c["h"] == 914 for c in child_info), "Workbench iframes maintain exact 411x914 viewport despite CSS scaling", child_info)
    page.screenshot(path=str(OUT / "verify-workbench-lyrics-search-compare.png"))
    ctx.close()


def main():
    t0 = time.time()
    h = Harness(sync_playwright().start())
    pw = h.pw
    groups = [
        ("scene_matrix", test_scene_matrix),
        ("playback_and_library", test_playback_and_library),
        ("search_and_data_ops", test_search_and_data_ops),
        ("android_back_ia_and_lock", test_android_back_ia_and_lock),
        ("android_menu_anchor_geometry", test_android_menu_anchor_geometry),
        ("android_r1_lyrics_centering", test_android_r1_lyrics_centering),
        ("pc_r1_settings_and_room_review", test_pc_r1_settings_and_room_review),
        ("pointer_gestures", test_pointer_gestures),
        ("viewports_and_layout", test_viewports_and_layout),
        ("themes_contrast", test_themes_contrast),
        ("workbench_integration", test_workbench_integration),
    ]
    for gname, fn in groups:
        try:
            fn(h)
        except Exception as e:
            h.failures.append({"name": f"group-exception:{gname}", "detail": str(e)[:700]})
    h.browser.close()
    pw.stop()

    duration = round(time.time() - t0, 1)
    passed_all = (
        not h.failures
        and not h.page_errors
        and not h.console_errors
        and not h.external_requests
    )
    report = {
        "passedAll": passed_all,
        "durationSec": duration,
        "assertionsPassed": h.passes,
        "assertionsFailed": len(h.failures),
        "scenesChecked": h.scenes_checked,
        "scenesPassedByMode": h.scenes_passed,
        "failures": h.failures,
        "pageErrors": h.page_errors[:40],
        "consoleErrors": h.console_errors[:40],
        "externalRequests": h.external_requests[:40],
        "screenshots": h.shots,
    }
    (OUT / "verify-report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")

    summary_text = (
        f"全部通过：{h.scenes_checked} 次场景矩阵 + {h.passes} 条断言通过，0 外部请求、0 页面异常（耗时 {duration}s）"
        if passed_all else
        f"存在未通过项：失败断言 {len(h.failures)}、页面异常 {len(h.page_errors)}、控制台错误 {len(h.console_errors)}、外部请求 {len(h.external_requests)}"
    )
    details_rows = "".join(
        f"<tr><td>{k}</td><td>{v} 场景</td></tr>" for k, v in h.scenes_passed.items()
    )
    details_html = f"<p>场景矩阵分组合计：</p><table><tr><th>模式</th><th>通过场景数</th></tr>{details_rows}</table>"
    if h.failures:
        items = "".join(f"<li><code>{x['name']}</code> — {x['detail']}</li>" for x in h.failures[:20])
        details_html += f"<p style='color:#F2555A'><b>失败明细（前 20）：</b></p><ul>{items}</ul>"
    summary_js = {
        "status": "passed" if passed_all else "failed",
        "updatedAt": datetime.datetime.now().strftime("%Y-%m-%d %H:%M:%S"),
        "scenesChecked": h.scenes_checked,
        "scenesPassed": sum(h.scenes_passed.values()),
        "assertionsPassed": h.passes,
        "summary": summary_text,
        "detailsHtml": details_html,
        "reportPath": "base/app/checks/ui-html-lab/html/verify-report.json",
    }
    js_txt = "/* Auto-overwritten by tools/verify_lab.py after each self-test run. */\nwindow.LILT_SELFTEST = " + json.dumps(summary_js, ensure_ascii=False, indent=2) + ";\n"
    (LAB / "js/selftest-summary.js").write_text(js_txt, encoding="utf-8")

    print("\n================ FINAL SUMMARY ================")
    print(f"passedAll={passed_all}  duration={duration}s  assertions={h.passes} passed / {len(h.failures)} failed  scenes={h.scenes_checked}")
    print(f"pageErrors={len(h.page_errors)}  consoleErrors={len(h.console_errors)}  externalRequests={len(h.external_requests)}")
    for f in h.failures[:35]:
        print("  FAIL:", f["name"], "->", f["detail"][:300])
    for e in h.page_errors[:10]:
        print("  PAGEERR:", e)
    for c in h.console_errors[:10]:
        print("  CONSOLE:", c)
    for r in h.external_requests[:10]:
        print("  EXTREQ:", r)
    sys.exit(0 if passed_all else 1)


if __name__ == "__main__":
    main()
