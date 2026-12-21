//! News & Changelog feed backed concurrently by:
//! 1. Live `https://is7mc.net/api/discord/messages`
//! 2. Live GitHub Releases (`ledatvipp/IS7MC-Client`)
//! 3. Live `CHANGELOG.md` (`raw.githubusercontent.com/ledatvipp/IS7MC-Client/main/CHANGELOG.md`)
//!
//! Cached atomically to `news-cache.json` with deterministic local fallback when offline.

use std::collections::HashSet;
use std::path::Path;

use chrono::{DateTime, FixedOffset};
use launcher_contracts::{NewsEntry, NewsFeed};
use serde::Deserialize;

const LIVE_NEWS_URL: &str = "https://is7mc.net/api/discord/messages";
const DEFAULT_NEWS_REPO: &str = "ledatvipp/IS7MC-Client";
const MAX_LIVE_ITEMS: usize = 6;
const MAX_RELEASE_ITEMS: usize = 8;
const MAX_CHANGELOG_BYTES: usize = 256 * 1024;
const NEWS_CACHE_FILE: &str = "news-cache.json";

#[derive(Debug, Deserialize)]
struct GithubReleaseItem {
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    prerelease: bool,
}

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
    if raw.starts_with("https://discord.com/")
        || raw.starts_with("https://is7mc.net/")
        || raw.starts_with("https://github.com/ledatvipp/IS7MC-Client")
    {
        Some(raw.to_string())
    } else {
        None
    }
}

fn resolved_news_repo() -> String {
    std::env::var("IS7MC_UPDATE_REPO")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.contains('/') && !s.contains(".."))
        .unwrap_or_else(|| DEFAULT_NEWS_REPO.to_string())
}

fn parse_github_releases_json(body: &str) -> Vec<NewsEntry> {
    let Ok(releases) = serde_json::from_str::<Vec<GithubReleaseItem>>(body) else {
        return Vec::new();
    };
    releases
        .into_iter()
        .take(MAX_RELEASE_ITEMS)
        .map(|rel| {
            let ver = rel.tag_name.trim().trim_start_matches(['v', 'V']);
            let (date_label, short_date) = rel
                .published_at
                .as_deref()
                .map(format_vn_timestamp)
                .unwrap_or_else(|| ("—".to_string(), "—".to_string()));
            let title = if rel.name.trim().is_empty() {
                format!("[v{ver}] Phát hành IS7MC Launcher v{ver}")
            } else {
                format!("[v{ver}] {}", rel.name.trim())
            };
            let body_lines: Vec<String> = rel
                .body
                .lines()
                .map(|l| l.trim().trim_start_matches(['-', '*', '#']).trim())
                .filter(|l| !l.is_empty())
                .take(8)
                .map(|l| l.replace("**", "").replace('`', ""))
                .collect();
            NewsEntry {
                id: format!("gh-release-{ver}"),
                category: if rel.prerelease {
                    "Beta"
                } else {
                    "Cập Nhật"
                }
                .to_string(),
                title,
                author_name: "IS7MC GitHub".to_string(),
                author_avatar: None,
                date_label,
                short_date,
                body_lines,
                code_chips: vec![format!("v{ver}")],
                tags: vec!["@Release".to_string(), "@Launcher".to_string()],
                url: allow_discord_url(Some(&rel.html_url)),
                source: "github-release".to_string(),
            }
        })
        .collect()
}

fn parse_changelog_markdown(md: &str, repo: &str) -> Vec<NewsEntry> {
    let mut entries = Vec::new();
    let mut current_ver: Option<String> = None;
    let mut current_date = String::new();
    let mut current_lines: Vec<String> = Vec::new();

    let flush = |entries: &mut Vec<NewsEntry>,
                 ver_opt: &mut Option<String>,
                 date: &mut String,
                 lines: &mut Vec<String>| {
        if let Some(ver) = ver_opt.take() {
            let short_date = if date.is_empty() {
                "—".to_string()
            } else {
                date.clone()
            };
            let title = lines
                .iter()
                .find(|l| !l.is_empty())
                .cloned()
                .unwrap_or_else(|| format!("Cập nhật IS7MC Launcher v{ver}"));
            let clean_body: Vec<String> = lines
                .iter()
                .filter(|l| !l.is_empty())
                .take(8)
                .cloned()
                .collect();
            entries.push(NewsEntry {
                id: format!("gh-changelog-{ver}"),
                category: "Cập Nhật".to_string(),
                title: format!("[v{ver}] {title}"),
                author_name: "IS7MC Launcher".to_string(),
                author_avatar: None,
                date_label: short_date.clone(),
                short_date,
                body_lines: clean_body,
                code_chips: vec![format!("v{ver}")],
                tags: vec!["@Changelog".to_string(), "@Launcher".to_string()],
                url: allow_discord_url(Some(&format!(
                    "https://github.com/{repo}/blob/main/CHANGELOG.md"
                ))),
                source: "github-changelog".to_string(),
            });
            date.clear();
            lines.clear();
        }
    };

    for raw in md.lines() {
        let trimmed = raw.trim();
        if let Some(header) = trimmed.strip_prefix("## ") {
            flush(
                &mut entries,
                &mut current_ver,
                &mut current_date,
                &mut current_lines,
            );
            if entries.len() >= MAX_RELEASE_ITEMS {
                break;
            }
            let h = header.trim();
            if h.eq_ignore_ascii_case("unreleased") {
                continue;
            }
            let (ver_part, date_part) = h
                .split_once('—')
                .or_else(|| h.split_once(" - "))
                .unwrap_or((h, ""));
            let ver = ver_part.trim().trim_start_matches(['v', 'V']);
            if ver.is_empty() || !ver.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                continue;
            }
            current_ver = Some(ver.to_string());
            current_date = date_part.trim().to_string();
            continue;
        }
        if current_ver.is_none() || trimmed.is_empty() {
            continue;
        }
        let cleaned = trimmed
            .trim_start_matches(['#', '-', '*'])
            .trim()
            .replace("**", "")
            .replace('`', "");
        if !cleaned.is_empty() && current_lines.len() < 8 {
            current_lines.push(cleaned);
        }
    }
    flush(
        &mut entries,
        &mut current_ver,
        &mut current_date,
        &mut current_lines,
    );
    entries
}

fn entry_version_key(entry: &NewsEntry) -> Option<String> {
    if let Some(rest) = entry.id.strip_prefix("gh-release-") {
        return Some(rest.to_string());
    }
    if let Some(rest) = entry.id.strip_prefix("gh-changelog-") {
        return Some(rest.to_string());
    }
    if let Some(rest) = entry.id.strip_prefix("changelog-") {
        return Some(rest.to_string());
    }
    None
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
            id: "changelog-0.8.0".to_string(),
            category: "Cập Nhật".to_string(),
            title: "[v0.8.0] Hạ tầng Production: Download streaming retry, Auto-Update & Live Changelog"
                .to_string(),
            author_name: "IS7MC Launcher".to_string(),
            author_avatar: None,
            date_label: "14:00 21/12/2026".to_string(),
            short_date: "21/12/2026".to_string(),
            body_lines: vec![
                "Nâng cấp hệ thống tải Minecraft/Modrinth sang streaming SHA-1 kèm 3 lần retry, backoff và file tạm an toàn.".to_string(),
                "Tự động đồng bộ Tin tức/Changelog từ GitHub Releases & CHANGELOG.md, kèm cơ chế tự cập nhật an toàn cho cả Launcher và Horizon.".to_string(),
                "Sửa lỗi ngắt kết nối 1.21.11 (timeline no clock), cảnh báo WGSL Vulkan, nới ngưỡng tải RSP và bổ sung icon Minecraft thật trên taskbar.".to_string(),
            ],
            code_chips: vec!["v0.8.0".to_string(), "is7mc.net".to_string()],
            tags: vec!["@Production".to_string(), "@AutoUpdate".to_string()],
            url: Some("https://github.com/ledatvipp/IS7MC-Client/blob/main/CHANGELOG.md".to_string()),
            source: "launcher-changelog".to_string(),
        },
        NewsEntry {
            id: "changelog-0.3.1".to_string(),
            category: "Cập Nhật".to_string(),
            title: "[v0.3.1] Trang Tin Tức & Changelog, AI Điều chỉnh v2, tinh gọn giao diện"
                .to_string(),
            author_name: "IS7MC Launcher".to_string(),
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
            code_chips: vec!["is7mc.net".to_string(), "v0.7.0".to_string()],
            tags: vec!["@Launcher".to_string(), "@Changelog".to_string()],
            url: Some("https://is7mc.net/news".to_string()),
            source: "launcher-changelog".to_string(),
        },
        NewsEntry {
            id: "changelog-0.3.0".to_string(),
            category: "Cập Nhật".to_string(),
            title: "[v0.3.0] Thiết kế Website-IS7MC, mặc định Minecraft chuẩn & Head Avatar"
                .to_string(),
            author_name: "IS7MC Launcher".to_string(),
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

pub async fn fetch_news_feed(cache_dir: Option<&Path>) -> NewsFeed {
    let fallback_local = local_launcher_changelog();
    let repo = resolved_news_repo();
    let releases_url = format!("https://api.github.com/repos/{repo}/releases?per_page=8");
    let changelog_url = format!("https://raw.githubusercontent.com/{repo}/main/CHANGELOG.md");

    static NEWS_HTTP_CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    let client = match NEWS_HTTP_CLIENT.get() {
        Some(cli) => Ok(cli.clone()),
        None => reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(5))
            .timeout(std::time::Duration::from_secs(8))
            .pool_max_idle_per_host(2)
            .pool_idle_timeout(std::time::Duration::from_secs(30))
            .user_agent(concat!("IS7MC-Launcher/", env!("CARGO_PKG_VERSION")))
            .build()
            .map(|built| NEWS_HTTP_CLIENT.get_or_init(|| built).clone()),
    };

    if let Ok(cli) = client {
        let discord_fut = async {
            let resp = cli.get(LIVE_NEWS_URL).send().await.ok()?;
            if !resp.status().is_success() {
                return None;
            }
            let body = resp.text().await.ok()?;
            parse_live_feed_json(&body)
        };
        let releases_fut = async {
            let resp = cli
                .get(&releases_url)
                .header("Accept", "application/vnd.github+json")
                .send()
                .await
                .ok()?;
            if !resp.status().is_success() {
                return None;
            }
            let body = resp.text().await.ok()?;
            Some(parse_github_releases_json(&body))
        };
        let changelog_fut = async {
            let resp = cli.get(&changelog_url).send().await.ok()?;
            if !resp.status().is_success() {
                return None;
            }
            let bytes = resp.bytes().await.ok()?;
            if bytes.len() > MAX_CHANGELOG_BYTES {
                return None;
            }
            let text = String::from_utf8_lossy(&bytes);
            Some(parse_changelog_markdown(&text, &repo))
        };

        let (discord_items, release_items, changelog_items) =
            tokio::join!(discord_fut, releases_fut, changelog_fut);
        let release_items = release_items.unwrap_or_default();
        let changelog_items = changelog_items.unwrap_or_default();

        let live_synced =
            discord_items.is_some() || !release_items.is_empty() || !changelog_items.is_empty();

        if live_synced {
            let mut combined = discord_items.unwrap_or_default();
            let mut seen_versions: HashSet<String> = HashSet::new();
            for item in release_items
                .into_iter()
                .chain(changelog_items)
                .chain(fallback_local)
            {
                if let Some(ver) = entry_version_key(&item) {
                    if !seen_versions.insert(ver) {
                        continue;
                    }
                }
                combined.push(item);
            }
            let feed = NewsFeed {
                items: combined,
                live_synced: true,
            };
            if let Some(dir) = cache_dir {
                let cache_path = dir.join(NEWS_CACHE_FILE);
                let _ = content_store::write_json_atomic(&cache_path, &feed);
            }
            return feed;
        }
    }

    if let Some(dir) = cache_dir {
        let cache_path = dir.join(NEWS_CACHE_FILE);
        if let Ok(raw) = std::fs::read_to_string(&cache_path) {
            if let Ok(mut cached) = serde_json::from_str::<NewsFeed>(&raw) {
                if !cached.items.is_empty() {
                    cached.live_synced = false;
                    return cached;
                }
            }
        }
    }

    NewsFeed {
        items: fallback_local,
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
        assert!(
            allow_discord_url(Some("https://github.com/ledatvipp/IS7MC-Client/releases")).is_some()
        );
        assert!(local_launcher_changelog().len() >= 3);
    }

    #[test]
    fn parses_github_releases_and_changelog_markdown() {
        let rel_json = r#"[
            {
                "tag_name": "v0.8.0",
                "name": "Production Hardening",
                "body": "- Streaming SHA-1 downloads\n- Auto-updating changelog",
                "html_url": "https://github.com/ledatvipp/IS7MC-Client/releases/tag/v0.8.0",
                "published_at": "2026-12-21T07:00:00Z",
                "prerelease": false
            }
        ]"#;
        let rels = parse_github_releases_json(rel_json);
        assert_eq!(rels.len(), 1);
        assert_eq!(rels[0].id, "gh-release-0.8.0");
        assert_eq!(rels[0].source, "github-release");
        assert_eq!(rels[0].short_date, "21/12/2026");

        let md = "# Changelog\n\n## Unreleased\n- wip\n\n## 0.8.0 — 2026-12-21\n### Core Upgrades\n- Added **retry** streaming\n\n## 0.7.9 — 2026-12-21\n- Fixed timeline clock\n";
        let entries = parse_changelog_markdown(md, "ledatvipp/IS7MC-Client");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, "gh-changelog-0.8.0");
        assert_eq!(entries[0].short_date, "2026-12-21");
        assert_eq!(entries[1].id, "gh-changelog-0.7.9");
    }
}
