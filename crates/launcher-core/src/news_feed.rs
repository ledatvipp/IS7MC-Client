//! News & Changelog feed backed by live `https://is7mc.net/api/discord/messages`
//! with deterministic local IS7MC Client changelog entries when offline.

use chrono::{DateTime, FixedOffset};
use launcher_contracts::{NewsEntry, NewsFeed};
use serde::Deserialize;

const LIVE_NEWS_URL: &str = "https://is7mc.net/api/discord/messages";
const MAX_LIVE_ITEMS: usize = 6;

#[derive(Debug, Deserialize)]
struct DiscordFeedResponse {
    #[serde(default)]
    ok: bool,
    #[serde(default)]
    items: Vec<DiscordFeedMessage>,
}

#[derive(Debug, Deserialize)]
struct DiscordFeedMessage {
    id: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    timestamp: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    channel: Option<DiscordChannel>,
    #[serde(default)]
    author: Option<DiscordAuthor>,
    #[serde(default)]
    embeds: Vec<DiscordEmbed>,
}

#[derive(Debug, Deserialize)]
struct DiscordChannel {
    #[serde(default)]
    label: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordAuthor {
    #[serde(default)]
    name: Option<String>,
    #[serde(rename = "avatarUrl", default)]
    avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscordEmbed {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
}

fn detect_category(text: &str) -> String {
    let lower = text.to_lowercase();
    if ["sự kiện", "event", "minigame", "mini-game"]
        .iter()
        .any(|k| lower.contains(k))
    {
        "Sự Kiện".to_string()
    } else if ["cập nhật", "update", "patch", "changelog", "v0.", "v26."]
        .iter()
        .any(|k| lower.contains(k))
    {
        "Cập Nhật".to_string()
    } else {
        "Thông Báo".to_string()
    }
}

fn extract_backtick_codes(text: &str) -> Vec<String> {
    let mut codes = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('`') {
        let after = &rest[start + 1..];
        if let Some(stripped) = after.strip_prefix('`') {
            rest = stripped;
            continue;
        }
        if let Some(end) = after.find('`') {
            let candidate = after[..end].trim();
            if !candidate.is_empty() && candidate.len() <= 48 && !candidate.contains('\n') {
                codes.push(candidate.to_string());
            }
            rest = &after[end + 1..];
        } else {
            break;
        }
        if codes.len() >= 4 {
            break;
        }
    }
    codes
}

fn extract_tags(text: &str) -> Vec<String> {
    let mut tags = Vec::new();
    for word in text.split_whitespace() {
        let cleaned = word.trim_matches(|c: char| matches!(c, ',' | '.' | '!' | '?' | ':' | ';'));
        if cleaned.starts_with('@')
            && cleaned.len() >= 2
            && cleaned.len() <= 24
            && !cleaned.contains('<')
            && !tags.contains(&cleaned.to_string())
        {
            tags.push(cleaned.to_string());
        }
        if tags.len() >= 4 {
            break;
        }
    }
    tags
}

fn clean_discord_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut inside = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '>' {
                    closed = true;
                    break;
                }
                inside.push(next);
                if inside.len() > 48 {
                    break;
                }
            }
            if !closed {
                out.push('<');
                out.push_str(&inside);
            }
            continue;
        }
        out.push(ch);
    }
    out.replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace("||", "")
}

fn format_vn_timestamp(iso: &str) -> (String, String) {
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso) {
        if let Some(vn) = FixedOffset::east_opt(7 * 3600) {
            let local = dt.with_timezone(&vn);
            return (
                local.format("%H:%M %d/%m/%Y").to_string(),
                local.format("%d/%m/%Y").to_string(),
            );
        }
    }
    ("—".to_string(), "—".to_string())
}

fn allow_discord_avatar(url: Option<&str>) -> Option<String> {
    let raw = url?.trim();
    if raw.starts_with("https://cdn.discordapp.com/") {
        Some(raw.to_string())
    } else {
        None
    }
}

fn allow_discord_url(url: Option<&str>) -> Option<String> {
    let raw = url?.trim();
    if raw.starts_with("https://discord.com/") || raw.starts_with("https://is7mc.net/") {
        Some(raw.to_string())
    } else {
        None
    }
}

fn parse_discord_item(msg: DiscordFeedMessage) -> Option<NewsEntry> {
    let raw_body = if !msg.content.trim().is_empty() {
        msg.content.clone()
    } else {
        msg.embeds
            .first()
            .and_then(|e| e.description.clone())
            .unwrap_or_default()
    };

    let code_chips = extract_backtick_codes(&raw_body);
    let tags = extract_tags(&raw_body);
    let cleaned = clean_discord_text(&raw_body);

    let mut lines: Vec<String> = cleaned
        .lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.replace('`', ""))
        .collect();

    let title = if let Some(et) = msg
        .embeds
        .first()
        .and_then(|e| e.title.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        et.to_string()
    } else if !lines.is_empty() {
        lines.remove(0)
    } else {
        return None;
    };

    let body_lines: Vec<String> = lines.into_iter().take(10).collect();
    let (date_label, short_date) = format_vn_timestamp(&msg.timestamp);
    let category = msg
        .channel
        .and_then(|c| c.label)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| detect_category(&format!("{title} {raw_body}")));
    let author_name = msg
        .author
        .as_ref()
        .and_then(|a| a.name.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "IS7MC Admin".to_string());
    let author_avatar =
        allow_discord_avatar(msg.author.as_ref().and_then(|a| a.avatar_url.as_deref()));

    Some(NewsEntry {
        id: format!("discord-{}", msg.id),
        category,
        title,
        author_name,
        author_avatar,
        date_label,
        short_date,
        body_lines,
        code_chips,
        tags,
        url: allow_discord_url(msg.url.as_deref()),
        source: "is7mc-discord".to_string(),
    })
}

pub fn local_launcher_changelog() -> Vec<NewsEntry> {
    vec![
        NewsEntry {
            id: "changelog-0.3.1".to_string(),
            category: "Cập Nhật".to_string(),
            title: "[v0.3.1] Trang Tin Tức & Changelog, AI Điều chỉnh v2, tinh gọn giao diện"
                .to_string(),
            author_name: "IS7MC Client".to_string(),
            author_avatar: None,
            date_label: "22:00 20/12/2026".to_string(),
            short_date: "20/12/2026".to_string(),
            body_lines: vec![
                "Nhấn trực tiếp vào nhãn phiên bản v0.1.0 trên thanh tiêu đề để mở bảng Tin Tức & Changelog giống Website-IS7MC."
                    .to_string(),
                "Nâng cấp AI Điều chỉnh: hiển thị điểm CPU/GPU/RAM, nút thắt hiệu năng, 3 preset (Đẹp & Mượt, Tối đa Chất lượng, Ưu tiên FPS) và xem trước thay đổi trước khi lưu."
                    .to_string(),
                "Loại bỏ chất liệu bóng nhựa, tinh gọn thanh dưới còn 2 cột (Địa chỉ máy chủ + Engine & Phiên bản), tăng cỡ chữ CHƠI NGAY và khôi phục hiệu ứng BlurWord mượt mà."
                    .to_string(),
            ],
            code_chips: vec!["play.is7mc.net".to_string(), "v0.1.0".to_string()],
            tags: vec!["@Launcher".to_string(), "@Changelog".to_string()],
            url: Some("https://is7mc.net/news".to_string()),
            source: "launcher-changelog".to_string(),
        },
        NewsEntry {
            id: "changelog-0.3.0".to_string(),
            category: "Cập Nhật".to_string(),
            title: "[v0.3.0] Thiết kế Website-IS7MC, mặc định Minecraft chuẩn & Head Avatar"
                .to_string(),
            author_name: "IS7MC Client".to_string(),
            author_avatar: None,
            date_label: "21:52 20/12/2026".to_string(),
            short_date: "20/12/2026".to_string(),
            body_lines: vec![
                "Chuyển sang nền obsidian kiến trúc IS7MC với ShowcaseDeck 4 cụm chơi (Sảnh chính, SkyBlock, Survival, Tu Tiên) hiển thị ping SLP thật."
                    .to_string(),
                "Cấu hình mặc định đặt đúng chuẩn Minecraft (Cao · 12 chunks · 120 FPS · Auto RAM · Vanilla) để không làm giảm chất lượng hình ảnh."
                    .to_string(),
                "Avatar tài khoản hiển thị texture đầu nhân vật Minecraft thật (kèm fallback Steve 8×8 khi offline)."
                    .to_string(),
            ],
            code_chips: vec!["High · 12 chunks · 120 FPS".to_string()],
            tags: vec!["@UI".to_string(), "@AI-Tune".to_string()],
            url: None,
            source: "launcher-changelog".to_string(),
        },
        NewsEntry {
            id: "changelog-0.1.0".to_string(),
            category: "Thông Báo".to_string(),
            title: "[v0.1.0] Khởi tạo IS7MC Client Core (Native Horizon + Classic Java)"
                .to_string(),
            author_name: "IS7MC Network".to_string(),
            author_avatar: None,
            date_label: "18:00 20/12/2026".to_string(),
            short_date: "20/12/2026".to_string(),
            body_lines: vec![
                "Tách biệt hoàn toàn tài khoản Microsoft OAuth và hồ sơ Offline cục bộ."
                    .to_string(),
                "Phiên bản 1.21.4 Online được khóa bảo mật theo khuyến cáo ViaVersion cho tới khi hoàn tất kiểm định SEC-08."
                    .to_string(),
                "Toàn bộ cache, target và dữ liệu lưu trên ổ D:\\ để bảo vệ dung lượng ổ hệ thống."
                    .to_string(),
            ],
            code_chips: vec!["Classic · 1.21.11".to_string()],
            tags: vec!["@Security".to_string(), "@Core".to_string()],
            url: None,
            source: "launcher-changelog".to_string(),
        },
    ]
}

fn parse_live_feed_json(body: &str) -> Option<Vec<NewsEntry>> {
    let parsed: DiscordFeedResponse = serde_json::from_str(body).ok()?;
    if !parsed.ok || parsed.items.is_empty() {
        return None;
    }
    let items: Vec<NewsEntry> = parsed
        .items
        .into_iter()
        .filter_map(parse_discord_item)
        .take(MAX_LIVE_ITEMS)
        .collect();
    if items.is_empty() {
        None
    } else {
        Some(items)
    }
}

pub async fn fetch_news_feed() -> NewsFeed {
    let items = local_launcher_changelog();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(3000))
        .build();

    if let Ok(cli) = client {
        if let Ok(resp) = cli.get(LIVE_NEWS_URL).send().await {
            if resp.status().is_success() {
                if let Ok(body) = resp.text().await {
                    if let Some(live) = parse_live_feed_json(&body) {
                        let mut combined = live;
                        combined.extend(items);
                        return NewsFeed {
                            items: combined,
                            live_synced: true,
                        };
                    }
                }
            }
        }
    }

    NewsFeed {
        items,
        live_synced: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_live_discord_payload_and_strips_markup() {
        let json = r#"{
            "ok": true,
            "items": [
                {
                    "id": "12345",
                    "content": "**GIFTCODE TỚI ĐÂY**\nLên cho ae quả code mới\nNhập: `/code IS7MC2026`\n@Player",
                    "timestamp": "2026-12-19T23:42:00.000Z",
                    "url": "https://discord.com/channels/1/2/3",
                    "channel": { "label": "Thông Báo" },
                    "author": { "name": "D.", "avatarUrl": "https://cdn.discordapp.com/avatars/1/a.png" },
                    "embeds": []
                }
            ]
        }"#;
        let items = parse_live_feed_json(json).expect("should parse");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "GIFTCODE TỚI ĐÂY");
        assert_eq!(items[0].category, "Thông Báo");
        assert_eq!(items[0].code_chips, vec!["/code IS7MC2026"]);
        assert_eq!(items[0].tags, vec!["@Player"]);
        assert_eq!(items[0].short_date, "20/12/2026");
        assert_eq!(items[0].source, "is7mc-discord");
    }

    #[test]
    fn rejects_disallowed_avatar_and_url_origins() {
        assert_eq!(allow_discord_avatar(Some("http://evil.com/a.png")), None);
        assert_eq!(allow_discord_url(Some("javascript:alert(1)")), None);
        assert!(local_launcher_changelog().len() >= 3);
    }
}
