#!/usr/bin/env python3
"""Generate deterministic local audio fixtures for native reference captures and HTML UI Lab.

No network access. Audio is synthesized/encoded locally from Lilt's own Starter Music WAV files.
Outputs:
  - %TEMP%/opencode/lilt-ui-fixture/music/... (shared physical audio files)
  - prototypes/ui-lab/js/fixture-data.js (window.LILT_FIXTURE)
"""
from __future__ import annotations

import datetime as dt
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import time

ROOT = Path(__file__).resolve().parents[3]
APP = ROOT / "base" / "app"
STARTER = APP / "Starter Music"
WORK = Path(os.environ.get("LILT_FIXTURE_WORK", r"C:\Users\abcd\AppData\Local\Temp\opencode\lilt-ui-fixture"))
MUSIC = WORK / "music"
FFMPEG = shutil.which("ffmpeg") or r"E:\Software\ffmpeg-7.1-full_build\bin\ffmpeg.exe"

NOW = int(time.time())
DAY = 86400

# (album, artist, genre, year, duration_s, folder)
STARTER_SPECS = [
    ("Aurora Drift", "Lumen Field", "Ambient", 2021, 48, "Aurora Drift"),
    ("Aurora Drift", "Lumen Field", "Ambient", 2021, 52, "Aurora Drift"),
    ("Aurora Drift", "Lumen Field", "Ambient", 2021, 44, "Aurora Drift"),
    ("Paper Satellites", "Mira Vale", "Dream pop", 2023, 51, "Paper Satellites"),
    ("Paper Satellites", "Mira Vale", "Dream pop", 2023, 46, "Paper Satellites"),
    ("Paper Satellites", "Mira Vale", "Dream pop", 2023, 49, "Paper Satellites"),
    ("Night Transit", "Low Meridian", "Electronic", 2022, 55, "Night Transit"),
    ("Night Transit", "Low Meridian", "Electronic", 2022, 47, "Night Transit"),
    ("Field Notes", "Sable Coast", "Folk", 2024, 42, "Field Notes"),
    ("Field Notes", "Sable Coast", "Folk", 2024, 45, "Field Notes"),
]
STARTER_TITLES = [
    "Glass Horizon", "Soft Static", "Northlight",
    "Slow Orbit", "Paper Sky", "Cloudline",
    "Last Train", "Platform Four",
    "Moss & Morning", "Quiet Engine",
]
STARTER_FILES = [
    STARTER / "Aurora Drift" / "01 - Glass Horizon.wav",
    STARTER / "Aurora Drift" / "02 - Soft Static.wav",
    STARTER / "Aurora Drift" / "03 - Northlight.wav",
    STARTER / "Paper Satellites" / "01 - Slow Orbit.wav",
    STARTER / "Paper Satellites" / "02 - Paper Sky.wav",
    STARTER / "Paper Satellites" / "03 - Cloudline.wav",
    STARTER / "Night Transit" / "01 - Last Train.wav",
    STARTER / "Night Transit" / "02 - Platform Four.wav",
    STARTER / "Field Notes" / "01 - Moss & Morning.wav",
    STARTER / "Field Notes" / "02 - Quiet Engine.wav",
]

ZH_LINES = [
    ("晚风穿过空荡的站台", "The evening wind crosses the empty platform"),
    ("我把旧车票折成一只小船", "I fold the old ticket into a little boat"),
    ("城市在暮色里慢慢退后", "The city slowly drifts back in dusk"),
    ("灯光沿着地平线醒来", "Streetlights wake along the horizon"),
    ("你留下的歌还在耳边回旋", "The song you left still echoes nearby"),
    ("像潮水一遍遍绕过礁石", "Like tides turning around the rocks again"),
    ("如果夜色也有温度", "If the night itself had a temperature"),
    ("一定是窗外那片温柔的蓝", "It would be the tender blue outside the window"),
    ("我们把沉默唱成旋律", "We sing the silence into melody"),
    ("等下一班车穿过长街", "Waiting for the next train through the long street"),
    ("所有未说出口的话", "All the words left unspoken"),
    ("都落在清晨第一束光里", "Fall into the first light of morning"),
]

EN_LINES = [
    ("The city hums beneath the overpass", "城市在立交桥下轻轻低鸣"),
    ("We trace the wires into morning", "我们沿着电线走向清晨"),
    ("Every window holds a little weather", "每一扇窗都藏着一小片天气"),
    ("Every heartbeat keeps a measure", "每一次心跳都守着节拍"),
    ("Hold the quiet just a little longer", "让这份安静再停留一会儿"),
    ("Let the daylight cross the room", "让日光穿过整个房间"),
    ("Nothing here is lost forever", "这里没有什么是永远遗失的"),
    ("Only turning into sound", "只是都变成了声音"),
    ("Paper skies above the river", "河流上方的纸天空"),
    ("Carry us to higher ground", "带我们走向更高的地方"),
    ("When the last train leaves the station", "当末班车驶离车站"),
    ("We still know the way back home", "我们依然认得回家的路"),
]

PURE_MUSIC = "此歌曲为没有填词的纯音乐请您欣赏"


def timed_lrc(duration: float, lines: list[tuple[str, str]], bilingual: bool = True) -> str:
    count = min(len(lines), max(8, int(duration // 18)))
    usable = max(30.0, duration - 18.0)
    out = ["[00:00.80]♪"]
    for i in range(count):
        t = 4.0 + usable * (i / max(1, count - 1))
        m = int(t // 60)
        s = t - m * 60
        stamp = f"[{m:02d}:{s:05.2f}]"
        main, sub = lines[i]
        out.append(stamp + main)
        if bilingual:
            out.append(stamp + "//" + sub)
    end = duration - 2.5
    out.append(f"[{int(end // 60):02d}:{end % 60:05.2f}]♪")
    return "\n".join(out)


def plain_lrc(lines: list[str]) -> str:
    return "\n".join(lines)


def safe_file_stem(s: str) -> str:
    bad = '<>:"/\\|?*'
    return "".join("_" if c in bad else c for c in s).strip()


def ffmpeg_encode(src: Path, dst: Path, duration: float, kind: str, meta: dict | None, bitrate: str | None = None) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    cmd = [FFMPEG, "-hide_banner", "-loglevel", "error", "-y", "-stream_loop", "-1", "-i", str(src), "-t", f"{duration:.3f}", "-map_metadata", "-1"]
    if kind == "flac":
        cmd += ["-ar", "48000", "-c:a", "flac", "-sample_fmt", "s32"]
    elif kind == "mp3":
        cmd += ["-ar", "44100", "-c:a", "libmp3lame", "-b:a", bitrate or "192k", "-write_xing", "1"]
    elif kind == "m4a":
        cmd += ["-ar", "48000", "-c:a", "aac", "-b:a", bitrate or "256k", "-movflags", "+faststart"]
    elif kind == "ogg":
        cmd += ["-ar", "48000", "-c:a", "libvorbis", "-q:a", "5"]
    else:
        raise ValueError(kind)
    if meta:
        cmd += [
            "-metadata", f"title={meta['title']}",
            "-metadata", f"artist={meta['artist']}",
            "-metadata", f"album={meta['album']}",
            "-metadata", f"date={meta['year']}",
            "-metadata", f"track={meta['track']}",
            "-metadata", f"genre={meta.get('genre', '')}",
        ]
    cmd.append(str(dst))
    subprocess.run(cmd, check=True, timeout=120)


def fnv1a(text: str) -> int:
    h = 0xCBF29CE484222325
    for b in text.encode("utf-8"):
        h ^= b
        h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def hsv_hex(h: float, s: float, v: float) -> str:
    h = h % 360
    c = v * s
    x = c * (1 - abs((h / 60) % 2 - 1))
    m = v - c
    if h < 60: r, g, b = c, x, 0
    elif h < 120: r, g, b = x, c, 0
    elif h < 180: r, g, b = 0, c, x
    elif h < 240: r, g, b = 0, x, c
    elif h < 300: r, g, b = x, 0, c
    else: r, g, b = c, 0, x
    return "#{:02x}{:02x}{:02x}".format(int((r + m) * 255), int((g + m) * 255), int((b + m) * 255))


def mix_hex(a: str, b: str, t: float) -> str:
    av = [int(a[i:i+2], 16) for i in (1, 3, 5)]
    bv = [int(b[i:i+2], 16) for i in (1, 3, 5)]
    return "#{:02x}{:02x}{:02x}".format(*(round(x + (y - x) * t) for x, y in zip(av, bv)))


def cover_palette(seed: str, accent: str = "#EAA574") -> dict:
    h = fnv1a(seed)
    hue = h % 360
    hue2 = (hue + 38 + ((h >> 9) % 40)) % 360
    base = hsv_hex(hue, 0.32, 0.20)
    deep = hsv_hex(hue, 0.42, 0.11)
    tint = hsv_hex(hue2, 0.58, 0.82)
    glow = mix_hex(tint, accent, 0.35)
    return {"base": base, "deep": deep, "tint": tint, "glow": glow, "ink": "#F7F2E9"}


def build_tracks() -> list[dict]:
    tracks: list[dict] = []

    # 1..10 exact bundled starter files, untouched bytes.
    for i, (src, title, spec) in enumerate(zip(STARTER_FILES, STARTER_TITLES, STARTER_SPECS), start=1):
        album, artist, genre, year, duration, folder = spec
        dst = MUSIC / folder / src.name
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src, dst)
        sz = dst.stat().st_size
        tracks.append({
            "id": f"t{i:02d}", "relPath": dst.relative_to(MUSIC).as_posix(),
            "pcPath": str(dst), "pcKey": str(dst.resolve()).replace("/", "\\").lower(),
            "displayName": src.name, "title": title, "fileTitle": title, "artist": artist, "album": album,
            "genre": genre, "year": year, "track": (i - 1) % 3 + 1 if album == "Aurora Drift" else (i - 3 if album == "Paper Satellites" else (i - 6 if album == "Night Transit" else i - 8)),
            "duration": duration, "durationMs": duration * 1000, "format": "WAV", "sampleRate": 16000,
            "channels": 1, "size": sz, "bitrate": max(1, round(sz * 8 / duration / 1000)),
            "folder": folder, "sortKey": title.lower(), "initial": title[0].upper(), "isStarter": True,
            "untaggedFallback": False,
        })

    # Additional tagged tracks: (title, artist, album, genre, year, dur, folder, kind, bitrate, pinyin, initial)
    derived = [
        ("晚风经过旧车站", "林岚", "夜航西飞", "流行", 2024, 252, "华语/夜航西飞", "flac", None, "wan feng jing guo jiu che zhan", "W"),
        ("山海回声", "林岚", "夜航西飞", "流行", 2024, 236, "华语/夜航西飞", "flac", None, "shan hai hui sheng", "S"),
        ("凌晨两点的蓝", "林岚", "夜航西飞", "流行", 2024, 278, "华语/夜航西飞", "flac", None, "ling chen liang dian de lan", "L"),
        ("玻璃海与灯塔", "林岚", "夜航西飞", "流行", 2024, 221, "华语/夜航西飞", "flac", None, "bo li hai yu deng ta", "B"),
        ("归途有星光", "林岚", "夜航西飞", "流行", 2024, 245, "华语/夜航西飞", "flac", None, "gui tu you xing guang", "G"),
        ("雨后环线", "北岸乐队", "城市漫游指南", "摇滚", 2025, 228, "华语/城市漫游指南", "flac", None, "yu hou huan xian", "Y"),
        ("便利店灯火", "北岸乐队", "城市漫游指南", "摇滚", 2025, 202, "华语/城市漫游指南", "flac", None, "bian li dian deng huo", "B"),
        ("慢慢穿过人潮", "北岸乐队", "城市漫游指南", "摇滚", 2025, 256, "华语/城市漫游指南", "flac", None, "man man chuan guo ren chao", "M"),
        ("日落电台", "北岸乐队", "城市漫游指南", "摇滚", 2025, 239, "华语/城市漫游指南", "flac", None, "ri luo dian tai", "R"),
        ("城市轻轻晃", "北岸乐队", "城市漫游指南", "摇滚", 2025, 217, "华语/城市漫游指南", "flac", None, "cheng shi qing qing huang", "C"),
        ("信号丢失之前", "陈默", "雾中信号", "独立", 2023, 211, "华语/雾中信号", "mp3", "256k", "xin hao diu shi zhi qian", "X"),
        ("无人车站广播", "陈默", "雾中信号", "独立", 2023, 242, "华语/雾中信号", "mp3", "256k", "wu ren che zhan guang bo", "W"),
        ("逆光行走", "陈默", "雾中信号", "独立", 2023, 227, "华语/雾中信号", "mp3", "256k", "ni guang xing zou", "N"),
        ("白色噪音", "陈默", "雾中信号", "独立", 2023, 178, "华语/雾中信号", "mp3", "256k", "bai se zao yin", "B"),
        ("雾散以后", "陈默", "雾中信号", "独立", 2023, 264, "华语/雾中信号", "mp3", "256k", "wu san yi hou", "W"),
        ("月色落入海", "苏遥", "山海入梦", "国风", 2024, 224, "华语/山海入梦", "m4a", "256k", "yue se luo ru hai", "Y"),
        ("云深不知处", "苏遥", "山海入梦", "国风", 2024, 251, "华语/山海入梦", "m4a", "256k", "yun shen bu zhi chu", "Y"),
        ("长风渡星河", "苏遥", "山海入梦", "国风", 2024, 269, "华语/山海入梦", "m4a", "256k", "chang feng du xing he", "C"),
        ("梦里见青山", "苏遥", "山海入梦", "国风", 2024, 233, "华语/山海入梦", "m4a", "256k", "meng li jian qing shan", "M"),
        ("Glass Transit", "Neon Harbor", "Midnight Circuits", "Synthwave", 2025, 238, "Electronic/Midnight Circuits", "mp3", "320k", "glass transit", "G"),
        ("Afterimage Bloom", "Neon Harbor", "Midnight Circuits", "Synthwave", 2025, 248, "Electronic/Midnight Circuits", "mp3", "320k", "afterimage bloom", "A"),
        ("Velvet Current", "Neon Harbor", "Midnight Circuits", "Synthwave", 2025, 214, "Electronic/Midnight Circuits", "mp3", "320k", "velvet current", "V"),
        ("Parallel Lines", "Neon Harbor", "Midnight Circuits", "Synthwave", 2025, 229, "Electronic/Midnight Circuits", "mp3", "320k", "parallel lines", "P"),
        ("Low Tide Signal", "Neon Harbor", "Midnight Circuits", "Synthwave", 2025, 259, "Electronic/Midnight Circuits", "mp3", "320k", "low tide signal", "L"),
        ("Static Weather", "Neon Harbor", "Midnight Circuits", "Synthwave", 2025, 207, "Electronic/Midnight Circuits", "mp3", "320k", "static weather", "S"),
        ("Window Seat Rain", "Ellis Rowan", "Acoustic Sketches Vol. 2", "Folk", 2022, 196, "Acoustic/Sketches", "mp3", "192k", "window seat rain", "W"),
        ("Coffee at Dawn", "Ellis Rowan", "Acoustic Sketches Vol. 2", "Folk", 2022, 171, "Acoustic/Sketches", "mp3", "192k", "coffee at dawn", "C"),
        ("Paper Planes", "Ellis Rowan", "Acoustic Sketches Vol. 2", "Folk", 2022, 223, "Acoustic/Sketches", "mp3", "192k", "paper planes", "P"),
        ("Cedar & Smoke", "Ellis Rowan", "Acoustic Sketches Vol. 2", "Folk", 2022, 242, "Acoustic/Sketches", "mp3", "192k", "cedar smoke", "C"),
        ("A Very Long Song Title That Should Ellipsize Gracefully Even on Compact Windows", "Ellis Rowan", "Acoustic Sketches Vol. 2", "Folk", 2022, 247, "Acoustic/Sketches", "mp3", "192k", "a very long song title", "A"),
    ]
    for idx, item in enumerate(derived, start=11):
        title, artist, album, genre, year, dur, folder, kind, br, pinyin, initial = item
        stem = safe_file_stem(f"{(idx - 10):02d} - {title}" if not any(ord(c) > 127 for c in title) else f"{(idx - 10):02d} - {pinyin.title().replace(' ', '')}")
        # Keep filenames ASCII for robust adb push; tags carry the real Chinese titles.
        track_no = sum(1 for t in tracks if t["album"] == album) + 1
        ext = {"flac": "flac", "mp3": "mp3", "m4a": "m4a"}[kind]
        dst = MUSIC / folder / f"{track_no:02d}-{idx:02d}.{ext}"
        meta = {"title": title, "artist": artist, "album": album, "genre": genre, "year": year, "track": track_no}
        ffmpeg_encode(STARTER_FILES[(idx * 3) % len(STARTER_FILES)], dst, dur, kind, meta, br)
        sz = dst.stat().st_size
        fmt = {"flac": "FLAC", "mp3": "MP3", "m4a": "M4A"}[kind]
        tracks.append({
            "id": f"t{idx:02d}", "relPath": dst.relative_to(MUSIC).as_posix(), "pcPath": str(dst),
            "pcKey": str(dst.resolve()).replace("/", "\\").lower(),
            "displayName": dst.name, "title": title, "fileTitle": title, "artist": artist, "album": album,
            "genre": genre, "year": year, "track": track_no, "duration": dur, "durationMs": dur * 1000,
            "format": fmt, "sampleRate": 48000 if kind in ("flac", "m4a") else 44100, "channels": 1,
            "size": sz, "bitrate": max(1, round(sz * 8 / dur / 1000)), "folder": folder,
            "sortKey": pinyin, "initial": initial, "isStarter": False, "untaggedFallback": False,
        })

    # Filename fallback tracks: metadata deliberately stripped, filename parsed by app.
    fallbacks = [
        ("Aimer - After Rain.mp3", "After Rain", "Aimer", "mp3", "after rain", "A"),
        ("Jay Chou - Sunny Day.mp3", "Sunny Day", "Jay Chou", "mp3", "sunny day", "S"),
        ("01. Night Harbor - Blue Line.mp3", "Blue Line", "Night Harbor", "mp3", "blue line", "B"),
        ("7 Rings.mp3", "7 Rings", "Unknown artist", "mp3", "7 rings", "7"),
        ("林岚 - 海边来信.mp3", "海边来信", "林岚", "mp3", "hai bian lai xin", "H"),
    ]
    for j, (fname, title, artist, kind, sort_key, initial) in enumerate(fallbacks):
        idx = len(tracks) + 1
        dst = MUSIC / "Imports" / fname
        ffmpeg_encode(STARTER_FILES[(j + 1) % len(STARTER_FILES)], dst, 205 + j * 7, kind, None, "192k")
        sz = dst.stat().st_size
        tracks.append({
            "id": f"t{idx:02d}", "relPath": dst.relative_to(MUSIC).as_posix(), "pcPath": str(dst),
            "pcKey": str(dst.resolve()).replace("/", "\\").lower(), "displayName": fname,
            "title": title, "fileTitle": title, "artist": artist, "album": "Imports", "genre": "", "year": "",
            "track": 1 if fname.startswith("01.") else 0, "duration": 205 + j * 7, "durationMs": (205 + j * 7) * 1000,
            "format": "MP3", "sampleRate": 44100, "channels": 2, "size": sz, "bitrate": max(1, round(sz * 8 / (205 + j * 7) / 1000)),
            "folder": "Imports", "sortKey": sort_key, "initial": initial, "isStarter": False, "untaggedFallback": True,
        })

    # Two duplicate groups (same normalized title & artist, close duration, different bitrate/size).
    dups = [
        (11, "晚风经过旧车站", "林岚", "夜航西飞", 252.0, "mp3", "128k", "Backups/duplicates/backup-night-train.mp3"),
        (1, "Glass Horizon", "Lumen Field", "Aurora Drift", 48.0, "flac", None, "Backups/duplicates/glass-horizon-48k.flac"),
    ]
    for ref_idx, title, artist, album, dur, kind, br, rel in dups:
        idx = len(tracks) + 1
        dst = MUSIC / rel
        meta = {"title": title, "artist": artist, "album": album, "genre": "Archive", "year": 2024, "track": 1}
        ffmpeg_encode(STARTER_FILES[(ref_idx - 1) % 10], dst, dur, kind, meta, br)
        sz = dst.stat().st_size
        tracks.append({
            "id": f"t{idx:02d}", "relPath": dst.relative_to(MUSIC).as_posix(), "pcPath": str(dst),
            "pcKey": str(dst.resolve()).replace("/", "\\").lower(), "displayName": dst.name,
            "title": title, "fileTitle": title, "artist": artist, "album": album, "genre": "Archive", "year": 2024,
            "track": 1, "duration": int(round(dur)), "durationMs": int(round(dur)) * 1000,
            "format": "MP3" if kind == "mp3" else "FLAC", "sampleRate": 48000 if kind == "flac" else 44100,
            "channels": 1, "size": sz, "bitrate": max(1, round(sz * 8 / dur / 1000)), "folder": str(Path(rel).parent).replace("\\", "/"),
            "sortKey": title.lower() if title.isascii() else ("wan feng jing guo jiu che zhan" if "晚风" in title else title.lower()),
            "initial": "W" if "晚风" in title else "G", "isStarter": False, "untaggedFallback": False, "isDuplicateCopy": True,
        })

    # Attach lyrics, favourites, play counts, bookmarks, dates and colour palettes.
    now = NOW
    fav_ids = {1, 2, 4, 7, 11, 12, 16, 20, 26, 42}
    for i, t in enumerate(tracks):
        t["dateAdded"] = now - (len(tracks) - i) * 5400
        t["favorite"] = i + 1 in fav_ids
        t["favoriteAt"] = now - (len(tracks) - i) * 7200 if t["favorite"] else 0
        t["playCount"] = ((i * 7 + 3) % 29) if (i % 5 != 4 or i < 5) else 0
        t["lastPlayed"] = now - ((i * 3) % 70) * 3600 if t["playCount"] > 0 or i < 10 else None
        t["lyrics"] = ""
        t["lyricsOffsetMs"] = 0
        t["lyricsProvider"] = ""
        t["lyricsSource"] = "local"
        t["fetchStatus"] = "idle"
        t["fetchError"] = ""
        t["fetchCandidateCount"] = 0
        if i < 18 or i in (20, 21, 25, 26, 30):
            # Starter Glass Horizon gets deterministic bilingual timed lyrics so native captures have sync lines.
            lines = EN_LINES if (i in (0, 1, 2, 20, 21, 25, 30)) else ZH_LINES
            if i == 0:
                # Exact Glass Horizon lines, timed + Chinese translation.
                glass = [
                    ("The window hums a quiet tone", "窗沿低鸣着安静的音调"),
                    ("A room of light, a world our own", "一间有光的屋子，我们自己的世界"),
                    ("The city softens into blue", "城市在蓝色里慢慢柔软"),
                    ("And every hour leads to you", "每一个小时都把你带向我"),
                    ("Glass horizon, open wide", "玻璃地平线，向远处展开"),
                    ("Nothing here needs to hide", "这里没有什么需要躲藏"),
                    ("A steady pulse beneath the floor", "地板下稳定的脉搏"),
                    ("A little less, a little more", "少一分又多一点"),
                    ("Morning gathers at the edge", "晨光在边缘聚拢"),
                    ("A promise kept, a quiet pledge", "守住的诺言，安静的约定"),
                ]
                t["lyrics"] = timed_lrc(t["duration"], glass)
            else:
                t["lyrics"] = timed_lrc(t["duration"], lines)
            if i in (4, 11):
                t["lyricsProvider"] = "netease"
        elif i == 32:
            t["lyrics"] = plain_lrc(["窗外的云停了一整天", "我把唱片翻到另一面", "房间里有旧木头的味道", "时间慢得刚好"])
            t["lyricsSource"] = "user"
        elif i == 33:
            t["lyrics"] = PURE_MUSIC
        elif i == 19:
            t["lyrics"] = ""
            t["fetchStatus"] = "not_found"
        elif i == 22:
            t["lyrics"] = ""
            t["fetchStatus"] = "ambiguous"
            t["fetchCandidateCount"] = 3
        elif i == 23:
            t["lyrics"] = ""
            t["fetchStatus"] = "error"
            t["fetchError"] = "Network timeout after 10000 ms"
        elif i == 24:
            t["lyrics"] = ""
            t["fetchStatus"] = "instrumental"
        else:
            t["lyrics"] = ""
        # Fix lyrics_offset on one non-current track for testing.
        if i == 12:
            t["lyricsOffsetMs"] = 120
        t["bookmarks"] = []
        if i in (0, 10, 11, 19):
            t["bookmarks"] = [{"position": 24.0, "note": "副歌前的呼吸", "created": now - DAY}, {"position": 61.5, "note": "", "created": now - DAY // 2}]
        t["cover"] = cover_palette(t["album"])
        t["coverSeed"] = t["album"]
        t["androidMediaId"] = None
        t["androidAlbumId"] = (i * 37 + 11) * 100  # temporary deterministic fallback until AVD scan fills real MediaStore IDs
    return tracks


def write_wallpaper() -> str:
    # Original twilight gradient artwork used only as a local design preview for Custom theme.
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1000">
  <defs>
    <linearGradient id="sky" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#132238"/><stop offset="0.48" stop-color="#344f68"/><stop offset="1" stop-color="#d1926a"/>
    </linearGradient>
    <radialGradient id="sun" cx="68%" cy="34%" r="32%">
      <stop offset="0" stop-color="#ffd7a8" stop-opacity=".95"/><stop offset=".45" stop-color="#f3a879" stop-opacity=".45"/><stop offset="1" stop-color="#f3a879" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="hill" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#253848"/><stop offset="1" stop-color="#0d151f"/>
    </linearGradient>
  </defs>
  <rect width="1600" height="1000" fill="url(#sky)"/>
  <rect width="1600" height="1000" fill="url(#sun)"/>
  <circle cx="1088" cy="330" r="96" fill="#ffe2b8" opacity=".82"/>
  <path d="M0 650 C250 520 390 610 610 535 C820 465 1020 610 1230 530 C1410 465 1520 510 1600 490 L1600 1000 L0 1000Z" fill="#2c4454" opacity=".78"/>
  <path d="M0 745 C260 630 510 730 760 640 C1010 550 1260 710 1600 610 L1600 1000 L0 1000Z" fill="url(#hill)"/>
  <g fill="#fff2d2" opacity=".48">
    <circle cx="180" cy="140" r="2"/><circle cx="330" cy="210" r="1.6"/><circle cx="480" cy="120" r="1.8"/><circle cx="760" cy="170" r="2.2"/><circle cx="910" cy="95" r="1.5"/><circle cx="1320" cy="180" r="1.8"/>
  </g>
</svg>"""


def main() -> None:
    MUSIC.mkdir(parents=True, exist_ok=True)
    tracks = build_tracks()

    def keys(ids: list[int]) -> list[str]:
        return [tracks[i - 1]["pcKey"] for i in ids]

    playlists = [
        {"id": 101, "name": "夜里循环 · Late Night", "songs": keys([11, 1, 12, 16, 20, 2, 13, 4, 21, 7]) + ["c:\\lilt-fixture-missing\\moved-away-old-file.mp3"], "created": NOW - 12 * DAY, "updated": NOW - 2 * DAY},
        {"id": 102, "name": "通勤地铁 Line 4", "songs": keys([7, 8, 17, 18, 22, 23, 5, 6, 27, 28]), "created": NOW - 20 * DAY, "updated": NOW - DAY},
        {"id": 103, "name": "木吉他与白噪音", "songs": keys([9, 10, 26, 27, 28, 29, 30, 32]), "created": NOW - 8 * DAY, "updated": NOW - 3 * 3600},
        {"id": 104, "name": "雨中散步", "songs": keys([15, 19, 24, 33, 34, 35]), "created": NOW - 4 * DAY, "updated": NOW - 6 * 3600},
        {"id": 105, "name": "纯器乐专注 Instrumentals", "songs": keys([1, 2, 3, 4, 5, 6, 9, 10]), "created": NOW - 30 * DAY, "updated": NOW - 5 * DAY},
    ]
    queues = [
        {"id": 201, "name": "当前播放 · 全部精选", "songs": keys([1, 2, 11, 12, 16, 7, 20, 26, 4, 17, 13, 21, 9, 3, 28, 14]), "index": 2, "position": 23.4, "updated": NOW - 60},
        {"id": 202, "name": "夜航西飞 · 专辑", "songs": keys([11, 12, 13, 14, 15]), "index": 1, "position": 48.0, "updated": NOW - 3600},
        {"id": 203, "name": "深夜氛围备选", "songs": keys([16, 17, 18, 19, 21, 22, 23]), "index": 0, "position": 0.0, "updated": NOW - 7200},
    ]
    today = dt.date.today()
    listen_days = {(today - dt.timedelta(days=d)).isoformat(): sec for d, sec in [(0, 1480), (1, 4380), (2, 2160), (3, 5220), (4, 1890), (5, 3660), (6, 2820), (7, 2040), (8, 4110), (9, 1680)]}
    recent_searches = ["晚风", "Glass", "wfj g".replace(" ", ""), "林岚", "after rain", "zjl", "器乐", "Night Transit", "纯音乐"]

    playlists_zh = playlists  # Names intentionally mixed Chinese/English so zh/en UIs look natural.

    manifest = {
        "generatedAt": NOW,
        "version": 1,
        "musicRootPC": str(MUSIC.resolve()),
        "musicRootAndroid": "/sdcard/Music/LiltRef",
        "tracks": tracks,
        "playlists": playlists_zh,
        "queues": queues,
        "activeQueueId": 201,
        "currentTrackId": "t11",
        "currentPositionSec": 23.4,
        "listenDays": listen_days,
        "recentSearches": recent_searches,
        "duplicates": [
            {"title": "晚风经过旧车站", "artist": "林岚", "trackIds": ["t11", tracks[-2]["id"]]},
            {"title": "Glass Horizon", "artist": "Lumen Field", "trackIds": ["t01", tracks[-1]["id"]]},
        ],
        "missingRefs": [
            {"key": "c:\\lilt-fixture-missing\\moved-away-old-file.mp3", "title": "旧版现场录音（已移动）", "artist": "林岚", "album": "夜航西飞", "path": "C:\\Music\\Old\\moved-away-old-file.mp3"},
        ],
    }

    out_js = ROOT / "prototypes" / "ui-lab" / "js" / "fixture-data.js"
    out_js.parent.mkdir(parents=True, exist_ok=True)
    out_js.write_text("/* Auto-generated by tools/make_fixture.py — shared native reference & HTML UI Lab data. */\nwindow.LILT_FIXTURE = " + json.dumps(manifest, ensure_ascii=False, indent=2) + ";\n", encoding="utf-8")

    asset_dir = ROOT / "prototypes" / "ui-lab" / "assets"
    asset_dir.mkdir(parents=True, exist_ok=True)
    (asset_dir / "wallpaper-default.svg").write_text(write_wallpaper(), encoding="utf-8")
    (WORK / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"Fixture ready: {len(tracks)} tracks, {len(playlists)} playlists, {len(queues)} queues")
    print(f"Music root: {MUSIC}")
    print(f"JS manifest: {out_js}")


if __name__ == "__main__":
    main()
