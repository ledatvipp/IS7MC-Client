//! Real Minecraft Java Server List Ping (SLP) with strict 2-second timeout.
//! Never fabricates online counts or pings; reports `Offline` or `Unknown` honestly on failure.

use std::time::{Duration, Instant};

use chrono::Utc;
use launcher_contracts::{ServerOnlineState, ServerStatusSnapshot};
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const SLP_TIMEOUT: Duration = Duration::from_secs(2);
const PROTOCOL_VERSION_PROBE: i32 = 774; // 1.21.11 baseline

fn encode_varint(mut val: i32, out: &mut Vec<u8>) {
    let mut u = val as u32;
    loop {
        let mut byte = (u & 0x7F) as u8;
        u >>= 7;
        if u != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if u == 0 {
            break;
        }
    }
    let _ = val;
    val = 0;
    let _ = val;
}

async fn read_varint<R: AsyncReadExt + Unpin>(reader: &mut R) -> Option<i32> {
    let mut num_read = 0u32;
    let mut result = 0i32;
    loop {
        let byte = reader.read_u8().await.ok()?;
        let value = (byte & 0x7F) as i32;
        result |= value << (7 * num_read);
        num_read += 1;
        if num_read > 5 {
            return None;
        }
        if (byte & 0x80) == 0 {
            break;
        }
    }
    Some(result)
}

#[derive(Deserialize)]
struct SlpVersion {
    name: Option<String>,
}

#[derive(Deserialize)]
struct SlpPlayers {
    online: Option<u32>,
    max: Option<u32>,
}

#[derive(Deserialize)]
struct SlpResponse {
    version: Option<SlpVersion>,
    players: Option<SlpPlayers>,
}

pub async fn ping_server_status(endpoint_id: &str, host: &str, port: u16) -> ServerStatusSnapshot {
    let checked_at = Utc::now();
    let addr = format!("{host}:{port}");
    let start = Instant::now();

    let result = tokio::time::timeout(SLP_TIMEOUT, async move {
        let mut stream = TcpStream::connect(&addr)
            .await
            .map_err(|_| ServerOnlineState::Offline)?;

        // Handshake packet (ID 0x00)
        let mut hs_body = Vec::with_capacity(64);
        hs_body.push(0x00);
        encode_varint(PROTOCOL_VERSION_PROBE, &mut hs_body);
        encode_varint(host.len() as i32, &mut hs_body);
        hs_body.extend_from_slice(host.as_bytes());
        hs_body.extend_from_slice(&port.to_be_bytes());
        encode_varint(1, &mut hs_body); // next_state = 1 (Status)

        let mut hs_packet = Vec::with_capacity(hs_body.len() + 5);
        encode_varint(hs_body.len() as i32, &mut hs_packet);
        hs_packet.extend_from_slice(&hs_body);
        stream
            .write_all(&hs_packet)
            .await
            .map_err(|_| ServerOnlineState::Unknown)?;

        // Status Request packet (length=1, id=0x00)
        stream
            .write_all(&[0x01, 0x00])
            .await
            .map_err(|_| ServerOnlineState::Unknown)?;

        let _pkt_len = read_varint(&mut stream)
            .await
            .ok_or(ServerOnlineState::Unknown)?;
        let pkt_id = read_varint(&mut stream)
            .await
            .ok_or(ServerOnlineState::Unknown)?;
        if pkt_id != 0x00 {
            return Err(ServerOnlineState::Unknown);
        }
        let str_len = read_varint(&mut stream)
            .await
            .ok_or(ServerOnlineState::Unknown)?;
        if str_len <= 0 || str_len > 128 * 1024 {
            return Err(ServerOnlineState::Unknown);
        }
        let mut buf = vec![0u8; str_len as usize];
        stream
            .read_exact(&mut buf)
            .await
            .map_err(|_| ServerOnlineState::Unknown)?;

        let parsed: SlpResponse =
            serde_json::from_slice(&buf).map_err(|_| ServerOnlineState::Unknown)?;
        Ok::<SlpResponse, ServerOnlineState>(parsed)
    })
    .await;

    let latency_ms = start.elapsed().as_millis().min(u32::MAX as u128) as u32;

    match result {
        Ok(Ok(resp)) => ServerStatusSnapshot {
            endpoint_id: endpoint_id.to_string(),
            host: host.to_string(),
            port,
            state: ServerOnlineState::Online,
            players_online: resp.players.as_ref().and_then(|p| p.online),
            players_max: resp.players.as_ref().and_then(|p| p.max),
            latency_ms: Some(latency_ms),
            version_label: resp.version.and_then(|v| v.name),
            checked_at,
            stale: false,
        },
        Ok(Err(state)) => ServerStatusSnapshot {
            endpoint_id: endpoint_id.to_string(),
            host: host.to_string(),
            port,
            state,
            players_online: None,
            players_max: None,
            latency_ms: None,
            version_label: None,
            checked_at,
            stale: false,
        },
        Err(_) => ServerStatusSnapshot {
            endpoint_id: endpoint_id.to_string(),
            host: host.to_string(),
            port,
            state: ServerOnlineState::Unknown,
            players_online: None,
            players_max: None,
            latency_ms: None,
            version_label: None,
            checked_at,
            stale: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn slp_parses_real_status_response_and_handles_offline() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut junk = [0u8; 256];
            let _ = sock.read(&mut junk).await;
            let body = br#"{"version":{"name":"Paper 1.21.11","protocol":774},"players":{"max":100,"online":17}}"#;
            let mut inner = Vec::new();
            inner.push(0x00);
            encode_varint(body.len() as i32, &mut inner);
            inner.extend_from_slice(body);
            let mut pkt = Vec::new();
            encode_varint(inner.len() as i32, &mut pkt);
            pkt.extend_from_slice(&inner);
            let _ = sock.write_all(&pkt).await;
        });

        let online = ping_server_status("test", "127.0.0.1", addr.port()).await;
        assert_eq!(online.state, ServerOnlineState::Online);
        assert_eq!(online.players_online, Some(17));
        assert_eq!(online.players_max, Some(100));
        assert_eq!(online.version_label.as_deref(), Some("Paper 1.21.11"));
        let _ = server.await;

        // Closed port -> Offline or Unknown (never fake online!)
        let dead_port = {
            let tmp = TcpListener::bind("127.0.0.1:0").await.unwrap();
            tmp.local_addr().unwrap().port()
        };
        let off = ping_server_status("dead", "127.0.0.1", dead_port).await;
        assert!(matches!(
            off.state,
            ServerOnlineState::Offline | ServerOnlineState::Unknown
        ));
        assert_eq!(off.players_online, None);
    }
}
