# Online lyrics

Lilt can fill missing lyrics from three services: NetEase Cloud Music, QQ Music
and LRCLIB. The feature is optional and can be turned off in Settings.

## Sources and order

`Settings → Lyrics → Preferred source` (desktop) and `设置 → 歌词 → 首选歌词源`
(Android) select one of:

| Value | Order |
|---|---|
| Automatic (default) | NetEase → QQ Music → LRCLIB |
| NetEase | NetEase only |
| QQ Music | QQ Music only |
| LRCLIB | LRCLIB only |

Automatic mode stops at the first service with a credible recording
(normalized title + artist match, runtime within 5 s). A manual “versions”
search queries every service so the user can pick another timing or edition;
the picker is capped at the 10 highest-ranked results.

NetEase and QQ Music are public web endpoints, not official open APIs. They need
no key or account, but they can change or rate-limit without notice, which is why
the chain is selectable and LRCLIB remains as a fallback. The requests identify
themselves with Lilt's User-Agent and are spaced by at least 500 ms.

## Data sent

For NetEase, QQ Music and LRCLIB:

- track title
- artist
- album (LRCLIB only; the domestic search uses title + artist)
- duration (used for matching)

No audio file, file path, listening history, account or device identifier is
uploaded. There is no advertising, analytics or crash-reporting SDK in either
build. The request hosts are `music.163.com`, `c.y.qq.com` and `lrclib.net`.

## Flow

1. A track starts without local lyrics (no `Lyrics/*.lrc` sidecar or embedded text on
   desktop, no `lyrics` row on Android).
2. The app checks a local lookup cache. Not-found results are kept for 7 days,
   instrumentals for 30 days, ambiguous results for 1 day and network errors for 10
   minutes. A user who cleared a song's lyrics is remembered separately and is not
   queried again automatically.
3. The provider chain is queried. For each service, the search hits are filtered by
   normalized title, sorted by artist match and runtime, and only the two closest
   candidates have their lyrics fetched.
4. Candidates are scored by normalized title, artist and duration:
   - the best-ranked recording is written automatically;
   - when several distinct recordings exist (studio vs. live, different master,
     runtime > 2.5 s apart), the best-ranked one is still applied immediately so
     lyrics appear without a manual choice, while the alternatives stay available
     through **Lyrics search** and the source label shows `N versions`;
   - an instrumental record is marked as instrumental;
   - nothing close is cached as not found.
5. A song that already has lyrics keeps them. The lyrics panel always offers
   **Lyrics search**, which searches every provider by an editable keyword (default
   `title artist`), lists the results without dropping unrelated titles, and previews
   one before saving. When the first result has no lyric, the dialog automatically
   tries the next few results instead of stopping on an empty preview. Choosing a
   version replaces the lyrics and updates the source badge, without touching the
   per-song offset.

Desktop stores lyrics in a `Lyrics` subfolder beside the audio plus the state cache.
Android stores text in Room and keeps lookup state in `lyrics_fetch_state` (Room v10).
The Room migration clears only that lookup state so cached misses do not block the new
providers.

## Simplified Chinese and translations

- **Convert to Simplified Chinese** (default on) converts Traditional characters
  before saving. It applies to every online source, including LRCLIB, and leaves
  timestamps untouched. The shared table is `base/app/assets/zh_t2s.tsv`, generated
  from OpenCC by `base/app/tools/gen_zh_t2s.py`. Android loads the same file from
  assets.
- **Show translation** (default on) uses NetEase's `tlyric` and QQ's `trans` fields.
  Translation lines are stored in the same LRC text with a `//` marker and the
  original timestamp:

  ```text
  [00:09.48]The club isn't the best place to find a lover
  [00:09.48]// 夜店不是寻找情人的好地方
  ```

  The parsers fold these into one bilingual entry, so highlighting, seeking and
  line counts still work on the original lines. The now-playing page (desktop),
  desktop lyrics and the Android full-lyrics screen render the translation smaller
  and dimmer. Compact surfaces (mini player, Android lock screen, floating lyrics)
  show only the original line.

## LRCLIB requirements

LRCLIB asks clients to identify themselves. Lilt sends:

```text
User-Agent: Lilt/0.2.6 (https://github.com/Colorful-black1/Lilt)
```

Requests are serialized on desktop and spaced by at least 500 ms (350 ms inside the
Android LRCLIB fallback search). A `429` response is honoured with its `Retry-After`
value. Response bodies are bounded (2 MB per search).

LRCLIB occasionally returns `null` for fields such as `duration`. These fields are
treated as their default values instead of rejecting the whole search result.

LRCLIB is a free community service, not an official lyrics store. A miss does not mean the
track has no lyrics; it can be added to LRCLIB later. The local cache is deliberately
short for misses.

## Privacy and control

- **Settings → Lyrics → Fetch lyrics while playing** has a master switch. Turning it off
  stops automatic and manual online lookups.
- **Preferred source** pins one service or keeps the automatic chain.
- **Convert to Simplified Chinese** and **Show translation** are independent switches.
- The lookup cache can be cleared; clearing it does not delete lyrics. The cache file
  carries a provider generation, so upgrading clears old misses once without touching
  saved lyrics.
- Clearing a song's lyrics marks it as user-cleared, so it is not silently re-fetched.
- A backup includes lyrics text/source/provider, but never credentials. The old AI
  fallback and its saved API key have been removed; any previously saved AI lyrics stay
  as user-owned local lyrics.

## Copyright and service terms

Lyrics are user-requested content. The app does not bundle lyrics and does not publish
them. Users are responsible for complying with local copyright rules and with the terms of
NetEase, QQ Music and LRCLIB. NetEase and QQ Music are queried through their public web
endpoints as a convenience, not as an official API; do not use Lilt to bulk scrape them
or any other service.
