use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SCOPE: &str = "https://www.googleapis.com/auth/calendar.events";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GCalConfig {
    pub client_id: String,
    pub client_secret: String,
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_at: u64,
    pub reminder_minutes: u32,
    pub auto_sync: bool,
    pub event_map: HashMap<String, String>,
    pub last_sync: Option<u64>,
}

impl Default for GCalConfig {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            client_secret: String::new(),
            access_token: None,
            refresh_token: None,
            expires_at: 0,
            reminder_minutes: 10,
            auto_sync: true,
            event_map: HashMap::new(),
            last_sync: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct GCalStatus {
    pub connected: bool,
    pub has_credentials: bool,
    pub client_id: String,
    pub reminder_minutes: u32,
    pub auto_sync: bool,
    pub synced_count: usize,
    pub last_sync: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SyncTaskInput {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub date: String,      // YYYY-MM-DD
    pub time: String,      // HH:MM
    pub dur: i32,          // minutes
    pub prio: u8,          // 1..=4
    pub area_name: String,
    pub timezone: String,  // e.g. America/Manaus
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncReport {
    pub created: usize,
    pub updated: usize,
    pub deleted: usize,
    pub synced_total: usize,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: Option<u64>,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct EventCreated {
    id: String,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn config_path(data_dir: &PathBuf) -> PathBuf {
    data_dir.join("gcal_config.json")
}

pub fn load_config(data_dir: &PathBuf) -> GCalConfig {
    let p = config_path(data_dir);
    if let Ok(raw) = fs::read_to_string(&p) {
        if let Ok(cfg) = serde_json::from_str::<GCalConfig>(&raw) {
            return cfg;
        }
    }
    GCalConfig::default()
}

pub fn save_config(data_dir: &PathBuf, cfg: &GCalConfig) -> Result<(), String> {
    let p = config_path(data_dir);
    let tmp = data_dir.join("gcal_config.json.tmp");
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn status_of(cfg: &GCalConfig) -> GCalStatus {
    GCalStatus {
        connected: cfg.refresh_token.is_some() || cfg.access_token.is_some(),
        has_credentials: !cfg.client_id.trim().is_empty() && !cfg.client_secret.trim().is_empty(),
        client_id: cfg.client_id.clone(),
        reminder_minutes: cfg.reminder_minutes,
        auto_sync: cfg.auto_sync,
        synced_count: cfg.event_map.len(),
        last_sync: cfg.last_sync,
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn open_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    let res = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let res = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let res = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    res.map(|_| ()).map_err(|e| format!("Não foi possível abrir o navegador: {}", e))
}

pub fn connect_oauth(
    data_dir: &PathBuf,
    client_id: String,
    client_secret: String,
) -> Result<GCalStatus, String> {
    let cid = client_id.trim().to_string();
    let csec = client_secret.trim().to_string();
    if cid.is_empty() || csec.is_empty() {
        return Err("Informe o Client ID e o Client Secret do Google Cloud.".to_string());
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Falha ao abrir porta local para OAuth: {}", e))?;
    let port = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{}/callback", port);

    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent",
        url_encode(&cid),
        url_encode(&redirect_uri),
        url_encode(SCOPE)
    );

    open_browser(&auth_url)?;

    listener
        .set_nonblocking(false)
        .map_err(|e| e.to_string())?;

    // Aguarda retorno do navegador (timeout via stream read)
    let (mut stream, _) = listener
        .accept()
        .map_err(|e| format!("Erro ao receber retorno do Google: {}", e))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));

    let mut reader = BufReader::new(&stream);
    let mut first_line = String::new();
    reader
        .read_line(&mut first_line)
        .map_err(|e| format!("Falha ao ler requisição local: {}", e))?;

    let req_path = first_line.split_whitespace().nth(1).unwrap_or("");
    let query = req_path.split('?').nth(1).unwrap_or("");

    let mut code: Option<String> = None;
    let mut oauth_err: Option<String> = None;
    for pair in query.split('&') {
        let mut kv = pair.splitn(2, '=');
        let k = kv.next().unwrap_or("");
        let v = kv.next().unwrap_or("");
        if k == "code" {
            code = Some(url_decode(v));
        } else if k == "error" {
            oauth_err = Some(url_decode(v));
        }
    }

    let html_body = if code.is_some() {
        "<html><body style='font-family:sans-serif;background:#0d0a1c;color:#f0ebff;display:grid;place-items:center;height:100vh;margin:0'><div style='text-align:center;padding:28px;border:1px solid #3a2f7a;border-radius:16px;background:#151030'><h2>Gamelife RPG conectado!</h2><p>Sua conta Google Agenda foi autorizada. Pode fechar esta aba e voltar para o aplicativo.</p></div></body></html>"
    } else {
        "<html><body style='font-family:sans-serif;background:#0d0a1c;color:#ff8a8a;display:grid;place-items:center;height:100vh;margin:0'><div><h2>Autorização cancelada</h2><p>Volte ao Gamelife RPG para tentar novamente.</p></div></body></html>"
    };
    let http_resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html_body.len(),
        html_body
    );
    let _ = stream.write_all(http_resp.as_bytes());
    let _ = stream.flush();

    if let Some(err) = oauth_err {
        return Err(format!("Autorização negada pelo Google: {}", err));
    }
    let auth_code = code.ok_or_else(|| "Código de autorização não recebido.".to_string())?;

    let resp = ureq::post("https://oauth2.googleapis.com/token")
        .send_form(&[
            ("code", auth_code.as_str()),
            ("client_id", cid.as_str()),
            ("client_secret", csec.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .map_err(|e| format!("Erro ao trocar código por token: {}", e))?;

    let tok: TokenResponse = resp
        .into_json()
        .map_err(|e| format!("Resposta inválida do Google OAuth: {}", e))?;

    let mut cfg = load_config(data_dir);
    cfg.client_id = cid;
    cfg.client_secret = csec;
    cfg.access_token = Some(tok.access_token);
    if tok.refresh_token.is_some() {
        cfg.refresh_token = tok.refresh_token;
    }
    cfg.expires_at = now_secs() + tok.expires_in.unwrap_or(3600);
    save_config(data_dir, &cfg)?;
    Ok(status_of(&cfg))
}

fn ensure_access_token(data_dir: &PathBuf, cfg: &mut GCalConfig) -> Result<String, String> {
    if let Some(ref at) = cfg.access_token {
        if now_secs() + 60 < cfg.expires_at {
            return Ok(at.clone());
        }
    }
    let refresh = cfg
        .refresh_token
        .clone()
        .ok_or_else(|| "Sessão expirada. Reconecte sua conta Google Agenda.".to_string())?;

    let resp = ureq::post("https://oauth2.googleapis.com/token")
        .send_form(&[
            ("client_id", cfg.client_id.as_str()),
            ("client_secret", cfg.client_secret.as_str()),
            ("refresh_token", refresh.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .map_err(|e| format!("Falha ao renovar token Google: {}", e))?;

    let tok: TokenResponse = resp
        .into_json()
        .map_err(|e| format!("Resposta inválida ao renovar token: {}", e))?;

    cfg.access_token = Some(tok.access_token.clone());
    cfg.expires_at = now_secs() + tok.expires_in.unwrap_or(3600);
    save_config(data_dir, cfg)?;
    Ok(tok.access_token)
}

fn add_minutes_to_hhmm(time: &str, dur: i32) -> (String, bool) {
    let parts: Vec<&str> = time.split(':').collect();
    let h: i32 = parts.first().and_then(|x| x.parse().ok()).unwrap_or(9);
    let m: i32 = parts.get(1).and_then(|x| x.parse().ok()).unwrap_or(0);
    let total = h * 60 + m + dur.clamp(5, 360);
    if total >= 1440 {
        // Limita ao fim do mesmo dia (23:59) para não precisar calcular calendário de dia seguinte
        ("23:59".to_string(), true)
    } else {
        (format!("{:02}:{:02}", total / 60, total % 60), false)
    }
}

pub fn sync_tasks(data_dir: &PathBuf, tasks: Vec<SyncTaskInput>) -> Result<SyncReport, String> {
    let mut cfg = load_config(data_dir);
    if cfg.refresh_token.is_none() && cfg.access_token.is_none() {
        return Err("Google Agenda não conectada.".to_string());
    }
    let token = ensure_access_token(data_dir, &mut cfg)?;
    let auth_header = format!("Bearer {}", token);

    let mut created = 0usize;
    let mut updated = 0usize;
    let mut deleted = 0usize;

    let active_ids: HashSet<String> = tasks.iter().map(|t| t.id.clone()).collect();

    // Remove da agenda tarefas concluídas, excluídas ou que ficaram sem horário
    let stale: Vec<(String, String)> = cfg
        .event_map
        .iter()
        .filter(|(tid, _)| !active_ids.contains(*tid))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    for (tid, eid) in stale {
        let url = format!(
            "https://www.googleapis.com/calendar/v3/calendars/primary/events/{}",
            url_encode(&eid)
        );
        // Ignora 404/410 se o usuário já apagou manualmente na agenda
        let _ = ureq::delete(&url).set("Authorization", &auth_header).call();
        cfg.event_map.remove(&tid);
        deleted += 1;
    }

    // Cria ou atualiza eventos de tarefas pendentes com data e hora
    for t in &tasks {
        let (end_hhmm, _) = add_minutes_to_hhmm(&t.time, t.dur);
        let start_dt = format!("{}T{}:00", t.date, t.time);
        let end_dt = format!("{}T{}:00", t.date, end_hhmm);
        let summary = format!("⚡ [P{}] {}", t.prio, t.title);
        let description = if t.desc.trim().is_empty() {
            format!("Gamelife RPG · Área: {}", t.area_name)
        } else {
            format!("{}\n\nGamelife RPG · Área: {}", t.desc.trim(), t.area_name)
        };

        let body = json!({
            "summary": summary,
            "description": description,
            "start": {
                "dateTime": start_dt,
                "timeZone": t.timezone
            },
            "end": {
                "dateTime": end_dt,
                "timeZone": t.timezone
            },
            "reminders": {
                "useDefault": false,
                "overrides": [
                    { "method": "popup", "minutes": cfg.reminder_minutes }
                ]
            }
        });

        if let Some(existing_eid) = cfg.event_map.get(&t.id).cloned() {
            let url = format!(
                "https://www.googleapis.com/calendar/v3/calendars/primary/events/{}",
                url_encode(&existing_eid)
            );
            match ureq::request("PATCH", &url)
                .set("Authorization", &auth_header)
                .send_json(body.clone())
            {
                Ok(_) => {
                    updated += 1;
                    continue;
                }
                Err(_) => {
                    // Se o evento foi apagado na agenda, recria abaixo
                    cfg.event_map.remove(&t.id);
                }
            }
        }

        let resp = ureq::post("https://www.googleapis.com/calendar/v3/calendars/primary/events")
            .set("Authorization", &auth_header)
            .send_json(body)
            .map_err(|e| format!("Falha ao criar evento '{}': {}", t.title, e))?;

        let ev: EventCreated = resp
            .into_json()
            .map_err(|e| format!("Resposta inválida ao criar evento: {}", e))?;
        cfg.event_map.insert(t.id.clone(), ev.id);
        created += 1;
    }

    cfg.last_sync = Some(now_secs());
    save_config(data_dir, &cfg)?;

    Ok(SyncReport {
        created,
        updated,
        deleted,
        synced_total: cfg.event_map.len(),
    })
}
