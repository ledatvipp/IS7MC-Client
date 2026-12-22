//! The whole sign-in chain against a local stand-in for Microsoft, Xbox and Minecraft
//! services. Nothing here reaches the network or a real account.

use super::*;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const CLIENT_ID: &str = "00000000-0000-0000-0000-000000000001";
const PROFILE_ID: &str = "069a79f444e94726a5befca90e38aaf5";

type Requests = Arc<std::sync::Mutex<Vec<(String, String)>>>;

struct MockServices {
    base: String,
    requests: Requests,
}

impl MockServices {
    /// `token_reply` answers the Microsoft token endpoint as `(status, body)`.
    async fn start(token_reply: fn(usize) -> (u16, Value)) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let requests = Requests::default();
        let seen = Arc::clone(&requests);
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(answer(stream, Arc::clone(&seen), token_reply));
            }
        });
        Self { base, requests }
    }

    fn endpoints(&self) -> Endpoints {
        let at = |path: &str| format!("{}/{path}", self.base);
        Endpoints {
            authorize: at("authorize"),
            token: at("token"),
            device_code: at("devicecode"),
            xbl: at("xbl"),
            xsts: at("xsts"),
            mc_launcher_login: at("launcher"),
            mc_xbox_login: at("login_with_xbox"),
            entitlements: at("entitlements"),
            profile: at("profile"),
        }
    }

    fn body_of(&self, path: &str) -> Option<String> {
        lock(&self.requests)
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, body)| body.clone())
    }
}

async fn answer(mut stream: TcpStream, seen: Requests, token_reply: fn(usize) -> (u16, Value)) {
    let mut request = Vec::new();
    let mut chunk = [0u8; 4096];
    let (head_len, body_len) = loop {
        let n = stream.read(&mut chunk).await.unwrap_or(0);
        if n == 0 {
            return;
        }
        request.extend_from_slice(&chunk[..n]);
        if let Some(end) = request.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&request[..end]).to_ascii_lowercase();
            let length = head
                .lines()
                .find_map(|l| l.strip_prefix("content-length:"))
                .and_then(|v| v.trim().parse::<usize>().ok())
                .unwrap_or(0);
            break (end + 4, length);
        }
    };
    while request.len() < head_len + body_len {
        let n = stream.read(&mut chunk).await.unwrap_or(0);
        if n == 0 {
            return;
        }
        request.extend_from_slice(&chunk[..n]);
    }

    let text = String::from_utf8_lossy(&request).into_owned();
    let path = text.split_whitespace().nth(1).unwrap_or("/").to_string();
    let body = text.get(head_len..).unwrap_or_default().to_string();
    let count = {
        let mut seen = lock(&seen);
        seen.push((path.clone(), body));
        seen.iter().filter(|(p, _)| *p == path).count()
    };

    let (status, reply) = match path.as_str() {
        "/token" => token_reply(count),
        "/devicecode" => (
            200,
            json!({ "device_code": "dev", "user_code": "ABCD1234",
                "verification_uri": "https://www.microsoft.com/link",
                "expires_in": 900, "interval": 5 }),
        ),
        "/xbl" => (200, json!({ "Token": "xbl-token" })),
        "/xsts" => (
            200,
            json!({ "Token": "xsts-token",
                "DisplayClaims": { "xui": [{ "uhs": "hash", "xid": "1234" }] } }),
        ),
        "/launcher" => (404, Value::Null),
        "/login_with_xbox" => (
            200,
            json!({ "access_token": "mc-token", "expires_in": 86400 }),
        ),
        "/entitlements" => (200, json!({ "items": [{ "name": "game_minecraft" }] })),
        "/profile" => (200, json!({ "id": PROFILE_ID, "name": "Mock_Player" })),
        _ => (404, Value::Null),
    };
    let reply = reply.to_string();
    let response = format!(
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\
Connection: close\r\n\r\n{reply}",
        reply.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}

fn tokens_granted(_: usize) -> (u16, Value) {
    (
        200,
        json!({ "access_token": "ms-token", "refresh_token": "ms-refresh" }),
    )
}

fn broker_for(mock: &MockServices, store_path: Option<PathBuf>) -> AccountBroker {
    let mut broker = AccountBroker::new(
        store_path,
        Arc::new(InMemorySecretStore::default()),
        Some(CLIENT_ID.to_string()),
    )
    .unwrap();
    broker.endpoints = mock.endpoints();
    broker
}

fn query(url: &str, key: &str) -> String {
    Url::parse(url)
        .unwrap()
        .query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
        .unwrap()
}

/// Sends a callback request in two writes and returns the page.
async fn browser_get(redirect_uri: &str, query: &str) -> String {
    let port = Url::parse(redirect_uri).unwrap().port().unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let request = format!("GET /callback?{query} HTTP/1.1\r\nHost: localhost\r\n\r\n");
    let (first, rest) = request.split_at(request.len() / 2);
    stream.write_all(first.as_bytes()).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    stream.write_all(rest.as_bytes()).await.unwrap();
    let mut page = String::new();
    stream.read_to_string(&mut page).await.unwrap();
    page
}

async fn poll_until_settled(broker: &AccountBroker, id: Uuid) -> MicrosoftPollResult {
    for _ in 0..400 {
        let result = broker.poll_microsoft_device_code(id).await.unwrap();
        if result.state != MicrosoftPollState::Pending {
            return result;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    panic!("sign-in never settled");
}

#[tokio::test]
async fn browser_sign_in_survives_preconnects_and_long_codes() {
    let mock = MockServices::start(tokens_granted).await;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("accounts.json");
    let broker = broker_for(&mock, Some(path.clone()));

    let id = Uuid::new_v4();
    let start = broker.begin_microsoft_browser_login(id).await.unwrap();
    let state = query(&start.auth_url, "state");
    let port = Url::parse(&start.redirect_uri).unwrap().port().unwrap();

    // A browser preconnect that never sends anything must not hold up the callback.
    let _idle = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let foreign = browser_get(&start.redirect_uri, "code=evil&state=not-ours").await;
    assert!(foreign.contains("không hợp lệ"));

    let code = "c".repeat(9000);
    let began = std::time::Instant::now();
    let page = browser_get(&start.redirect_uri, &format!("code={code}&state={state}")).await;
    assert!(page.contains("Cache-Control: no-store"));
    assert!(began.elapsed() < std::time::Duration::from_secs(3));

    let result = poll_until_settled(&broker, id).await;
    assert_eq!(result.state, MicrosoftPollState::Complete);
    let account = result.account.unwrap();
    assert_eq!(account.display_name, "Mock_Player");
    assert_eq!(account.account_id.simple().to_string(), PROFILE_ID);

    let exchange = mock.body_of("/token").unwrap();
    let verifier = exchange
        .split('&')
        .find_map(|p| p.strip_prefix("code_verifier="))
        .unwrap();
    assert_eq!(
        callback::compute_pkce_s256_challenge(verifier),
        query(&start.auth_url, "code_challenge")
    );
    assert!(exchange.contains(&code));

    let session = broker
        .session_for(account.account_id, LaunchScope::OnlineIS7MC)
        .await
        .unwrap();
    assert_eq!(session.access_token_for_game_launch(), Some("mc-token"));
    let stored = std::fs::read_to_string(path).unwrap();
    assert!(!stored.contains("mc-token") && !stored.contains("ms-refresh"));
}

#[tokio::test]
async fn declining_in_the_browser_is_reported() {
    let mock = MockServices::start(tokens_granted).await;
    let broker = broker_for(&mock, None);
    let id = Uuid::new_v4();
    let start = broker.begin_microsoft_browser_login(id).await.unwrap();
    let state = query(&start.auth_url, "state");
    browser_get(
        &start.redirect_uri,
        &format!("error=access_denied&state={state}"),
    )
    .await;
    let result = poll_until_settled(&broker, id).await;
    assert_eq!(result.state, MicrosoftPollState::Declined);
    assert_eq!(result.error.unwrap().message_key, "error.ms_declined");
    assert!(mock.body_of("/token").is_none());
}

#[tokio::test]
async fn cancelling_closes_the_loopback_listener() {
    let mock = MockServices::start(tokens_granted).await;
    let broker = broker_for(&mock, None);
    let id = Uuid::new_v4();
    let start = broker.begin_microsoft_browser_login(id).await.unwrap();
    let port = Url::parse(&start.redirect_uri).unwrap().port().unwrap();

    broker.cancel_microsoft_login(id).await;
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let connect = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        TcpStream::connect(("127.0.0.1", port)),
    )
    .await;
    assert!(!matches!(connect, Ok(Ok(_))));
    let result = broker.poll_microsoft_device_code(id).await.unwrap();
    assert_eq!(result.state, MicrosoftPollState::Expired);
}

#[tokio::test]
async fn device_code_sign_in_waits_then_completes() {
    fn pending_once(count: usize) -> (u16, Value) {
        if count == 1 {
            (400, json!({ "error": "authorization_pending" }))
        } else {
            tokens_granted(count)
        }
    }
    let mock = MockServices::start(pending_once).await;
    let broker = broker_for(&mock, None);
    let id = Uuid::new_v4();
    let challenge = broker.begin_microsoft_device_code(id).await.unwrap();
    assert_eq!(challenge.user_code, "ABCD1234");

    let first = broker.poll_microsoft_device_code(id).await.unwrap();
    assert_eq!(first.state, MicrosoftPollState::Pending);
    let second = broker.poll_microsoft_device_code(id).await.unwrap();
    assert_eq!(second.state, MicrosoftPollState::Complete);
    assert_eq!(broker.list_profiles().await.len(), 1);
}

#[tokio::test]
async fn an_expired_session_reports_why_it_could_not_renew() {
    fn revoked(_: usize) -> (u16, Value) {
        (400, json!({ "error": "invalid_grant" }))
    }
    let mock = MockServices::start(revoked).await;
    let mut broker = broker_for(&mock, None);
    let id = Uuid::new_v4();
    broker.vault.accounts.lock().await.push(AccountSummary {
        account_id: id,
        kind: AccountKind::Microsoft,
        display_name: "Mock_Player".to_string(),
        state: AccountState::Ready,
        permitted_scopes: vec![LaunchScope::Local],
        duplicate_name_warning: false,
        avatar_ref: None,
    });
    broker
        .vault
        .store_token(
            id,
            &StoredToken {
                access_token: "old".to_string(),
                refresh_token: Some("ms-refresh".to_string()),
                expires_at: Utc::now() - Duration::hours(1),
                mc_uuid: id,
                xuid: None,
            },
        )
        .unwrap();

    let revoked = broker
        .session_for(id, LaunchScope::Local)
        .await
        .unwrap_err();
    assert_eq!(revoked.code, ErrorCode::AuthExpired);

    // Nothing listens on port 9: the sign-in is fine, the network is not.
    broker.endpoints.token = "http://127.0.0.1:9/token".to_string();
    let offline = broker
        .session_for(id, LaunchScope::Local)
        .await
        .unwrap_err();
    assert_eq!(offline.code, ErrorCode::ServerUnreachable);
}

#[tokio::test]
async fn a_malformed_client_id_is_refused() {
    let broker = AccountBroker::new(None, Arc::new(InMemorySecretStore::default()), None).unwrap();
    let err = broker
        .set_ms_client_id(Some("not-a-guid".to_string()))
        .await
        .unwrap_err();
    assert_eq!(err.message_key, "error.ms_client_id_invalid");
    assert!(!broker.has_ms_client_id().await);
}
