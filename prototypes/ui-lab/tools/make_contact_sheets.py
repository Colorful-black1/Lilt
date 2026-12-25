from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
PC = ROOT / "base/app/checks/ui-html-lab/reference/pc"
AND = ROOT / "base/app/checks/ui-html-lab/reference/android"
OUT = ROOT / "base/app/checks/ui-html-lab/contact-sheets"
OUT.mkdir(parents=True, exist_ok=True)


def sheet(paths, name, cols=3, tw=520):
    imgs = []
    for p in paths:
        p = Path(p)
        if not p.exists():
            continue
        im = Image.open(p).convert("RGB")
        ratio = tw / im.width
        th = int(im.height * ratio)
        im = im.resize((tw, th), Image.Resampling.LANCZOS)
        imgs.append((p.name, im, th))
    if not imgs:
        return
    cell_h = max(x[2] for x in imgs) + 28
    rows = (len(imgs) + cols - 1) // cols
    canvas = Image.new("RGB", (cols * (tw + 12) + 12, rows * (cell_h + 10) + 12), "#d8dce3")
    d = ImageDraw.Draw(canvas)
    for i, (label, im, th) in enumerate(imgs):
        r, c = divmod(i, cols)
        x = 12 + c * (tw + 12)
        y = 12 + r * (cell_h + 10)
        d.rectangle((x, y, x + tw, y + 24), fill="#ffffff")
        d.text((x + 6, y + 5), label, fill="#111111")
        canvas.paste(im, (x, y + 26))
    out = OUT / name
    canvas.save(out, quality=90)
    print(out)


def main():
    pc_mods = sorted([p for p in PC.glob("*.png") if any(p.name.startswith(f"{i}-modal") for i in range(36, 50)) or p.name.startswith("clean-modal") or p.name.startswith("clean-1")])
    for i in range(0, len(pc_mods), 6):
        sheet(pc_mods[i:i+6], f"pc-modals-{i//6+1}.jpg", cols=2, tw=580)
    pc_pages = sorted([p for p in PC.glob("*.png") if p.name[:2].isdigit() and int(p.name[:2]) <= 35])
    for i in range(0, len(pc_pages), 6):
        sheet(pc_pages[i:i+6], f"pc-pages-{i//6+1}.jpg", cols=2, tw=580)
    and_shots = sorted(AND.glob("*.png"))
    for i in range(0, len(and_shots), 9):
        sheet(and_shots[i:i+9], f"android-{i//9+1}.jpg", cols=3, tw=340)


if __name__ == "__main__":
    main()
