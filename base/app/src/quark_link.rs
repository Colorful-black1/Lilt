//! Pure local helpers that turn copied gequbao download links into Quark
//! netdisk share URLs. No network requests are made here.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuarkLinkInfo {
    pub url: String,
    pub pwd: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuarkInputParse {
    Found(QuarkLinkInfo),
    /// A `/music/{id}` page URL: the user still needs to copy the `/dp/` button
    /// link from that page (or paste a direct Quark link).
    DetailPageOnly,
    Unrecognized,
}

pub fn quark_search_url(keyword: &str) -> String {
    format!(
        "https://www.gequbao.com/search-fallback?keyword={}",
        encode_query_component(keyword.trim())
    )
}

pub fn parse_quark_input(input: &str) -> QuarkInputParse {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return QuarkInputParse::Unrecognized;
    }

    // 1. `/dp/{base64}` from the song page's download button.
    if let Some(pos) = trimmed.find("/dp/") {
        let after = &trimmed[pos + 4..];
        let token: String = after
            .chars()
            .take_while(|ch| {
                ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '=' | '-' | '_')
            })
            .collect();
        if let Some(decoded) = decode_base64_text(&token) {
            if let Some(url) = extract_quark_url(&decoded) {
                let pwd = extract_pwd(&decoded);
                return QuarkInputParse::Found(QuarkLinkInfo { url, pwd });
            }
        }
    }

    // 2. Direct Quark share link pasted from Quark or a message.
    if let Some(url) = extract_quark_url(trimmed) {
        let pwd = extract_pwd(trimmed);
        return QuarkInputParse::Found(QuarkLinkInfo { url, pwd });
    }

    // 3. Detail page URL: guide to copy the `/dp/` button link instead of fetching.
    if is_detail_page_url(trimmed) {
        return QuarkInputParse::DetailPageOnly;
    }

    QuarkInputParse::Unrecognized
}

fn is_detail_page_url(text: &str) -> bool {
    for marker in ["gequbao.com/music/", "/music/"] {
        if let Some(pos) = text.find(marker) {
            let tail = &text[pos + marker.len()..];
            if tail.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    false
}

fn extract_quark_url(text: &str) -> Option<String> {
    for scheme in ["https://pan.quark.cn/s/", "http://pan.quark.cn/s/"] {
        if let Some(pos) = text.find(scheme) {
            let after = &text[pos + scheme.len()..];
            let id: String = after
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric())
                .collect();
            if !id.is_empty() {
                return Some(format!("https://pan.quark.cn/s/{id}"));
            }
        }
    }
    None
}

fn extract_pwd(text: &str) -> Option<String> {
    if let Some(pos) = text.find("pwd=") {
        let code: String = text[pos + 4..]
            .chars()
            .take_while(|ch| ch.is_ascii_alphanumeric())
            .collect();
        if !code.is_empty() {
            return Some(code);
        }
    }
    if let Some(pos) = text.find("提取码") {
        let after = text[pos + "提取码".len()..]
            .trim_start_matches(|ch: char| ch == ':' || ch == '：' || ch.is_whitespace());
        let code: String = after
            .chars()
            .take_while(|ch| ch.is_ascii_alphanumeric())
            .collect();
        if code.len() >= 3 {
            return Some(code);
        }
    }
    None
}

fn encode_query_component(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            _ => {
                out.push('%');
                out.push(HEX[usize::from(byte >> 4)] as char);
                out.push(HEX[usize::from(byte & 0x0f)] as char);
            }
        }
    }
    out
}

fn base64_value(byte: u8) -> Option<u32> {
    match byte {
        b'A'..=b'Z' => Some(u32::from(byte - b'A')),
        b'a'..=b'z' => Some(u32::from(byte - b'a') + 26),
        b'0'..=b'9' => Some(u32::from(byte - b'0') + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

/// Decodes standard or URL-safe Base64 (padding optional). Returns `None` for
/// malformed input or non-UTF-8 bytes.
pub fn decode_base64_text(input: &str) -> Option<String> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    let mut count: usize = 0;
    let mut padding: usize = 0;
    for byte in input.bytes() {
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b'=' {
            padding += 1;
            continue;
        }
        if padding > 0 {
            return None;
        }
        let value = base64_value(byte)?;
        count += 1;
        acc = (acc << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    if count % 4 == 1 {
        return None;
    }
    if padding > 0 && (count + padding) % 4 != 0 {
        return None;
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_DP: &str = "/dp/aHR0cHM6Ly9wYW4ucXVhcmsuY24vcy83YjVlNDM2ZTJhZDA=";

    #[test]
    fn decodes_dp_link_from_full_or_relative_url() {
        let expected = QuarkInputParse::Found(QuarkLinkInfo {
            url: "https://pan.quark.cn/s/7b5e436e2ad0".to_owned(),
            pwd: None,
        });
        assert_eq!(
            parse_quark_input(&format!("https://www.gequbao.com{SAMPLE_DP}")),
            expected
        );
        assert_eq!(parse_quark_input(SAMPLE_DP), expected);
        assert_eq!(
            parse_quark_input(&format!("  {SAMPLE_DP}?from=btn  ")),
            expected
        );
    }

    #[test]
    fn decodes_unpadded_and_url_safe_base64() {
        let unpadded = "aHR0cHM6Ly9wYW4ucXVhcmsuY24vcy83YjVlNDM2ZTJhZDA";
        assert_eq!(
            parse_quark_input(&format!("/dp/{unpadded}")),
            QuarkInputParse::Found(QuarkLinkInfo {
                url: "https://pan.quark.cn/s/7b5e436e2ad0".to_owned(),
                pwd: None,
            })
        );
        assert_eq!(
            decode_base64_text("SGVsbG8td29ybGQ"),
            Some("Hello-world".to_owned())
        );
        assert_eq!(decode_base64_text("5Li+"), Some("\u{4e3e}".to_owned()));
        assert_eq!(decode_base64_text("5Li-"), Some("\u{4e3e}".to_owned()));
        assert!(decode_base64_text("abcde").is_none());
    }

    #[test]
    fn accepts_direct_quark_url_and_extracts_pwd() {
        assert_eq!(
            parse_quark_input("夸克网盘 https://pan.quark.cn/s/abc123DEF 提取码：x7k2"),
            QuarkInputParse::Found(QuarkLinkInfo {
                url: "https://pan.quark.cn/s/abc123DEF".to_owned(),
                pwd: Some("x7k2".to_owned()),
            })
        );
        assert_eq!(
            parse_quark_input("https://pan.quark.cn/s/abc123?pwd=ab12&utm=1"),
            QuarkInputParse::Found(QuarkLinkInfo {
                url: "https://pan.quark.cn/s/abc123".to_owned(),
                pwd: Some("ab12".to_owned()),
            })
        );
    }

    #[test]
    fn rejects_non_quark_and_guides_for_detail_pages() {
        assert_eq!(
            parse_quark_input("https://www.gequbao.com/music/4188"),
            QuarkInputParse::DetailPageOnly
        );
        assert_eq!(
            parse_quark_input("/music/4188"),
            QuarkInputParse::DetailPageOnly
        );
        assert_eq!(
            parse_quark_input("https://pan.baidu.com/s/123456"),
            QuarkInputParse::Unrecognized
        );
        assert_eq!(
            parse_quark_input("/dp/aHR0cHM6Ly9leGFtcGxlLmNvbS9mb28="),
            QuarkInputParse::Unrecognized
        );
        assert_eq!(parse_quark_input(""), QuarkInputParse::Unrecognized);
        assert_eq!(
            parse_quark_input("not a link"),
            QuarkInputParse::Unrecognized
        );
    }

    #[test]
    fn builds_browser_search_url_with_encoded_keyword() {
        assert_eq!(
            quark_search_url("晴天 周杰伦"),
            "https://www.gequbao.com/search-fallback?keyword=%E6%99%B4%E5%A4%A9%20%E5%91%A8%E6%9D%B0%E4%BC%A6"
        );
        assert_eq!(
            quark_search_url("AC/DC & Co."),
            "https://www.gequbao.com/search-fallback?keyword=AC%2FDC%20%26%20Co."
        );
    }
}
