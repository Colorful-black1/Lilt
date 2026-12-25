"""Extract bilingual app.t / t string pairs per source file for parity audits."""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
PAT = re.compile(r'(?:app\.t|\bt)\(\s*"((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"')

PC_FILES = [
    "base/app/src/ui/pages.rs",
    "base/app/src/ui/shell.rs",
    "base/app/src/ui/now_playing.rs",
    "base/app/src/ui/common.rs",
    "base/app/src/ui/dialogs.rs",
    "base/app/src/ui/companion.rs",
    "base/app/src/ui/title_bar.rs",
    "base/app/src/ui/library_onboarding.rs",
]

AN_ROOT = "base/app/android/app/src/main/java/dev/lilt/player"
AN_FILES = [
    "ui/SettingsScreen.kt", "ui/HomeScreen.kt", "ui/LibraryScreens.kt",
    "ui/PlayerScreen.kt", "ui/LyricsPlayerScreen.kt", "ui/LyricsScreen.kt",
    "ui/LyricsSearchDialog.kt", "ui/Components.kt", "ui/LibraryDetailScreens.kt",
    "ui/PlaylistScreen.kt", "ui/QueueDetailScreen.kt", "ui/QueuesScreen.kt",
    "ui/SearchScreen.kt", "ui/QuarkFinderScreen.kt", "ui/EqualizerScreen.kt",
    "ui/TagEditorScreen.kt", "ui/LockScreenScreen.kt", "ui/MissingFilesScreen.kt",
    "ui/DuplicatesScreen.kt", "ui/RulesScreen.kt", "ui/DeleteSongDialog.kt",
    "ui/AddToPlaylistSheet.kt", "ui/AddSongsToPlaylistSheet.kt", "MainActivity.kt",
]


def main():
    out = {}
    for rel in PC_FILES:
        text = (ROOT / rel).read_text(encoding="utf-8")
        pairs = []
        seen = set()
        for en, zh in PAT.findall(text):
            if (en, zh) not in seen:
                seen.add((en, zh))
                pairs.append([en, zh])
        out[rel] = pairs
        print(f"=== {rel} ({len(pairs)}) ===")
        if "--full" in sys.argv:
            print(" ; ".join(f"{a} | {b}" for a, b in pairs))
    for rel in AN_FILES:
        full = f"{AN_ROOT}/{rel}"
        text = (ROOT / full).read_text(encoding="utf-8")
        pairs = []
        seen = set()
        for en, zh in PAT.findall(text):
            if (en, zh) not in seen:
                seen.add((en, zh))
                pairs.append([en, zh])
        out[full] = pairs
        print(f"=== {full} ({len(pairs)}) ===")
        if "--full" in sys.argv:
            print(" ; ".join(f"{a} | {b}" for a, b in pairs))
    (ROOT / "prototypes/ui-lab/tools/source-strings.json").write_text(
        json.dumps(out, ensure_ascii=False, indent=2), encoding="utf-8"
    )


if __name__ == "__main__":
    main()
