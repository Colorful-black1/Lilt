"""Capture paired Baseline vs R1 clean screenshots and build comparison sheets."""
import pathlib
from PIL import Image, ImageDraw, ImageFont
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
LAB = ROOT / "prototypes/ui-lab"
OUT = ROOT / "base/app/checks/ui-html-lab/html-pairs"
OUT.mkdir(parents=True, exist_ok=True)
CHROME = r"C:\Program Files\Google\Chrome\Application\chrome.exe"

PC_SCENES = [
    ("folders/home", "pc-home-folders"),
    ("songs", "songs"),
    ("albums", "albums"),
    ("playlist-detail", "playlist-detail"),
    ("queues", "queues"),
    ("player", "player"),
    ("lyrics-search-modal", "lyrics-search"),
    ("add-to-playlist", "modal-add-to-playlist"),
    ("delete-song", "delete-file"),
    ("equalizer", "equalizer"),
    ("settings", "settings-general"),
    ("leaderboard", "leaderboard"),
]

ANDROID_SCENES = [
    ("home", "home-dashboard"),
    ("songs/library", "songs"),
    ("favorites", "favorites"),
    ("album-detail", "album-detail"),
    ("playlist-detail", "playlist-detail"),
    ("queues", "queues"),
    ("player", "player"),
    ("lyrics-viewer", "lyrics-viewer"),
    ("lyrics-editor", "lyrics-editor-page"),
    ("lyrics-search", "lyrics-search"),
    ("add-to-playlist", "modal-add-to-playlist"),
    ("tools-sheet / queue-sheet", "tools-bottom-sheet-r1"),
    ("settings-appearance", "settings-general"),
    ("equalizer", "equalizer"),
    ("player-overflow/tools", "player-overflow-menu"),
    ("delete-file", "delete-file"),
]


def font(sz):
    try:
        return ImageFont.truetype("msyh.ttc", sz)
    except Exception:
        return ImageFont.load_default()


def main():
    errors = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=CHROME, headless=True, args=["--no-sandbox"])
        for plat, html, vp, scene_list in [
            ("pc", "pc.html", {"width": 1180, "height": 780}, PC_SCENES),
            ("android", "mobile.html", {"width": 411, "height": 914}, ANDROID_SCENES),
        ]:
            ctx = browser.new_context(viewport=vp, device_scale_factor=1)
            page = ctx.new_page()
            page.on("pageerror", lambda e, p=plat: errors.append(f"{p}: {e}"))
            for design in ("baseline", "r1"):
                pdir = OUT / design
                pdir.mkdir(exist_ok=True)
                page.goto((LAB / html).as_uri() + f"?clean=1&freeze=1&design={design}")
                page.wait_for_function("window.LiltFrame && window.LiltFrame.ready === true", timeout=15000)
                for idx, (label, scid) in enumerate(scene_list):
                    page.evaluate("([d, scid]) => { LiltFrame.setDesign(d); if (d === 'r1') LiltFrame.setIA('new'); LiltFrame.applyScene(scid); }", [design, scid])
                    # Apply per-scene viewport hint if present (e.g. narrow now playing, compact 360x640)
                    page.evaluate("() => document.fonts && document.fonts.ready")
                    page.wait_for_timeout(60)
                    fname = f"{plat}-{idx:02d}-{scid}.png"
                    page.screenshot(path=str(pdir / fname))

            # Special narrow PC shots at 720x540
            if plat == "pc":
                for design in ("baseline", "r1"):
                    page.set_viewport_size({"width": 720, "height": 540})
                    page.goto((LAB / html).as_uri() + f"?clean=1&freeze=1&design={design}&route=player")
                    page.wait_for_function("window.LiltFrame && window.LiltFrame.ready === true", timeout=15000)
                    page.evaluate("() => { if (LiltFrame.state.design === 'r1') LiltFrame.setIA('new'); }")
                    page.wait_for_timeout(80)
                    page.screenshot(path=str(OUT / design / "pc-99-narrow720x540-player.png"))
                page.set_viewport_size(vp)
            ctx.close()
        browser.close()

    # Build sheets
    try:
        font(16)
    except Exception:
        pass

    # PC pair sheets: 3 pairs stacked, each baseline 660px wide + r1 660px wide
    for group_idx in range(0, len(PC_SCENES), 3):
        chunk = PC_SCENES[group_idx:group_idx + 3]
        # narrow special appended at end
        cell_w, cell_h = 660, 436
        sheet = Image.new("RGB", (cell_w * 2 + 30, (cell_h + 34) * len(chunk) + 16), (28, 30, 34))
        dr = ImageDraw.Draw(sheet)
        for r, (label, scid) in enumerate(chunk):
            y0 = 12 + r * (cell_h + 34)
            for c, d in enumerate(("baseline", "r1")):
                p = OUT / d / f"pc-{group_idx + r:02d}-{scid}.png"
                if not p.exists():
                    continue
                im = Image.open(p).convert("RGB").resize((cell_w, cell_h), Image.LANCZOS)
                x = 12 + c * (cell_w + 8)
                dr.text((x + 4, y0 + 4), f"{'现状 Baseline' if d == 'baseline' else 'R1 声场'} · {label}", fill=(235, 170, 115) if d == 'r1' else (210, 215, 225), font=font(15))
                sheet.paste(im, (x, y0 + 28))
        # append narrow pair on last sheet if space? Make separate narrow sheet below.
        sheet.save(OUT / f"pc-pair-sheet-{group_idx // 3 + 1}.jpg", quality=88)

    # Narrow 720x540 pair sheet
    narrow = Image.new("RGB", (1440, 600), (28, 30, 34))
    ndr = ImageDraw.Draw(narrow)
    for c, d in enumerate(("baseline", "r1")):
        p = OUT / d / "pc-99-narrow720x540-player.png"
        im = Image.open(p).convert("RGB").resize((700, 525), Image.LANCZOS)
        x = 10 + c * 720
        ndr.text((x, 8), f"{'Baseline' if d == 'baseline' else 'R1'} · 720×540 Player", fill=(235, 200, 150), font=font(16))
        narrow.paste(im, (x, 32))
    narrow.save(OUT / "pc-pair-narrow-720x540.jpg", quality=90)

    # Android pair sheets: 2 pairs (4 phones) per row, 2 rows per sheet -> 4 scenes per sheet
    for group_idx in range(0, len(ANDROID_SCENES), 4):
        chunk = ANDROID_SCENES[group_idx:group_idx + 4]
        pw_, ph_ = 360, 801  # scaled down slightly for 4-col layout
        sheet_w = 4 * (pw_ + 12) + 16
        sheet_h = 2 * (ph_ + 38) + 20
        sheet = Image.new("RGB", (sheet_w, sheet_h), (28, 30, 34))
        dr = ImageDraw.Draw(sheet)
        for i, (label, scid) in enumerate(chunk):
            row, pair = divmod(i, 2)
            for c, d in enumerate(("baseline", "r1")):
                col = pair * 2 + c
                # Handle alias for tools-vs-queue sheet scene 11 baseline -> use queue-bottom-sheet for Baseline instead!
                actual_scid = scid
                if scid == "tools-bottom-sheet-r1" and d == "baseline":
                    actual_scid = "queue-bottom-sheet"
                fname = f"android-{group_idx + i:02d}-{actual_scid}.png"
                p = OUT / d / fname
                if not p.exists():
                    cand = list((OUT / d).glob(f"android-{group_idx + i:02d}-*.png"))
                    if cand:
                        p = cand[0]
                x = 12 + col * (pw_ + 12)
                y = 10 + row * (ph_ + 38)
                title = f"{'现状 B' if d == 'baseline' else 'R1'} · {label[:26]}"
                dr.text((x + 2, y + 4), title, fill=(235, 170, 115) if d == "r1" else (215, 220, 230), font=font(14))
                if p.exists():
                    im = Image.open(p).convert("RGB").resize((pw_, ph_), Image.LANCZOS)
                    sheet.paste(im, (x, y + 30))
        sheet.save(OUT / f"android-pair-sheet-{group_idx // 4 + 1}.jpg", quality=88)

    print(f"Pairs captured. Errors: {errors}")


if __name__ == "__main__":
    main()
