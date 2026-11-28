#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gcal;

use directories::ProjectDirs;
use gcal::{GCalStatus, SyncReport, SyncTaskInput};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("com", "gamelife", "gamelife-rpg-tauri") {
        let dir = proj.data_dir().to_path_buf();
        let _ = fs::create_dir_all(&dir);
        dir
    } else {
        let dir = PathBuf::from("data");
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

fn state_path() -> PathBuf {
    data_dir().join("state.json")
}

#[derive(Serialize)]
struct StorageInfo {
    path: String,
    bytes: u64,
}

#[derive(Serialize)]
struct OpenedFile {
    name: String,
    content: String,
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() { input[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if i + 1 < input.len() {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < input.len() {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

#[tauri::command]
fn load_state() -> Result<Option<String>, String> {
    let path = state_path();
    if !path.exists() {
        return Ok(None);
    }
    fs::read_to_string(&path)
        .map(Some)
        .map_err(|e| format!("Falha ao ler estado local: {}", e))
}

#[tauri::command]
fn save_state(json: String) -> Result<String, String> {
    let path = state_path();
    let tmp = data_dir().join("state.json.tmp");
    fs::write(&tmp, json.as_bytes()).map_err(|e| format!("Falha ao gravar temporário: {}", e))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Falha ao substituir estado: {}", e))?;
    Ok(path.display().to_string())
}

#[tauri::command]
fn get_storage_info() -> Result<StorageInfo, String> {
    let path = state_path();
    let bytes = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    Ok(StorageInfo {
        path: path.display().to_string(),
        bytes,
    })
}

#[tauri::command]
fn save_text_file(default_name: String, content: String, ext: String) -> Result<Option<String>, String> {
    let dialog = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter(&ext.to_uppercase(), &[ext.as_str()]);
    if let Some(path) = dialog.save_file() {
        fs::write(&path, content.as_bytes()).map_err(|e| format!("Falha ao salvar arquivo: {}", e))?;
        Ok(Some(path.display().to_string()))
    } else {
        Ok(None)
    }
}

#[tauri::command]
fn open_json_file() -> Result<Option<OpenedFile>, String> {
    let dialog = rfd::FileDialog::new().add_filter("JSON", &["json"]);
    if let Some(path) = dialog.pick_file() {
        let content = fs::read_to_string(&path).map_err(|e| format!("Falha ao abrir arquivo: {}", e))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "backup.json".to_string());
        Ok(Some(OpenedFile { name, content }))
    } else {
        Ok(None)
    }
}

#[tauri::command]
fn open_image_file() -> Result<Option<String>, String> {
    let dialog = rfd::FileDialog::new().add_filter("Imagens", &["png", "jpg", "jpeg", "webp", "gif"]);
    if let Some(path) = dialog.pick_file() {
        let bytes = fs::read(&path).map_err(|e| format!("Falha ao ler imagem: {}", e))?;
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_lowercase();
        let mime = match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "gif" => "image/gif",
            _ => "image/png",
        };
        let b64 = encode_base64(&bytes);
        Ok(Some(format!("data:{};base64,{}", mime, b64)))
    } else {
        Ok(None)
    }
}

#[tauri::command]
fn gcal_status() -> Result<GCalStatus, String> {
    let cfg = gcal::load_config(&data_dir());
    Ok(gcal::status_of(&cfg))
}

#[tauri::command]
fn gcal_save_prefs(reminder_minutes: u32, auto_sync: bool) -> Result<GCalStatus, String> {
    let dir = data_dir();
    let mut cfg = gcal::load_config(&dir);
    cfg.reminder_minutes = reminder_minutes.clamp(0, 1440);
    cfg.auto_sync = auto_sync;
    gcal::save_config(&dir, &cfg)?;
    Ok(gcal::status_of(&cfg))
}

#[tauri::command]
async fn gcal_connect(client_id: String, client_secret: String) -> Result<GCalStatus, String> {
    let dir = data_dir();
    tauri::async_runtime::spawn_blocking(move || gcal::connect_oauth(&dir, client_id, client_secret))
        .await
        .map_err(|e| format!("Falha interna na autenticação: {}", e))?
}

#[tauri::command]
fn gcal_disconnect() -> Result<GCalStatus, String> {
    let dir = data_dir();
    let mut cfg = gcal::load_config(&dir);
    cfg.access_token = None;
    cfg.refresh_token = None;
    cfg.expires_at = 0;
    gcal::save_config(&dir, &cfg)?;
    Ok(gcal::status_of(&cfg))
}

#[tauri::command]
async fn gcal_sync_tasks(tasks: Vec<SyncTaskInput>) -> Result<SyncReport, String> {
    let dir = data_dir();
    tauri::async_runtime::spawn_blocking(move || gcal::sync_tasks(&dir, tasks))
        .await
        .map_err(|e| format!("Falha interna na sincronização: {}", e))?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_state,
            save_state,
            get_storage_info,
            save_text_file,
            open_json_file,
            open_image_file,
            gcal_status,
            gcal_save_prefs,
            gcal_connect,
            gcal_disconnect,
            gcal_sync_tasks
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Gamelife RPG");
}
