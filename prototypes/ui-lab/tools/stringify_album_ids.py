"""Convert 64-bit MediaStore androidAlbumId numbers in fixture-data.js to strings
so JS float64 parsing never rounds away their modulo-5 palette index."""
import pathlib
import re

p = pathlib.Path(__file__).resolve().parents[1] / "js/fixture-data.js"
src = p.read_text(encoding="utf-8")


def repl(m):
    val = m.group(1)
    if val.startswith('"'):
        return m.group(0)
    return f'"androidAlbumId": "{val}"'


out, n = re.subn(r'"androidAlbumId"\s*:\s*(-?\d+)', repl, src)
p.write_text(out, encoding="utf-8")
print(f"Converted {n} androidAlbumId values to strings.")
