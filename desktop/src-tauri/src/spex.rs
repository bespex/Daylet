//! The way to Spex, the AI of the Spexlets, delegated to [`bespex_desktop::spex_client`].

#[tauri::command]
pub fn spex_ready() -> bool {
    bespex_desktop::spex_client::is_ready()
}

/// Open Spex on an `event` (the id as in `daylet mcp`) or a `day` (its date).
#[tauri::command]
pub async fn spex_about(kind: String, id: String, title: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        bespex_desktop::spex_client::about("daylet", &kind, Some(&id), Some(&title))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}
