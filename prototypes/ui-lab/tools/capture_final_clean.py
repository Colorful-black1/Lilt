"""Capture clean=1 showcase screenshots for final human/visual review."""
import pathlib
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
LAB = ROOT / "prototypes/ui-lab"
OUT = ROOT / "base/app/checks/ui-html-lab/html-clean-showcase"
OUT.mkdir(parents=True, exist_ok=True)
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"

SHOTS = [
    ("pc", 1180, 780, "pc", "r1", "player", "r1-room-wide"),
    ("pc", 1180, 780, "pc", "r1", "pc-now-details", "r1-room-details-with-close"),
    ("pc", 1180, 780, "pc", "r1", "playlist-detail", "r1-playlist-detail"),
    ("pc", 1180, 780, "pc", "r1", "queues", "r1-queues"),
    ("pc", 1180, 780, "pc", "r1", "settings-general", "r1-settings-appearance"),
    ("pc", 1180, 780, "pc", "r1", "lyrics-search", "r1-lyrics-search-modal"),
    ("pc", 1180, 780, "pc", "baseline", "lyrics-search", "b-pc-lyrics-search-modal"),
    ("pc", 1180, 780, "pc", "r1", "theme-genshin", "r1-genshin-player"),
    ("android", 411, 914, "android", "r1", "player", "r1-player-411"),
    ("android", 411, 914, "android", "baseline", "player", "b-player-411"),
    ("android", 411, 914, "android", "r1", "playlist-detail", "r1-playlist-detail"),
    ("android", 411, 914, "android", "r1", "modal-add-to-playlist", "r1-add-to-pl-sheet"),
    ("android", 411, 914, "android", "r1", "queues-live-seg", "r1-queues-live-seg"),
    ("android", 411, 914, "android", "r1", "lyrics-viewer", "r1-lyrics-viewer"),
    ("android", 411, 914, "android", "r1", "settings-general", "r1-settings-appearance"),
    ("android", 411, 914, "android", "r1", "equalizer", "r1-equalizer"),
    ("android", 411, 914, "android", "baseline", "equalizer", "b-equalizer"),
    ("android", 411, 914, "android", "r1", "lockscreen", "r1-lockscreen"),
    ("android", 411, 914, "android", "r1", "lockscreen-swipe-keyguard", "r1-lockscreen-after-left-swipe-keyguard"),
    ("android", 411, 914, "android", "r1", "sort-menu", "r1-sort-menu-right"),
    ("android", 411, 914, "android", "baseline", "sort-menu", "b-sort-menu-right"),
    ("android", 411, 914, "android", "baseline", "favorites-empty", "b-favorites-empty"),
]


def main():
    errs = []
    with sync_playwright() as pw:
        b = pw.chromium.launch(executable_path=CHROME, headless=True, args=["--no-sandbox"])
        cur_key = None
        page = None
        for _, w, h, plat, design, scid, name in SHOTS:
            key = (plat, design)
            if key != cur_key:
                if page is not None:
                    page.context.close()
                file = "pc.html" if plat == "pc" else "mobile.html"
                ctx = b.new_context(viewport={"width": w, "height": h}, device_scale_factor=1)
                page = ctx.new_page()
                page.on("pageerror", lambda e: errs.append(str(e)))
                page.goto((LAB / file).as_uri() + f"?clean=1&freeze=1&design={design}")
                page.wait_for_function("window.LiltFrame && window.LiltFrame.ready === true")
                cur_key = key
            page.set_viewport_size({"width": w, "height": h})
            page.evaluate("""([d, scid]) => {
                if (LiltFrame.state.design !== d) LiltFrame.setDesign(d);
                if (d === 'r1') LiltFrame.setIA('new');
                LiltFrame.applyScene(scid);
            }""", [design, scid])
            if plat == "android" and scid == "player":
                # Position at a mid-lyric line so prev / cur / next all carry real text lines.
                page.evaluate("() => { LiltStore.S.position = 30; LiltStore.render({full:true}); }")
            page.wait_for_timeout(100)
            page.screenshot(path=str(OUT / f"{plat}-{name}.png"))
        b.close()
    print("Clean showcase done. Errors:", errs)


if __name__ == "__main__":
    main()
