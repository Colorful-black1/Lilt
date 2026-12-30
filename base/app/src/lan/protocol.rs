//! Wire protocol and SSE parser for Lilt's phone-library LAN sharing (v1).
//! The Android implementation lives in `dev.lilt.player.lan`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const LAN_PROTOCOL: u32 = 1;
pub const LAN_DISCOVERY_PORT: u16 = 47821;
pub const LAN_HTTP_PORT: u16 = 47823;
pub const LAN_CACHE_LIMIT_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredPhone {
    pub phone_id: String,
    pub phone_name: String,
    pub host: String,
    pub port: u16,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DiscoveryReply {
    pub lilt: u32,
    #[serde(rename = "type")]
    pub kind: String,
    pub protocol: u32,
    #[serde(rename = "phoneId")]
    pub phone_id: String,
    #[serde(rename = "phoneName")]
    pub phone_name: String,
    pub port: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    #[serde(default)]
    pub ok: bool,
    pub protocol: u32,
    pub phone_id: String,
    pub phone_name: String,
    pub session_token: String,
    pub session_id: String,
    pub min_play_percent: u32,
    #[serde(default)]
    pub library_revision: String,
    #[serde(default)]
    pub stats_revision: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSong {
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub album_id: i64,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub track: u32,
    #[serde(default)]
    pub year: u32,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub date_added: u64,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub favorite_at: u64,
    #[serde(default)]
    pub play_count: u32,
    #[serde(default)]
    pub last_played_at: u64,
}

impl RemoteSong {
    pub fn display_title(&self) -> &str {
        if self.title.trim().is_empty() {
            if self.display_name.trim().is_empty() {
                "Untitled"
            } else {
                &self.display_name
            }
        } else {
            &self.title
        }
    }

    pub fn display_artist(&self) -> &str {
        if self.artist.trim().is_empty() {
            "Unknown artist"
        } else {
            &self.artist
        }
    }

    pub fn duration_secs(&self) -> f64 {
        self.duration_ms as f64 / 1000.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemotePlaylist {
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub song_ids: Vec<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub phone_id: String,
    #[serde(default)]
    pub phone_name: String,
    #[serde(default)]
    pub songs: Vec<RemoteSong>,
    #[serde(default)]
    pub playlists: Vec<RemotePlaylist>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSongState {
    pub id: u64,
    #[serde(default)]
    pub play_count: u32,
    #[serde(default)]
    pub last_played_at: u64,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub favorite_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RemoteHistoryEntry {
    pub id: u64,
    #[serde(default)]
    pub played_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StatsSnapshot {
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub states: Vec<RemoteSongState>,
    #[serde(default)]
    pub history: Vec<RemoteHistoryEntry>,
    #[serde(default)]
    pub listen_days: BTreeMap<String, u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsPayload {
    pub text: String,
    #[serde(default)]
    pub offset_ms: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OutboxEvent {
    pub kind: String,
    pub event_id: String,
    pub media_id: u64,
    pub occurred_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_ms: Option<u64>,
}

impl OutboxEvent {
    pub fn play_started(event_id: String, media_id: u64, occurred_at: u64) -> Self {
        Self {
            kind: "play_started".to_owned(),
            event_id,
            media_id,
            occurred_at,
            play_id: None,
            total_ms: None,
        }
    }

    pub fn play_counted(event_id: String, media_id: u64, occurred_at: u64) -> Self {
        Self {
            kind: "play_counted".to_owned(),
            event_id,
            media_id,
            occurred_at,
            play_id: None,
            total_ms: None,
        }
    }

    pub fn listen(
        event_id: String,
        play_id: String,
        media_id: u64,
        total_ms: u64,
        occurred_at: u64,
    ) -> Self {
        Self {
            kind: "listen".to_owned(),
            event_id,
            media_id,
            occurred_at,
            play_id: Some(play_id),
            total_ms: Some(total_ms),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct EventsRequest {
    pub events: Vec<OutboxEvent>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventResult {
    pub event_id: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EventsResponse {
    #[serde(default)]
    pub results: Vec<EventResult>,
    #[serde(default)]
    pub stats_revision: String,
}

/// Incremental `text/event-stream` parser. Feed one line at a time (without the
/// trailing CR/LF); a blank line dispatches the accumulated event.
#[derive(Default)]
pub struct SseParser {
    event: Option<String>,
    data: Vec<String>,
    id: Option<String>,
    retry: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SseMessage {
    pub event: String,
    pub data: String,
    pub id: Option<String>,
    pub retry: Option<u64>,
}

impl SseParser {
    pub fn push_line(&mut self, raw_line: &str) -> Option<SseMessage> {
        let line = raw_line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            return self.dispatch();
        }
        if line.starts_with(':') {
            return None;
        }
        let (field, value) = match line.split_once(':') {
            Some((field, value)) => (field, value.strip_prefix(' ').unwrap_or(value)),
            None => (line, ""),
        };
        match field {
            "event" => self.event = Some(value.to_owned()),
            "data" => self.data.push(value.to_owned()),
            "id" => self.id = Some(value.to_owned()),
            "retry" => {
                if let Ok(ms) = value.parse::<u64>() {
                    self.retry = Some(ms);
                }
            }
            _ => {}
        }
        None
    }

    fn dispatch(&mut self) -> Option<SseMessage> {
        if self.data.is_empty() {
            self.event = None;
            return None;
        }
        let message = SseMessage {
            event: self.event.take().unwrap_or_else(|| "message".to_owned()),
            data: self.data.join("\n"),
            id: self.id.clone(),
            retry: self.retry,
        };
        self.data.clear();
        self.retry = None;
        Some(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sse_parser_handles_comments_multiline_data_and_crlf() {
        let mut parser = SseParser::default();
        assert!(parser.push_line(": ping\r").is_none());
        assert!(parser.push_line("event: library.changed\r").is_none());
        assert!(parser.push_line("data: {\"a\":1}\r").is_none());
        assert!(parser.push_line("data: second\r").is_none());
        let message = parser.push_line("").expect("event dispatched");
        assert_eq!(message.event, "library.changed");
        assert_eq!(message.data, "{\"a\":1}\nsecond");
        assert!(parser.push_line("").is_none(), "no duplicate dispatch");
    }

    #[test]
    fn sse_parser_accepts_raw_lines_with_line_endings() {
        // The blocking reader passes read_line() output verbatim, including
        // the trailing newline; this was the cause of a real SSE stall.
        let mut parser = SseParser::default();
        assert!(parser.push_line("event: ready\n").is_none());
        assert!(parser
            .push_line("data: {\"libraryRevision\":\"a\"}\n")
            .is_none());
        let message = parser.push_line("\n").expect("blank line dispatches");
        assert_eq!(message.event, "ready");
        assert_eq!(message.data, "{\"libraryRevision\":\"a\"}");
    }

    #[test]
    fn sse_parser_keeps_event_id_and_handles_unknown_fields() {
        let mut parser = SseParser::default();
        parser.push_line("id: 42");
        parser.push_line("retry: 3000");
        parser.push_line("foo: bar");
        parser.push_line("data: {}");
        let message = parser.push_line("").expect("event dispatched");
        assert_eq!(message.event, "message");
        assert_eq!(message.id.as_deref(), Some("42"));
        assert_eq!(message.retry, Some(3000));
    }

    #[test]
    fn parses_phone_pair_library_and_stats_payloads() {
        let session: SessionInfo = serde_json::from_str(
            r#"{"ok":true,"protocol":1,"phoneId":"phone-1","phoneName":"Pixel","sessionToken":"abc","sessionId":"s1","minPlayPercent":30,"libraryRevision":"r1","statsRevision":"s1"}"#,
        )
        .unwrap();
        assert_eq!(session.phone_id, "phone-1");
        assert_eq!(session.min_play_percent, 30);
        let library: LibrarySnapshot = serde_json::from_str(
            r#"{"revision":"r1","phoneId":"phone-1","phoneName":"Pixel","songs":[{"id":7,"title":"Song","artist":"Artist","album":"Album","albumId":3,"folder":"Music","displayName":"07.mp3","durationMs":1500,"track":1,"year":2024,"mime":"audio/mpeg","size":99,"dateAdded":100,"favorite":true,"favoriteAt":200,"playCount":2,"lastPlayedAt":300}],"playlists":[{"id":4,"name":"List","createdAt":1,"songIds":[7]}]}"#,
        )
        .unwrap();
        assert_eq!(library.songs[0].id, 7);
        assert_eq!(library.songs[0].duration_secs(), 1.5);
        assert_eq!(library.playlists[0].song_ids, vec![7]);
        let stats: StatsSnapshot = serde_json::from_str(
            r#"{"revision":"s1","states":[{"id":7,"playCount":2,"lastPlayedAt":300,"favorite":true,"favoriteAt":200}],"history":[{"id":7,"playedAt":300}],"listenDays":{"2026-12-30":5}}"#,
        )
        .unwrap();
        assert_eq!(stats.states[0].play_count, 2);
        assert_eq!(stats.listen_days.get("2026-12-30"), Some(&5));
    }

    #[test]
    fn event_json_uses_camel_case_wire_fields() {
        let event = OutboxEvent::listen(
            "event-1".to_owned(),
            "play-1".to_owned(),
            7,
            1500,
            1_700_000_000_000,
        );
        let value = serde_json::to_value(&event).unwrap();
        assert_eq!(value["kind"], "listen");
        assert_eq!(value["eventId"], "event-1");
        assert_eq!(value["mediaId"], 7);
        assert_eq!(value["playId"], "play-1");
        assert_eq!(value["totalMs"], 1500);
        assert_eq!(value["occurredAt"], 1_700_000_000_000u64);
        let started = OutboxEvent::play_started("e".into(), 2, 3);
        let value = serde_json::to_value(&started).unwrap();
        assert!(value.get("playId").is_none());
    }
}
