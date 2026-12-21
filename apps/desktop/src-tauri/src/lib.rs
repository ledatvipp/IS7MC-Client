//! Tauri 2 host exposing typed, least-privilege commands backed by `LauncherOrchestrator`.

use std::sync::Arc;

use launcher_contracts::{
    AccountSummary, AiTuneRecommendation, CacheCleanupResult, CachePreview, CatalogEntry,
    DeviceCodeChallenge, DiagnosticsExportResult, Engine, ErrorCode, Language, LaunchScope,
    LauncherError, LauncherSettings, LauncherSnapshot, MicrosoftBrowserAuthStart,
    MicrosoftPollResult, NewsFeed, OperationEvent, ProfilePatch, SaveProfileResult,
    ServerStatusSnapshot, UpdateOffer,
};
use launcher_core::LauncherOrchestrator;
use tauri::{Emitter, Manager, State};
use uuid::Uuid;

struct AppState {
    core: Arc<LauncherOrchestrator>,
}

#[tauri::command]
async fn get_snapshot(state: State<'_, AppState>) -> Result<LauncherSnapshot, LauncherError> {
    Ok(state.core.get_snapshot().await)
}

#[tauri::command]
async fn list_versions(
    state: State<'_, AppState>,
    engine: Option<Engine>,
    include_snapshots: Option<bool>,
    force_refresh: Option<bool>,
) -> Result<Vec<CatalogEntry>, LauncherError> {
    Ok(state
        .core
        .list_versions_live(
            engine,
            include_snapshots.unwrap_or(false),
            force_refresh.unwrap_or(false),
        )
        .await)
}

#[tauri::command]
async fn save_profile(
    state: State<'_, AppState>,
    profile_id: Uuid,
    patch: ProfilePatch,
    expected_generation: u64,
) -> Result<SaveProfileResult, LauncherError> {
    state
        .core
        .save_profile(profile_id, patch, expected_generation)
        .await
}

#[tauri::command]
async fn set_language(
    state: State<'_, AppState>,
    language: Language,
) -> Result<LauncherSettings, LauncherError> {
    state.core.set_language(language).await
}

#[tauri::command]
async fn create_offline_profile(
    state: State<'_, AppState>,
    name: String,
) -> Result<AccountSummary, LauncherError> {
    state.core.create_offline_profile(&name).await
}

#[tauri::command]
async fn select_account(
    state: State<'_, AppState>,
    account_id: Uuid,
) -> Result<LauncherSnapshot, LauncherError> {
    state.core.select_account(account_id).await
}

#[tauri::command]
async fn remove_account(
    state: State<'_, AppState>,
    account_id: Uuid,
    confirm: bool,
) -> Result<(), LauncherError> {
    state.core.remove_account(account_id, confirm).await
}

#[tauri::command]
async fn begin_microsoft_browser_login(
    state: State<'_, AppState>,
) -> Result<MicrosoftBrowserAuthStart, LauncherError> {
    state.core.begin_microsoft_browser_login().await
}

#[tauri::command]
async fn begin_microsoft_login(
    state: State<'_, AppState>,
) -> Result<DeviceCodeChallenge, LauncherError> {
    state.core.begin_microsoft_login().await
}

#[tauri::command]
async fn begin_play(
    state: State<'_, AppState>,
    profile_id: Uuid,
    scope: LaunchScope,
) -> Result<OperationEvent, LauncherError> {
    state.core.begin_play(profile_id, scope).await
}

#[tauri::command]
async fn cancel_operation(
    state: State<'_, AppState>,
    operation_id: Uuid,
) -> Result<OperationEvent, LauncherError> {
    state.core.cancel_operation(operation_id).await
}

#[tauri::command]
async fn repair_instance(
    state: State<'_, AppState>,
    profile_id: Uuid,
) -> Result<OperationEvent, LauncherError> {
    state.core.repair_instance(profile_id).await
}

#[tauri::command]
async fn cache_preview(state: State<'_, AppState>) -> Result<CachePreview, LauncherError> {
    Ok(state.core.cache_preview().await)
}

#[tauri::command]
async fn cache_cleanup(
    state: State<'_, AppState>,
    preview_id: Uuid,
    confirm: bool,
) -> Result<CacheCleanupResult, LauncherError> {
    state.core.cache_cleanup(preview_id, confirm).await
}

#[tauri::command]
async fn export_diagnostics(
    state: State<'_, AppState>,
    consent: bool,
) -> Result<DiagnosticsExportResult, LauncherError> {
    state.core.export_diagnostics(consent).await
}

#[tauri::command]
async fn check_update(state: State<'_, AppState>) -> Result<UpdateOffer, LauncherError> {
    Ok(state.core.check_update().await)
}

#[tauri::command]
async fn apply_launcher_update(
    state: State<'_, AppState>,
    offer: UpdateOffer,
) -> Result<(), LauncherError> {
    state.core.apply_launcher_update(offer).await
}

#[tauri::command]
async fn get_server_status(
    state: State<'_, AppState>,
    force: bool,
) -> Result<ServerStatusSnapshot, LauncherError> {
    Ok(state.core.get_server_status(force).await)
}

#[tauri::command]
async fn recommend_ai_settings(
    state: State<'_, AppState>,
    profile_id: Option<Uuid>,
) -> Result<AiTuneRecommendation, LauncherError> {
    Ok(state.core.recommend_ai_settings(profile_id).await)
}

#[tauri::command]
async fn get_news_feed(state: State<'_, AppState>) -> Result<NewsFeed, LauncherError> {
    Ok(state.core.get_news_feed().await)
}

#[tauri::command]
async fn set_ms_client_id(
    state: State<'_, AppState>,
    client_id: Option<String>,
) -> Result<LauncherSettings, LauncherError> {
    state.core.set_ms_client_id(client_id).await
}

#[tauri::command]
async fn poll_microsoft_login(
    state: State<'_, AppState>,
    operation_id: Uuid,
) -> Result<MicrosoftPollResult, LauncherError> {
    state.core.poll_microsoft_login(operation_id).await
}

#[tauri::command]
async fn stop_game(
    state: State<'_, AppState>,
    session_id: Uuid,
    confirm: bool,
) -> Result<(), LauncherError> {
    state.core.stop_game(session_id, confirm).await
}

#[tauri::command]
async fn open_external_url(url: String) -> Result<(), LauncherError> {
    let allowed = url.starts_with("https://www.microsoft.com/link")
        || url.starts_with("https://microsoft.com/link")
        || url.starts_with("https://login.microsoftonline.com/")
        || url.starts_with("https://is7mc.net/")
        || url.starts_with("https://www.is7mc.net/")
        || url.starts_with("https://discord.com/")
        || url.starts_with("https://github.com/ledatvipp/IS7MC-Client")
        || url.starts_with("https://aka.ms/mce-reviewappid")
        || url.starts_with("https://portal.azure.com/");
    if !allowed {
        return Err(LauncherError::new(
            ErrorCode::Unknown,
            "error.url_not_allowed",
            true,
        ));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Stdio;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &url])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    Ok(())
}

#[tauri::command]
async fn open_instance_folder(
    state: State<'_, AppState>,
    profile_id: Option<Uuid>,
) -> Result<String, LauncherError> {
    let dir = state.core.resolve_instance_game_dir(profile_id).await?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Stdio;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("explorer.exe")
            .arg(&dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    Ok(dir.to_string_lossy().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let core =
        LauncherOrchestrator::open_default_fast().expect("failed to initialize launcher data dir");
    let mut rx = core.subscribe_events();
    let core_for_setup = Arc::clone(&core);

    tauri::Builder::default()
        .manage(AppState {
            core: Arc::clone(&core),
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                core_for_setup.spawn_background_runtime_discovery();
                while let Ok(ev) = rx.recv().await {
                    let _ = handle.emit("launcher://event", ev);
                }
            });
            let _ = app.get_webview_window("main");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            list_versions,
            save_profile,
            set_language,
            create_offline_profile,
            select_account,
            remove_account,
            begin_microsoft_browser_login,
            begin_microsoft_login,
            begin_play,
            cancel_operation,
            repair_instance,
            cache_preview,
            cache_cleanup,
            export_diagnostics,
            check_update,
            apply_launcher_update,
            get_server_status,
            recommend_ai_settings,
            get_news_feed,
            set_ms_client_id,
            poll_microsoft_login,
            stop_game,
            open_external_url,
            open_instance_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running IS7MC Client");
}
