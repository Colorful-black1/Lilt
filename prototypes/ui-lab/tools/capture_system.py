"""Capture system-level & companion scenes cleanly (fresh state per shot via LiltScenes deterministic reset)."""
import pathlib
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
LAB = ROOT / "prototypes/ui-lab"
OUT = ROOT / "base/app/checks/ui-html-lab/html-system"
OUT.mkdir(parents=True, exist_ok=True)
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"

ANDROID_SHOTS = [
    ("perm-prompt", "permission-prompt"),
    ("perm-dialog", "permission-system-dialog"),
    ("perm-denied", "permission-denied"),
    ("lockscreen", "lockscreen"),
    ("lockscreen-keyguard", "lockscreen-swipe-keyguard"),
    ("floating-unlocked", "floating-unlocked"),
    ("floating-locked", "floating-locked"),
    ("notification", "media-notification"),
    ("widget", "home-widget"),
    ("lyrics-viewer", "lyrics-viewer"),
    ("lyrics-edit", "lyrics-editor-page"),
    ("lyrics-search-offline", "lyrics-search-offline-fail"),
    ("queue-sheet", "queue-bottom-sheet"),
    ("tools-sheet-r1", "tools-bottom-sheet-r1"),
    ("player-overflow", "player-overflow-menu"),
    ("compact-360x640-player", "compact-player-360"),
    ("theme-genshin", "theme-genshin"),
    ("theme-neon", "theme-neon"),
]

PC_SHOTS = [
    ("mini-player", "pc-mini-player"),
    ("mini-clean", "pc-mini-player-clean"),
    ("dl-unlocked", "pc-dl-unlocked"),
    ("dl-locked", "pc-dl-locked"),
    ("tray-smtc", "pc-tray-smtc"),
    ("narrow-720-raw", "narrow-raw-bugs"),
    ("settings-raw", "settings-lyrics-raw"),
    ("theme-genshin", "theme-genshin"),
    ("theme-neon-player", "theme-neon-player"),
    ("theme-classic-light", "theme-classic-light"),
]


def main():
    errs = []
    with sync_playwright() as pw:
        b = pw.chromium.launch(executable_path=CHROME, headless=True, args=["--no-sandbox"])
        for plat, html, vp, shots in [
            ("android", "mobile.html", {"width": 411, "height": 914}, ANDROID_SHOTS),
            ("pc", "pc.html", {"width": 1180, "height": 780}, PC_SHOTS),
        ]:
            ctx = b.new_context(viewport=vp, device_scale_factor=1)
            page = ctx.new_page()
            page.on("pageerror", lambda e: errs.append(str(e)))
            for design in ("baseline", "r1"):
                ddir = OUT / design
                ddir.mkdir(exist_ok=True)
                for name, scid in shots:
                    page.goto((LAB / html).as_uri() + f"?clean=1&freeze=1&design={design}")
                    page.wait_for_function("window.LiltFrame && window.LiltFrame.ready === true", timeout=15000)
                    sc = page.evaluate("(id) => window.LiltScenes.byId(id)", scid)
                    vh = (sc or {}).get("viewportHint")
                    if vh:
                        page.set_viewport_size(vh)
                    page.evaluate("(id) => LiltFrame.applyScene(id)", scid)
                    page.wait_for_timeout(80)
                    page.screenshot(path=str(ddir / f"{plat}-{name}.png"))
                    if vh:
                        page.set_viewport_size(vp)
            ctx.close()
        b.close()
    print("System shots done. Errors:", errs)


if __name__ == "__main__":
    main()
