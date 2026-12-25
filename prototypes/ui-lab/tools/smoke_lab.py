"""Quick smoke pass across every scene on PC & Android for Baseline, R1 (new IA), R1 (legacy IA).
Captures key screenshots for visual review and reports console/page errors & external requests.
"""
import json
import pathlib
import time
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
LAB = ROOT / "prototypes/ui-lab"
OUT = ROOT / "base/app/checks/ui-html-lab/smoke"
OUT.mkdir(parents=True, exist_ok=True)
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"


def file_url(p: pathlib.Path, query=""):
    u = p.as_uri()
    return u + ("?" + query if query else "")


def main():
    report = {"errors": [], "consoleErrors": [], "externalRequests": [], "sceneResults": [], "badContent": []}
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=CHROME, headless=True, args=["--disable-gpu", "--no-sandbox"])
        for plat, html, vp in [
            ("pc", "pc.html", {"width": 1180, "height": 780}),
            ("android", "mobile.html", {"width": 411, "height": 914}),
        ]:
            ctx = browser.new_context(viewport=vp, device_scale_factor=1)
            page = ctx.new_page()
            cur = {"where": "init"}

            def on_console(msg):
                if msg.type == "error":
                    report["consoleErrors"].append({"at": cur["where"], "text": msg.text[:500]})

            def on_pageerror(err):
                report["errors"].append({"at": cur["where"], "err": str(err)[:600]})

            def on_request(req):
                u = req.url
                if not (u.startswith("file://") or u.startswith("data:") or u.startswith("blob:") or u.startswith("about:")):
                    report["externalRequests"].append({"at": cur["where"], "url": u})

            page.on("console", on_console)
            page.on("pageerror", on_pageerror)
            page.on("request", on_request)
            cur["where"] = f"{plat}-load"
            page.goto(file_url(LAB / html, "clean=1&freeze=1&design=baseline"))
            page.wait_for_function("window.LiltFrame && window.LiltFrame.ready === true", timeout=15000)
            page.wait_for_timeout(200)

            scenes = page.evaluate("(p) => window.LiltScenes.forPlatform(p).map(s => ({id:s.id, zh:s.zh, modal:!!(s.modal||s.modalOrSheetAddToPl||s.modalOrSheetAddSongs||s.modalOrSheetLyricsSearch), sheet:!!s.sheet, menu:!!s.menu}))", plat)

            for design, ia in [("baseline", "legacy"), ("r1", "new"), ("r1", "legacy")]:
                try:
                    page.evaluate("([d, ia]) => { LiltFrame.setDesign(d); LiltFrame.setIA(ia); }", [design, ia])
                except Exception as e:
                    report["errors"].append({"at": f"{plat}/{design}/{ia}/setDesign", "err": str(e)[:600]})
                for sc in scenes:
                    label = f"{plat}/{design}/{ia}/{sc['id']}"
                    cur["where"] = label
                    try:
                        ok = page.evaluate("(id) => LiltFrame.applyScene(id)", sc["id"])
                        page.wait_for_timeout(25)
                        info = page.evaluate("""() => {
                            const app = document.getElementById('app');
                            const html = app ? app.innerHTML : '';
                            return {
                                len: html.length,
                                hasUnknownModal: html.includes('Unknown modal kind'),
                                hasUndefinedText: html.includes('>undefined<'),
                                modalShown: !!document.querySelector('#overlay .modal-card, #overlay .sheet-card, #overlay .m3-lyrics-search-full'),
                                sheetShown: !!document.querySelector('#overlay .sheet-card'),
                                menuShown: !!document.querySelector('#overlay .ctx-menu'),
                                route: LiltFrame.state.route,
                            };
                        }""")
                        exp = dict(sc, design=design, ia=ia)
                        report["sceneResults"].append({**exp, "len": info["len"]})
                        if not info["len"] or info["hasUnknownModal"] or info["hasUndefinedText"]:
                            report["badContent"].append({"at": label, **info})
                        if sc["modal"] and not info["modalShown"]:
                            report["badContent"].append({"at": label, "missingModalExpected": True})
                        # r1Only scenes map to native Baseline equivalents on Baseline:
                        # tools-bottom-sheet-r1 -> Baseline 14-item player-overflow menu (no sheet).
                        baselineMappedMenu = (design == "baseline" and sc["id"] == "tools-bottom-sheet-r1")
                        if sc["sheet"] and not info["sheetShown"] and not baselineMappedMenu:
                            report["badContent"].append({"at": label, "missingSheetExpected": True})
                        if baselineMappedMenu and not info["menuShown"]:
                            report["badContent"].append({"at": label, "missingBaselineOverflowMenuExpected": True})
                        if sc["menu"] and not info["menuShown"]:
                            report["badContent"].append({"at": label, "missingMenuExpected": True})
                    except Exception as e:
                        report["errors"].append({"at": label, "err": str(e)[:600]})

            # Selected screenshots
            shots = []
            if plat == "pc":
                shots = [
                    ("b-folders", "baseline", "legacy", "pc-home-folders", {}),
                    ("b-songs", "baseline", "legacy", "songs", {}),
                    ("b-player", "baseline", "legacy", "player", {}),
                    ("b-settings", "baseline", "legacy", "settings-general", {}),
                    ("b-modal-ls", "baseline", "legacy", "lyrics-search", {}),
                    ("r1-home", "r1", "new", "pc-home-folders", {}),
                    ("r1-library", "r1", "new", "songs", {}),
                    ("r1-room", "r1", "new", "player", {}),
                    ("r1-settings", "r1", "new", "settings-general", {}),
                    ("r1-player-menu-dock", "r1", "new", "album-detail", {}),
                    ("b-mini", "baseline", "legacy", "pc-mini-player", {}),
                    ("b-dl", "baseline", "legacy", "pc-dl-unlocked", {}),
                    ("r1-dl", "r1", "new", "pc-dl-unlocked", {}),
                ]
            else:
                shots = [
                    ("b-home", "baseline", "legacy", "home-dashboard", {}),
                    ("b-songs", "baseline", "legacy", "songs", {}),
                    ("b-player", "baseline", "legacy", "player", {}),
                    ("b-lyrics-view", "baseline", "legacy", "lyrics-viewer", {}),
                    ("b-ls-dialog", "baseline", "legacy", "lyrics-search", {}),
                    ("b-queue-sheet", "baseline", "legacy", "queue-bottom-sheet", {}),
                    ("b-settings", "baseline", "legacy", "settings", {}),
                    ("b-float", "baseline", "legacy", "floating-unlocked", {}),
                    ("b-lock", "baseline", "legacy", "lockscreen", {}),
                    ("r1-home", "r1", "new", "home-dashboard", {}),
                    ("r1-library", "r1", "new", "songs", {}),
                    ("r1-player", "r1", "new", "player", {}),
                    ("r1-tools", "r1", "new", "tools-bottom-sheet-r1", {}),
                    ("r1-queues", "r1", "new", "queues", {}),
                    ("r1-detail", "r1", "new", "playlist-detail", {}),
                    ("r1-settings", "r1", "new", "settings-general", {}),
                ]
            for name, d, ia, scid, extra in shots:
                cur["where"] = f"shot-{name}"
                try:
                    page.evaluate("([d, ia, scid]) => { LiltFrame.setDesign(d); LiltFrame.setIA(ia); LiltFrame.applyScene(scid); }", [d, ia, scid])
                    page.wait_for_timeout(90)
                    page.screenshot(path=str(OUT / f"{plat}-{name}.png"))
                except Exception as e:
                    report["errors"].append({"at": f"shot-{name}", "err": str(e)[:600]})
            ctx.close()
        browser.close()

    summary = {
        "errorsCount": len(report["errors"]),
        "consoleErrorsCount": len(report["consoleErrors"]),
        "externalRequestsCount": len(report["externalRequests"]),
        "badContentCount": len(report["badContent"]),
        "scenesRun": len(report["sceneResults"]),
    }
    (OUT / "smoke-report.json").write_text(json.dumps({"summary": summary, **report}, ensure_ascii=False, indent=2), encoding="utf-8")
    print("SUMMARY:", json.dumps(summary))
    for k in ("errors", "consoleErrors", "badContent", "externalRequests"):
        items = report[k][:18]
        print(f"--- {k} (showing {len(items)}) ---")
        for it in items:
            print(" ", json.dumps(it, ensure_ascii=False)[:350])


if __name__ == "__main__":
    main()
