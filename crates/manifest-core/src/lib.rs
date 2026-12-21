//! Manifest signature verification (Ed25519 detached on exact bounded UTF-8 bytes),
//! policy evaluation, official Mojang catalog ordering, and bundled fallback catalog.

use std::collections::{HashMap, HashSet};

use base64::Engine as _;
use chrono::{DateTime, TimeZone, Utc};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use launcher_contracts::{
    CatalogEntry, Engine, ErrorCode, LaunchScope, LauncherError, LauncherResult, ManifestPayload,
    PlatformInfo, SignatureEnvelope, SupportStatus, DEFAULT_TARGET_VERSION, MAX_MANIFEST_BYTES,
};
use serde::Deserialize;
use url::Url;

pub const DEFAULT_ALLOWED_ORIGINS: &[&str] = &[
    "https://piston-meta.mojang.com",
    "https://piston-data.mojang.com",
    "https://libraries.minecraft.net",
    "https://resources.download.minecraft.net",
    "https://meta.fabricmc.net",
    "https://maven.fabricmc.net",
    "https://cdn.modrinth.com",
    "https://www.is7mc.net",
    "https://cdn.is7mc.net",
    "https://releases.is7mc.net",
    "https://api.github.com",
    "https://github.com",
    "https://raw.githubusercontent.com",
    "https://objects.githubusercontent.com",
    "https://release-assets.githubusercontent.com",
];

pub const HORIZON_ENGINE_BUILD: &str = "horizon-c2fa48c5";
pub const HORIZON_RESOURCE_BUILD: &str = "26.4.1";

#[derive(Clone, Debug)]
pub struct TrustStore {
    keys: HashMap<String, VerifyingKey>,
}

impl TrustStore {
    pub fn new() -> Self {
        Self {
            keys: HashMap::new(),
        }
    }

    pub fn insert_key(&mut self, key_id: impl Into<String>, key: VerifyingKey) {
        self.keys.insert(key_id.into(), key);
    }

    pub fn insert_public_bytes(
        &mut self,
        key_id: impl Into<String>,
        raw: &[u8],
    ) -> LauncherResult<()> {
        let arr: [u8; 32] = raw.try_into().map_err(|_| {
            LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.invalid_pubkey_len",
                false,
            )
        })?;
        let key = VerifyingKey::from_bytes(&arr).map_err(|_| {
            LauncherError::new(ErrorCode::SignatureInvalid, "error.invalid_pubkey", false)
        })?;
        self.insert_key(key_id, key);
        Ok(())
    }

    pub fn get(&self, key_id: &str) -> Option<&VerifyingKey> {
        self.keys.get(key_id)
    }
}

impl Default for TrustStore {
    fn default() -> Self {
        Self::new()
    }
}

pub fn validate_allowed_https_url(raw: &str, allowed_origins: &[&str]) -> LauncherResult<Url> {
    let parsed = Url::parse(raw)
        .map_err(|_| LauncherError::new(ErrorCode::SignatureInvalid, "error.bad_url", false))?;
    if parsed.scheme() != "https" {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.insecure_url_scheme",
            false,
        )
        .with_ctx("scheme", parsed.scheme().to_string()));
    }
    let origin = parsed.origin().ascii_serialization();
    if !allowed_origins.iter().any(|o| *o == origin) {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.disallowed_origin",
            false,
        )
        .with_ctx("origin", origin));
    }
    Ok(parsed)
}

/// Verifies Ed25519 detached signature over the exact decoded UTF-8 manifest bytes BEFORE parsing JSON.
pub fn verify_envelope(
    envelope: &SignatureEnvelope,
    trust: &TrustStore,
    last_sequence: u64,
    now: DateTime<Utc>,
    allow_expired_cache: bool,
    allowed_origins: &[&str],
) -> LauncherResult<ManifestPayload> {
    if envelope.algorithm != "ed25519" {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.unsupported_signature_alg",
            false,
        ));
    }

    let verifying_key = trust.get(&envelope.key_id).ok_or_else(|| {
        LauncherError::new(ErrorCode::SignatureInvalid, "error.unknown_key_id", false)
    })?;

    let payload_bytes = base64::engine::general_purpose::STANDARD
        .decode(envelope.payload_b64.as_bytes())
        .map_err(|_| {
            LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.invalid_payload_b64",
                false,
            )
        })?;

    if payload_bytes.is_empty() || payload_bytes.len() > MAX_MANIFEST_BYTES {
        return Err(LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.manifest_size_exceeded",
            false,
        ));
    }

    let sig_bytes = base64::engine::general_purpose::STANDARD
        .decode(envelope.signature_b64.as_bytes())
        .map_err(|_| {
            LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.invalid_signature_b64",
                false,
            )
        })?;
    let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| {
        LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.invalid_signature_len",
            false,
        )
    })?;
    let signature = Signature::from_bytes(&sig_arr);

    // Verify signature on exact bytes BEFORE parsing JSON.
    verifying_key
        .verify(&payload_bytes, &signature)
        .map_err(|_| {
            LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.signature_verification_failed",
                false,
            )
        })?;

    let manifest_str = std::str::from_utf8(&payload_bytes).map_err(|_| {
        LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.manifest_invalid_utf8",
            false,
        )
    })?;

    let manifest: ManifestPayload = serde_json::from_str(manifest_str).map_err(|_| {
        LauncherError::new(
            ErrorCode::SignatureInvalid,
            "error.manifest_schema_invalid",
            false,
        )
    })?;

    validate_manifest_semantics(
        &manifest,
        last_sequence,
        now,
        allow_expired_cache,
        allowed_origins,
    )?;
    Ok(manifest)
}

pub fn validate_manifest_semantics(
    manifest: &ManifestPayload,
    last_sequence: u64,
    now: DateTime<Utc>,
    allow_expired_cache: bool,
    allowed_origins: &[&str],
) -> LauncherResult<()> {
    if manifest.schema != 1 {
        return Err(LauncherError::new(
            ErrorCode::VersionUnsupported,
            "error.unknown_manifest_schema",
            false,
        ));
    }
    if manifest.sequence < last_sequence {
        return Err(LauncherError::new(
            ErrorCode::PolicyExpired,
            "error.manifest_replay",
            false,
        ));
    }
    if manifest.expires_at < now && !allow_expired_cache {
        return Err(LauncherError::new(
            ErrorCode::PolicyExpired,
            "error.manifest_expired",
            true,
        ));
    }

    // Check duplicate artifact IDs, URLs, and SHA-256 format.
    let mut artifact_map: HashMap<&str, &[String]> = HashMap::new();
    for a in &manifest.artifacts {
        if artifact_map.contains_key(a.artifact_id.as_str()) {
            return Err(LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.duplicate_artifact_id",
                false,
            ));
        }
        if a.bytes_u64 == 0 {
            return Err(LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.invalid_artifact_size",
                false,
            ));
        }
        if a.sha256.len() != 64
            || !a
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err(LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.invalid_artifact_sha256",
                false,
            ));
        }
        validate_allowed_https_url(&a.download_url, allowed_origins)?;
        artifact_map.insert(a.artifact_id.as_str(), a.dependencies.as_slice());
    }

    // Verify dependency closure exists and is acyclic (DFS color check).
    let mut state: HashMap<&str, u8> = HashMap::new(); // 1 = visiting, 2 = done
    fn dfs<'a>(
        id: &'a str,
        map: &HashMap<&'a str, &'a [String]>,
        state: &mut HashMap<&'a str, u8>,
    ) -> LauncherResult<()> {
        match state.get(id).copied() {
            Some(2) => return Ok(()),
            Some(1) => {
                return Err(LauncherError::new(
                    ErrorCode::SignatureInvalid,
                    "error.artifact_cycle",
                    false,
                ));
            }
            _ => {}
        }
        let deps = map.get(id).ok_or_else(|| {
            LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.missing_artifact_dep",
                false,
            )
        })?;
        state.insert(id, 1);
        for d in *deps {
            dfs(d.as_str(), map, state)?;
        }
        state.insert(id, 2);
        Ok(())
    }
    for id in artifact_map.keys().copied() {
        dfs(id, &artifact_map, &mut state)?;
    }

    // Check duplicate (version, engine, os, arch) tuples.
    let mut seen_tuples = HashSet::new();
    for entry in &manifest.entries {
        let key = (
            entry.version.as_str(),
            entry.engine,
            entry.platform.os.as_str(),
            entry.platform.arch.as_str(),
        );
        if !seen_tuples.insert(key) {
            return Err(LauncherError::new(
                ErrorCode::SignatureInvalid,
                "error.duplicate_catalog_entry",
                false,
            ));
        }
        for aid in &entry.artifact_ids {
            if !artifact_map.contains_key(aid.as_str()) {
                return Err(LauncherError::new(
                    ErrorCode::SignatureInvalid,
                    "error.entry_missing_artifact",
                    false,
                ));
            }
        }
    }

    Ok(())
}

/// Checks whether a manifest artifact ID has been revoked.
pub fn is_artifact_revoked(manifest: &ManifestPayload, artifact_id: &str) -> bool {
    manifest
        .revoked_artifact_ids
        .iter()
        .any(|id| id == artifact_id)
}

#[derive(Debug, Deserialize)]
pub struct MojangManifestV2 {
    pub latest: MojangLatest,
    pub versions: Vec<MojangVersionItem>,
}

#[derive(Debug, Deserialize)]
pub struct MojangLatest {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Deserialize)]
pub struct MojangVersionItem {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    pub sha1: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
}

/// Extracts official release entries from `1.21.4` onward, preserving manifest chronological order
/// (newest first — never lexicographically sorting `1.21.10` vs `1.21.9`).
pub fn extract_official_releases_since_1_21_4(
    raw_json: &str,
) -> LauncherResult<Vec<MojangVersionItem>> {
    let parsed: MojangManifestV2 = serde_json::from_str(raw_json).map_err(|_| {
        LauncherError::new(
            ErrorCode::VersionUnsupported,
            "error.mojang_manifest_invalid",
            true,
        )
    })?;
    let mut out = Vec::new();
    for item in parsed.versions {
        if item.kind != "release" {
            continue;
        }
        let is_floor = item.id == "1.21.4";
        out.push(item);
        if is_floor {
            break;
        }
    }
    Ok(out)
}

/// Resolves exact catalog entry for a `(engine, version, platform)` tuple.
pub fn resolve_catalog_entry<'a>(
    manifest: &'a ManifestPayload,
    engine: Engine,
    version: &str,
    platform: &PlatformInfo,
) -> Option<&'a CatalogEntry> {
    manifest.entries.iter().find(|e| {
        e.engine == engine
            && e.version == version
            && e.platform.os == platform.os
            && e.platform.arch == platform.arch
    })
}

/// Builds the verified M0 fallback catalog covering all 15 official releases from `1.21.4` to `26.4.1`.
/// Statuses are strictly honest: `1.21.4` is `Blocked` (`SECURITY_BLOCKED`), all others are `PendingTest`.
pub fn bundled_fallback_manifest(platform: &PlatformInfo) -> ManifestPayload {
    // Verified in M0 (`docs/QA/runs/m0-20261220/official-releases-catalog.json`)
    let releases: &[(&str, u32, i32)] = &[
        ("26.4.1", 25, 779),
        ("26.4", 25, 778),
        ("26.3", 25, 777),
        ("26.2", 25, 776),
        ("26.1.2", 25, 775),
        ("26.1.1", 25, 775),
        ("26.1", 25, 775),
        ("1.21.11", 21, 774),
        ("1.21.10", 21, 773),
        ("1.21.9", 21, 773),
        ("1.21.8", 21, 772),
        ("1.21.7", 21, 772),
        ("1.21.6", 21, 771),
        ("1.21.5", 21, 770),
        ("1.21.4", 21, 769),
    ];

    let mut entries = Vec::with_capacity(releases.len() * 2);
    for (idx, (ver, java_major, proto)) in releases.iter().enumerate() {
        let is_1214 = *ver == "1.21.4";
        let status = if is_1214 {
            SupportStatus::Blocked
        } else {
            SupportStatus::PendingTest
        };
        let reason = if is_1214 {
            "SECURITY_BLOCKED".to_string()
        } else {
            "UNTESTED".to_string()
        };
        let scopes = if is_1214 {
            vec![LaunchScope::Local]
        } else {
            vec![
                LaunchScope::Local,
                LaunchScope::OnlineIS7MC,
                LaunchScope::OnlineOther,
            ]
        };

        entries.push(CatalogEntry {
            version: (*ver).to_string(),
            engine: Engine::Classic,
            platform: platform.clone(),
            release_order: idx as u32,
            java_major: Some(*java_major),
            engine_build: None,
            resource_build: None,
            target_protocol: Some(*proto),
            status,
            scopes: scopes.clone(),
            artifact_ids: vec![],
            certification_id: None,
            reason_code: Some(reason.clone()),
            is_snapshot: false,
        });

        entries.push(CatalogEntry {
            version: (*ver).to_string(),
            engine: Engine::Native,
            platform: platform.clone(),
            release_order: idx as u32,
            java_major: None,
            engine_build: Some(HORIZON_ENGINE_BUILD.to_string()),
            resource_build: Some(HORIZON_RESOURCE_BUILD.to_string()),
            target_protocol: Some(*proto),
            status,
            scopes,
            artifact_ids: vec![],
            certification_id: None,
            reason_code: Some(reason),
            is_snapshot: false,
        });
    }

    let issued_at = Utc
        .with_ymd_and_hms(2026, 12, 20, 0, 0, 0)
        .single()
        .unwrap_or_else(Utc::now);
    let expires_at = Utc
        .with_ymd_and_hms(2027, 1, 20, 0, 0, 0)
        .single()
        .unwrap_or_else(Utc::now);

    ManifestPayload {
        schema: 1,
        sequence: 1,
        channel: "internal".to_string(),
        issuer: "is7mc-bundled-fallback".to_string(),
        issued_at,
        expires_at,
        min_launcher_version: "0.1.0".to_string(),
        default_target_version: DEFAULT_TARGET_VERSION.to_string(),
        entries,
        artifacts: vec![],
        revoked_artifact_ids: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use ed25519_dalek::{Signer, SigningKey};
    use rand::rngs::OsRng;

    fn sign_manifest(
        manifest: &ManifestPayload,
        key_id: &str,
        signing_key: &SigningKey,
    ) -> SignatureEnvelope {
        let bytes = serde_json::to_vec(manifest).unwrap();
        let sig = signing_key.sign(&bytes);
        SignatureEnvelope {
            key_id: key_id.to_string(),
            algorithm: "ed25519".to_string(),
            signature_b64: base64::engine::general_purpose::STANDARD.encode(sig.to_bytes()),
            payload_b64: base64::engine::general_purpose::STANDARD.encode(&bytes),
        }
    }

    #[test]
    fn verify_valid_and_reject_tampered_or_replay() {
        let signing_key = SigningKey::generate(&mut OsRng);
        let mut trust = TrustStore::new();
        trust.insert_key("dev-key-1", signing_key.verifying_key());

        let platform = PlatformInfo::current();
        let mut manifest = bundled_fallback_manifest(&platform);
        manifest.sequence = 5;
        let now = manifest.issued_at + Duration::hours(1);

        let env = sign_manifest(&manifest, "dev-key-1", &signing_key);
        let verified =
            verify_envelope(&env, &trust, 4, now, false, DEFAULT_ALLOWED_ORIGINS).unwrap();
        assert_eq!(verified.sequence, 5);

        // Replay older sequence must fail.
        assert_eq!(
            verify_envelope(&env, &trust, 6, now, false, DEFAULT_ALLOWED_ORIGINS)
                .unwrap_err()
                .code,
            ErrorCode::PolicyExpired
        );

        // Unknown key must fail.
        let mut bad_key = env.clone();
        bad_key.key_id = "untrusted".to_string();
        assert_eq!(
            verify_envelope(&bad_key, &trust, 0, now, false, DEFAULT_ALLOWED_ORIGINS)
                .unwrap_err()
                .code,
            ErrorCode::SignatureInvalid
        );

        // Tamper 1 byte in payload must fail.
        let mut raw = base64::engine::general_purpose::STANDARD
            .decode(&env.payload_b64)
            .unwrap();
        raw[10] ^= 0x01;
        let mut tampered = env.clone();
        tampered.payload_b64 = base64::engine::general_purpose::STANDARD.encode(&raw);
        assert_eq!(
            verify_envelope(&tampered, &trust, 0, now, false, DEFAULT_ALLOWED_ORIGINS)
                .unwrap_err()
                .code,
            ErrorCode::SignatureInvalid
        );

        // Expired manifest must fail when cache expired not allowed.
        let after_exp = manifest.expires_at + Duration::hours(1);
        assert_eq!(
            verify_envelope(&env, &trust, 0, after_exp, false, DEFAULT_ALLOWED_ORIGINS)
                .unwrap_err()
                .code,
            ErrorCode::PolicyExpired
        );
    }

    #[test]
    fn official_catalog_order_and_1214_security_block() {
        let raw = r#"{
            "latest": {"release": "26.4.1", "snapshot": "26.4.1"},
            "versions": [
                {"id": "26.4.1", "type": "release", "url": "https://piston-meta.mojang.com/a", "sha1": "aaa", "releaseTime": "2026-12-17T00:00:00Z"},
                {"id": "26.4-rc1", "type": "snapshot", "url": "https://piston-meta.mojang.com/s", "sha1": "sss", "releaseTime": "2026-12-10T00:00:00Z"},
                {"id": "1.21.10", "type": "release", "url": "https://piston-meta.mojang.com/b", "sha1": "bbb", "releaseTime": "2025-10-07T00:00:00Z"},
                {"id": "1.21.9", "type": "release", "url": "https://piston-meta.mojang.com/c", "sha1": "ccc", "releaseTime": "2025-09-30T00:00:00Z"},
                {"id": "1.21.4", "type": "release", "url": "https://piston-meta.mojang.com/d", "sha1": "ddd", "releaseTime": "2024-12-03T00:00:00Z"},
                {"id": "1.21.3", "type": "release", "url": "https://piston-meta.mojang.com/e", "sha1": "eee", "releaseTime": "2024-10-23T00:00:00Z"}
            ]
        }"#;
        let list = extract_official_releases_since_1_21_4(raw).unwrap();
        let ids: Vec<&str> = list.iter().map(|v| v.id.as_str()).collect();
        assert_eq!(ids, vec!["26.4.1", "1.21.10", "1.21.9", "1.21.4"]);

        let platform = PlatformInfo::current();
        let fallback = bundled_fallback_manifest(&platform);
        let e1214 = resolve_catalog_entry(&fallback, Engine::Native, "1.21.4", &platform).unwrap();
        assert_eq!(e1214.status, SupportStatus::Blocked);
        assert_eq!(e1214.reason_code.as_deref(), Some("SECURITY_BLOCKED"));
        assert!(!e1214.scopes.contains(&LaunchScope::OnlineIS7MC));

        let e12111 =
            resolve_catalog_entry(&fallback, Engine::Native, "1.21.11", &platform).unwrap();
        assert_eq!(e12111.status, SupportStatus::PendingTest);
        assert_eq!(e12111.resource_build.as_deref(), Some("26.4.1"));
        assert_eq!(e12111.target_protocol, Some(774));
    }

    #[test]
    fn url_allowlist_blocks_http_and_unknown_hosts() {
        assert!(validate_allowed_https_url(
            "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json",
            DEFAULT_ALLOWED_ORIGINS
        )
        .is_ok());
        assert!(validate_allowed_https_url(
            "http://piston-meta.mojang.com/a",
            DEFAULT_ALLOWED_ORIGINS
        )
        .is_err());
        assert!(
            validate_allowed_https_url("https://evil.example.com/a", DEFAULT_ALLOWED_ORIGINS)
                .is_err()
        );
    }
}
