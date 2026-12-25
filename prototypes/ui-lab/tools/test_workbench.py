import json
import pathlib
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
LAB = ROOT / "prototypes/ui-lab"
OUT = ROOT / "base/app/checks/ui-html-lab/workbench"
OUT.mkdir(parents=True, exist_ok=True)
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"


def main():
    errors, console_errors, ext_reqs = [], [], []
    checks = []

    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=CHROME, headless=True, args=["--no-sandbox"])
        ctx = browser.new_context(viewport={"width": 1600, "height": 960}, device_scale_factor=1)
        page = ctx.new_page()

        def on_req(req):
            u = req.url
            if not (u.startswith("file://") or u.startswith("data:") or u.startswith("about:")):
                ext_reqs.append(u)

        page.on("request", on_req)
        page.on("pageerror", lambda e: errors.append(str(e)[:400]))
        page.on("console", lambda m: console_errors.append(m.text[:300]) if m.type == "error" else None)

        page.goto((LAB / "index.html").as_uri())
        page.wait_for_timeout(2500)

        n_frames = len(page.frames)
        checks.append({"step": "initial-frames", "framesCount": n_frames, "expected": 3})
        # Inspect inner frames snapshot data via DOM
        for f in page.frames:
            if f == page.main_frame:
                continue
            try:
                info = f.evaluate("() => window.LiltFrame ? ({design:LiltFrame.state.design, ia:LiltFrame.state.iaMode, route:LiltFrame.state.route, w:window.innerWidth, h:window.innerHeight, ready:LiltFrame.ready}) : null")
                checks.append({"step": "child-info-initial", "url": f.url[-40:], "info": info})
            except Exception as e:
                errors.append("child-eval:" + str(e)[:200])

        page.screenshot(path=str(OUT / "wb-01-pc-compare-folders.png"))

        # Switch to Android via platform button, pick home-dashboard then player
        page.click('#seg-platform button[data-plat="android"]')
        page.wait_for_timeout(2200)
        for f in page.frames:
            if f != page.main_frame:
                info = f.evaluate("() => ({design:LiltFrame.state.design, route:LiltFrame.state.route, w:window.innerWidth, h:window.innerHeight, cls:document.getElementById('app').firstElementChild?.className})")
                checks.append({"step": "android-initial", "info": info})
        page.screenshot(path=str(OUT / "wb-02-android-compare-home.png"))

        # Click player scene in tree
        page.click('.scene-item[data-scene="player"]')
        page.wait_for_timeout(800)
        for f in page.frames:
            if f != page.main_frame:
                info = f.evaluate('() => ({design:LiltFrame.state.design, route:LiltFrame.state.route, r1Player:!!document.querySelector(".r1-m-player"), appRoute:(document.getElementById("app").firstElementChild||{}).getAttribute ? document.getElementById("app").firstElementChild.getAttribute("data-route") : null})')
                checks.append({"step": "android-player-scene", "info": info})
        page.screenshot(path=str(OUT / "wb-03-android-compare-player.png"))

        # Switch R1 IA to legacy
        page.click('#seg-ia button[data-ia="legacy"]')
        page.wait_for_timeout(600)
        r_ia = page.frames[-1].evaluate("() => ({ia:LiltFrame.state.iaMode, legacyAttr:!!document.querySelector('[data-r1-legacy-ia]')})") if len(page.frames) > 1 else None
        checks.append({"step": "android-r1-ia-legacy", "info": r_ia})
        page.screenshot(path=str(OUT / "wb-04-android-ia-legacy.png"))
        page.click('#seg-ia button[data-ia="new"]')

        # Open reference drawer and click lyrics-search modal scene
        page.click("#btn-ref")
        page.click('.scene-item[data-scene="lyrics-search"]')
        page.wait_for_timeout(900)
        checks.append({"step": "ref-drawer-imgs", "imgs": page.evaluate("() => Array.from(document.querySelectorAll('#ref-body img')).map(i => ({src:i.getAttribute('src'), ok:i.complete && i.naturalWidth>0}))")})
        page.screenshot(path=str(OUT / "wb-05-android-ref-drawer.png"))

        # PC narrow viewport via PC platform + narrow scene
        page.click('#btn-ref')  # close ref drawer
        page.click('#seg-platform button[data-plat="pc"]')
        page.wait_for_timeout(1800)
        page.click('.scene-item[data-scene="pc-now-single-col"]')
        page.wait_for_timeout(700)
        checks.append({"step": "pc-narrow-hint", "scale": page.inner_text("#lbl-scale"), "vpText": page.inner_text("#st-vp")})
        for f in page.frames:
            if f != page.main_frame:
                checks.append({"step": "pc-narrow-inner", "info": f.evaluate("() => ({w:window.innerWidth, h:window.innerHeight, design:LiltFrame.state.design, route:LiltFrame.state.route})")})
        page.screenshot(path=str(OUT / "wb-06-pc-narrow-compare.png"))

        browser.close()

    print(json.dumps({"errors": errors, "consoleErrors": console_errors, "externalRequests": ext_reqs, "checks": checks}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
