"""Regenerate base/app/assets/zh_t2s.tsv from OpenCC plus a small supplement.

OpenCC's Traditional -> Simplified table intentionally keeps characters that are
also valid in Simplified Chinese, such as 著 (zhù, "famous") and 祇. Lyrics from
Taiwan and Hong Kong mostly use 著 as the aspect particle (zhe) and 祇 as
"only", so the supplement adds those readings while preserving the common zhù
words as phrases. Longest match in the apps makes the phrase entries win.

Usage: python -X utf8 base/app/tools/gen_zh_t2s.py
"""

from pathlib import Path
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "zh_t2s.tsv"
BASE = "https://raw.githubusercontent.com/BYVoid/OpenCC/master/data/dictionary/"
UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"

SUPPLEMENT = {
    # Aspect particle / zhuó readings.
    "著": "着",
    # zhù readings that stay 著 in Simplified Chinese.
    "著名": "著名",
    "著作": "著作",
    "著者": "著者",
    "著書": "著书",
    "著錄": "著录",
    "著稱": "著称",
    "顯著": "显著",
    "昭著": "昭著",
    "原著": "原著",
    "巨著": "巨著",
    "論著": "论著",
    "編著": "编著",
    "遺著": "遗著",
    "專著": "专著",
    # 祇 is "only" in Hong Kong and Taiwan lyrics; the mainland form is 只.
    "祇": "只",
}


def fetch(name: str) -> str:
    request = Request(BASE + name, headers={"User-Agent": UA})
    with urlopen(request, timeout=40) as response:
        return response.read().decode("utf-8")


def main() -> None:
    rows: dict[str, str] = {}
    for name, phrases_only in (("TSCharacters.txt", False), ("TSPhrases.txt", True)):
        for line in fetch(name).splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split("\t")
            if len(parts) < 2 or not parts[0] or not parts[1]:
                continue
            key = parts[0]
            value = parts[1].split(" ")[0]
            if not value:
                continue
            if not phrases_only and len(key) != 1:
                continue
            rows[key] = value
    rows.update(SUPPLEMENT)

    lines = [
        "# Traditional to Simplified Chinese table",
        "# Source: OpenCC data/dictionary/TSCharacters.txt + TSPhrases.txt",
        "# License: Apache-2.0 (https://github.com/BYVoid/OpenCC)",
        "# Supplement: see base/app/tools/gen_zh_t2s.py",
        "# Format: traditional<TAB>simplified",
    ]
    for key in sorted(rows, key=lambda value: (len(value), value)):
        lines.append(f"{key}\t{rows[key]}")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {OUT} ({len(rows)} entries, {OUT.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
