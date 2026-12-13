use crate::crypto;
use crate::model::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Write as _;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const CODEX_AUMID: &str = "shell:AppsFolder\\OpenAI.Codex_2p2nqsd0c76g0!App";
pub const USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";
pub const TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
pub const MODELS_URL: &str = "https://chatgpt.com/backend-api/codex/models";
pub const DEFAULT_CLIENT_VERSION: &str = "0.177.1";

/* --------------------------------- state ---------------------------------- */

#[derive(Default)]
pub struct Runtime {
    pub codex_running: bool,
    pub codex_email: Option<String>,
    pub unmanaged_login: bool,
    pub last_check: i64,
    pub last_switch: i64,
    pub pending_return: bool,
    pub pending_switch: Option<PendingSwitch>,
    pub login: Option<LoginUi>,
    pub login_pid: u32,
    pub limited: HashMap<String, i64>,
    pub preferred_was_blocked: bool,
    pub runner_job: Option<String>,
    pub started_at: i64,
    pub codex_cli: Option<String>,
    pub last_all_blocked_notice: i64,
    pub auto_snooze_until: i64,
    pub model_cache: HashMap<String, (i64, ModelCatalog)>,
    pub codex_version: Option<String>,
}

pub struct Inner {
    pub vault: VaultFile,
    pub runtime: Runtime,
}

pub struct AppState {
    pub dir: PathBuf,
    pub http: reqwest::Client,
    pub inner: tokio::sync::Mutex<Inner>,
    pub switch_lock: tokio::sync::Mutex<()>,
    pub quit: AtomicBool,
    pub login_cancel: AtomicBool,
    pub runner_cancel: AtomicBool,
    pub refresh_busy: AtomicBool,
    pub runner_pid: AtomicU32,
}

pub fn app_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("CodexRelay")
}

pub fn codex_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".codex")
}

pub fn codex_auth_path() -> PathBuf {
    codex_home().join("auth.json")
}

fn vault_path(dir: &Path) -> PathBuf {
    dir.join("relay.json")
}

pub fn log(state: &AppState, level: &str, message: &str) {
    let _ = std::fs::create_dir_all(&state.dir);
    let path = state.dir.join("relay.log");
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 2_000_000 {
            let _ = std::fs::remove_file(&path);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(
            f,
            "{} {} {}",
            chrono::Utc::now().to_rfc3339(),
            level,
            message
        );
    }
}

fn load_vault(dir: &Path) -> VaultFile {
    let path = vault_path(dir);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => return default_vault(),
    };
    match serde_json::from_str::<VaultFile>(&text) {
        Ok(v) => v,
        Err(e) => {
            let backup = dir.join(format!(
                "relay.corrupt-{}.json",
                chrono::Utc::now().timestamp()
            ));
            let _ = std::fs::copy(&path, backup);
            eprintln!("Codex Relay: vault was unreadable ({e}); started a fresh one");
            default_vault()
        }
    }
}

fn write_vault_file(dir: &Path, vault: &VaultFile) {
    let _ = std::fs::create_dir_all(dir);
    let path = vault_path(dir);
    let tmp = dir.join("relay.json.tmp");
    let text = match serde_json::to_string_pretty(vault) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Codex Relay: could not encode vault: {e}");
            return;
        }
    };
    if std::fs::write(&tmp, text).is_err() {
        return;
    }
    if std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

pub fn persist_locked(state: &AppState, inner: &Inner) {
    write_vault_file(&state.dir, &inner.vault);
}

pub async fn save(state: &AppState) {
    let inner = state.inner.lock().await;
    persist_locked(state, &inner);
}

pub fn add_activity(inner: &mut Inner, kind: &str, title: &str, detail: &str) {
    inner.vault.activities.insert(
        0,
        Activity {
            id: uuid::Uuid::new_v4().to_string(),
            ts: now_secs(),
            kind: kind.to_string(),
            title: title.to_string(),
            detail: detail.to_string(),
        },
    );
    inner.vault.activities.truncate(80);
}

/* --------------------------------- paths ---------------------------------- */

fn version_key(name: &str) -> Vec<u32> {
    name.trim_start_matches("OpenAI.Codex_")
        .split(|c| c == '_' || c == '-')
        .next()
        .unwrap_or("")
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect()
}

pub fn find_codex_cli(setting: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = setting {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    let root = Path::new("C:\\Program Files\\WindowsApps");
    if let Ok(rd) = std::fs::read_dir(root) {
        let mut found: Vec<(Vec<u32>, PathBuf)> = Vec::new();
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("OpenAI.Codex_") || name.contains("PrimaryRuntime") {
                continue;
            }
            let exe = entry.path().join("app").join("resources").join("codex.exe");
            if exe.is_file() {
                found.push((version_key(&name), exe));
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        if let Some((_, exe)) = found.pop() {
            return Some(exe);
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let cmd = PathBuf::from(appdata).join("npm").join("codex.cmd");
        if cmd.is_file() {
            return Some(cmd);
        }
    }
    None
}

fn is_wrapped_cmd(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()),
        Some(e) if e == "cmd" || e == "bat"
    )
}

pub fn codex_command(cli: &Path) -> Command {
    if is_wrapped_cmd(cli) {
        let mut c = Command::new("cmd.exe");
        c.arg("/C").arg(cli);
        c
    } else {
        Command::new(cli)
    }
}

pub fn cli_path(state: &AppState) -> Option<PathBuf> {
    // runtime cache first, then the setting, then detection
    let cached = state
        .inner
        .try_lock()
        .ok()
        .and_then(|inner| inner.runtime.codex_cli.clone());
    if let Some(p) = cached {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    find_codex_cli(None)
}

/* ------------------------------ codex process ----------------------------- */

fn app_pids() -> Vec<u32> {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes()
        .iter()
        .filter_map(|(pid, p)| {
            let name = p.name().to_string_lossy().to_ascii_lowercase();
            if name != "codex.exe" && name != "chatgpt.exe" {
                return None;
            }
            let path = p
                .exe()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            if path.contains("openai.codex") {
                Some(pid.as_u32())
            } else {
                None
            }
        })
        .collect()
}

pub fn codex_is_running() -> bool {
    !app_pids().is_empty()
}

fn close_codex() -> Result<(), String> {
    let pids = app_pids();
    if pids.is_empty() {
        return Ok(());
    }
    for pid in &pids {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string()])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if app_pids().is_empty() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    for pid in app_pids() {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    std::thread::sleep(Duration::from_millis(700));
    if app_pids().is_empty() {
        Ok(())
    } else {
        Err("Codex did not close. Close it yourself, then try again.".to_string())
    }
}

pub fn launch_codex() -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(CODEX_AUMID)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Could not open Codex: {e}"))?;
    std::thread::sleep(Duration::from_millis(1800));
    if codex_is_running() {
        return Ok(());
    }
    // Fallback to the CLI launcher.
    if let Some(cli) = find_codex_cli(None) {
        let _ = codex_command(&cli)
            .arg("app")
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        std::thread::sleep(Duration::from_millis(1500));
    }
    Ok(())
}

/* ---------------------------------- auth ---------------------------------- */

pub fn sync_active_from_codex(inner: &mut Inner) {
    let path = codex_auth_path();
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => {
            inner.vault.active_id = None;
            inner.runtime.codex_email = None;
            inner.runtime.unmanaged_login = false;
            return;
        }
    };
    let auth = match AuthFile::parse(&text) {
        Ok(a) => a,
        Err(_) => {
            inner.runtime.unmanaged_login = true;
            return;
        }
    };
    if !auth.is_chatgpt() {
        inner.vault.active_id = None;
        inner.runtime.codex_email = auth.email();
        inner.runtime.unmanaged_login = false;
        return;
    }
    let email = auth.email();
    let account_id = auth.chatgpt_account_id();
    let plan = auth.plan_hint();
    let enc = crypto::encrypt_text(&text).ok();

    let mut matched: Option<String> = None;
    for a in inner.vault.accounts.iter_mut() {
        let same_account = match (&account_id, &a.chatgpt_account_id) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        };
        let same_email = match (&email, &a.email) {
            (Some(x), Some(y)) => x.eq_ignore_ascii_case(y),
            _ => false,
        };
        if same_account || same_email {
            if let Some(enc) = &enc {
                a.auth_enc = enc.clone();
            }
            if a.email.is_none() {
                a.email = email.clone();
            }
            if a.chatgpt_account_id.is_none() {
                a.chatgpt_account_id = account_id.clone();
            }
            if a.plan.is_none() {
                a.plan = plan.clone();
            }
            matched = Some(a.id.clone());
            break;
        }
    }
    match matched {
        Some(id) => {
            inner.vault.active_id = Some(id);
            inner.runtime.codex_email = email;
            inner.runtime.unmanaged_login = false;
        }
        None => {
            inner.vault.active_id = None;
            inner.runtime.codex_email = email;
            inner.runtime.unmanaged_login = true;
        }
    }
}

fn backup_auth(dir: &Path) {
    let path = codex_auth_path();
    if !path.is_file() {
        return;
    }
    let backups = dir.join("backups");
    let _ = std::fs::create_dir_all(&backups);
    let name = format!(
        "auth-{}.json",
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    );
    let _ = std::fs::copy(&path, backups.join(name));
}

fn write_codex_auth(state: &AppState, text: &str) -> Result<(), String> {
    let home = codex_home();
    std::fs::create_dir_all(&home).map_err(|e| format!("Could not open the Codex folder: {e}"))?;
    backup_auth(&state.dir);
    let target = home.join("auth.json");
    if target.exists() {
        if let Ok(meta) = std::fs::metadata(&target) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = std::fs::set_permissions(&target, perms);
            }
        }
    }
    let tmp = home.join(format!("auth.json.relay-{}.tmp", std::process::id()));
    {
        let mut f = std::fs::File::create(&tmp)
            .map_err(|e| format!("Could not write the Codex login: {e}"))?;
        f.write_all(text.as_bytes())
            .map_err(|e| format!("Could not write the Codex login: {e}"))?;
        let _ = f.sync_all();
    }
    let mut last = String::new();
    for _ in 0..8 {
        match std::fs::rename(&tmp, &target) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = e.to_string();
                std::thread::sleep(Duration::from_millis(220));
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    Err(format!(
        "Windows blocked the Codex login file. Close Codex and try again. ({last})"
    ))
}

pub async fn refresh_auth_token(
    client: &reqwest::Client,
    auth: &AuthFile,
) -> Result<AuthFile, String> {
    let refresh = auth
        .refresh_token()
        .ok_or_else(|| "This account needs a new sign-in.".to_string())?;
    let body = json!({
        "client_id": auth.client_id(),
        "grant_type": "refresh_token",
        "refresh_token": refresh,
        "scope": "openid profile email"
    });
    let resp = client
        .post(TOKEN_URL)
        .header("content-type", "application/json")
        .json(&body)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| format!("Could not reach the sign-in service: {e}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        if status.as_u16() == 401
            || text.contains("invalid_grant")
            || text.contains("refresh_token_reused")
        {
            return Err("Sign in again. The saved login is no longer valid.".to_string());
        }
        return Err(format!("Could not refresh the login (HTTP {status})."));
    }
    let v: Value = serde_json::from_str(&text)
        .map_err(|_| "The sign-in service returned an unreadable answer.".to_string())?;
    let access = v["access_token"]
        .as_str()
        .ok_or_else(|| "The sign-in service did not return a token.".to_string())?
        .to_string();
    let new_refresh = v["refresh_token"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| refresh.to_string());
    let id = v["id_token"].as_str().unwrap_or_default().to_string();
    Ok(auth.with_tokens(access, new_refresh, id))
}

#[derive(Debug)]
pub enum UsageError {
    Unauthorized,
    Message(String),
}

pub async fn fetch_usage(
    client: &reqwest::Client,
    auth: &AuthFile,
) -> Result<Usage, UsageError> {
    let token = auth
        .access_token()
        .ok_or(UsageError::Unauthorized)?
        .to_string();
    let mut req = client
        .get(USAGE_URL)
        .header("authorization", format!("Bearer {token}"))
        .header("user-agent", "CodexRelay/0.1 (codex-cli/0.177.1)")
        .header("origin", "https://chatgpt.com")
        .header("accept", "application/json")
        .timeout(Duration::from_secs(25));
    if let Some(account) = auth.chatgpt_account_id() {
        req = req.header("chatgpt-account-id", account);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| UsageError::Message(format!("Usage check failed: {e}")))?;
    let status = resp.status();
    if status.as_u16() == 401 {
        return Err(UsageError::Unauthorized);
    }
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(UsageError::Message(format!(
            "Usage check failed (HTTP {status})."
        )));
    }
    let v: Value = serde_json::from_str(&text)
        .map_err(|_| UsageError::Message("Usage answer was unreadable.".to_string()))?;
    Ok(parse_usage(&v, now_secs()))
}

/* --------------------------------- models --------------------------------- */

#[derive(Debug)]
enum ModelsError {
    Unauthorized,
    Message(String),
}

fn codex_version(state: &AppState) -> Option<String> {
    if let Ok(inner) = state.inner.try_lock() {
        if let Some(v) = &inner.runtime.codex_version {
            return Some(v.clone());
        }
    }
    let cli = cli_path(state)?;
    let mut cmd = codex_command(&cli);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let ver = text
        .split_whitespace()
        .find(|t| {
            t.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
                && t.matches('.').count() >= 2
        })?
        .trim()
        .to_string();
    if let Ok(mut inner) = state.inner.try_lock() {
        inner.runtime.codex_version = Some(ver.clone());
    }
    Some(ver)
}

async fn fetch_models_http(
    client: &reqwest::Client,
    auth: &AuthFile,
    version: &str,
) -> Result<Vec<ModelInfo>, ModelsError> {
    let token = auth
        .access_token()
        .ok_or(ModelsError::Unauthorized)?;
    let mut req = client
        .get(MODELS_URL)
        .query(&[("client_version", version)])
        .header("authorization", format!("Bearer {token}"))
        .header("origin", "https://chatgpt.com")
        .header("accept", "application/json");
    if let Some(id) = auth.chatgpt_account_id() {
        req = req.header("chatgpt-account-id", id);
    }
    let resp = req.send().await.map_err(|e| {
        ModelsError::Message(format!("Could not reach the model list: {e}"))
    })?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(ModelsError::Unauthorized);
    }
    if !status.is_success() {
        return Err(ModelsError::Message(format!(
            "The model list returned HTTP {status}."
        )));
    }
    let v: Value = serde_json::from_str(&text).map_err(|_| {
        ModelsError::Message("The model list was unreadable.".to_string())
    })?;
    let models = parse_models(&v);
    if models.is_empty() {
        return Err(ModelsError::Message(
            "No models are available for this account.".to_string(),
        ));
    }
    Ok(models)
}

/// Ask the ChatGPT backend which models the account can use. The answer is
/// cached for ten minutes because the catalog changes slowly.
pub async fn models_for_account(
    state: &AppState,
    account_id: Option<&str>,
    refresh: bool,
) -> Result<ModelCatalog, String> {
    let now = now_secs();
    let (id, email, plan, stored_account_id, auth_text, active) = {
        let inner = state.inner.lock().await;
        let acc = match account_id {
            Some(want) => inner.vault.accounts.iter().find(|a| a.id == want),
            None => inner
                .vault
                .active_id
                .as_ref()
                .and_then(|aid| inner.vault.accounts.iter().find(|a| &a.id == aid))
                .or_else(|| inner.vault.accounts.first()),
        }
        .ok_or_else(|| "Add a ChatGPT account first.".to_string())?;
        let active = inner.vault.active_id.as_deref() == Some(acc.id.as_str());
        let auth_text = crypto::decrypt_text(&acc.auth_enc).map_err(|e| e.to_string())?;
        (
            acc.id.clone(),
            acc.display_email(),
            acc.plan.clone(),
            acc.chatgpt_account_id.clone(),
            auth_text,
            active,
        )
    };
    if !refresh {
        let inner = state.inner.lock().await;
        if let Some((at, cat)) = inner.runtime.model_cache.get(&id) {
            if now - *at < 600 {
                return Ok(cat.clone());
            }
        }
    }
    let mut auth = AuthFile::parse(&auth_text)?;
    if active {
        if let Ok(live_text) = std::fs::read_to_string(codex_auth_path()) {
            if let Ok(live) = AuthFile::parse(&live_text) {
                let same = match (&stored_account_id, live.chatgpt_account_id()) {
                    (Some(x), Some(y)) => x == &y,
                    _ => live
                        .email()
                        .as_deref()
                        .map(|e| e.eq_ignore_ascii_case(&email))
                        .unwrap_or(false),
                };
                if same {
                    auth = live;
                }
            }
        }
    }
    let version = codex_version(state).unwrap_or_else(|| DEFAULT_CLIENT_VERSION.to_string());
    let client = state.http.clone();
    let mut result = fetch_models_http(&client, &auth, &version).await;
    if matches!(result, Err(ModelsError::Unauthorized)) {
        if active && codex_is_running() {
            return Err("Codex is refreshing this login. Try again in a moment.".to_string());
        }
        let refreshed = refresh_auth_token(&client, &auth).await?;
        {
            let mut inner = state.inner.lock().await;
            if let Some(acc) = inner.vault.accounts.iter_mut().find(|a| a.id == id) {
                if let Ok(text) = refreshed.to_json() {
                    if let Ok(enc) = crypto::encrypt_text(&text) {
                        acc.auth_enc = enc;
                    }
                }
            }
            persist_locked(state, &inner);
        }
        auth = refreshed;
        result = fetch_models_http(&client, &auth, &version).await;
    }
    let models = match result {
        Ok(m) => m,
        Err(ModelsError::Unauthorized) => {
            return Err("Sign in again. The saved login is no longer valid.".to_string())
        }
        Err(ModelsError::Message(e)) => return Err(e),
    };
    let cat = ModelCatalog {
        account_id: id.clone(),
        email: Some(email),
        plan,
        models,
        fetched_at: now,
    };
    {
        let mut inner = state.inner.lock().await;
        inner.runtime.model_cache.insert(id, (now, cat.clone()));
    }
    Ok(cat)
}

#[tauri::command]
pub async fn list_models(
    state: State<'_, AppState>,
    account_id: Option<String>,
    refresh: Option<bool>,
) -> Result<ModelCatalog, String> {
    models_for_account(&state, account_id.as_deref(), refresh.unwrap_or(false)).await
}

fn toml_quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn set_config_model(text: &str, key: &str, value: &str) -> String {
    let mut out = String::new();
    let mut done = false;
    let mut in_table = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_table = true;
        }
        let at_top = line.len() == line.trim_start().len();
        let is_key = !in_table
            && at_top
            && (trimmed.starts_with(&format!("{key} =")) || trimmed.starts_with(&format!("{key}=")));
        if is_key {
            if !done {
                out.push_str(&format!("{key} = {value}\n"));
                done = true;
            }
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !done {
        out.insert_str(0, &format!("{key} = {value}\n"));
    }
    out
}

fn write_codex_model(state: &AppState, model: &str, effort: &str) -> Result<(), String> {
    let path = codex_home().join("config.toml");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    if path.is_file() {
        let backups = state.dir.join("backups");
        let _ = std::fs::create_dir_all(&backups);
        let dst = backups.join(format!(
            "config-{}.toml",
            chrono::Utc::now().format("%Y%m%d-%H%M%S")
        ));
        let _ = std::fs::copy(&path, &dst);
    }
    let mut text = set_config_model(&old, "model", &toml_quote(model));
    text = set_config_model(&text, "model_reasoning_effort", &toml_quote(effort));
    std::fs::write(&path, text)
        .map_err(|e| format!("Could not update the Codex config: {e}"))
}

#[tauri::command]
pub async fn apply_model(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: Option<String>,
    model: String,
    effort: Option<String>,
    apply_to_codex: bool,
) -> Result<Snapshot, String> {
    let cat = models_for_account(&state, account_id.as_deref(), false).await?;
    let info = cat
        .models
        .iter()
        .find(|m| m.id == model)
        .ok_or_else(|| format!("{model} is not available for this account."))?;
    let effort = effort
        .filter(|e| info.efforts.iter().any(|x| &x.id == e))
        .unwrap_or_else(|| info.default_effort.clone());
    let active = {
        let inner = state.inner.lock().await;
        inner.vault.active_id.as_deref() == Some(cat.account_id.as_str())
    };
    let wrote = if apply_to_codex && active {
        write_codex_model(&state, &model, &effort)?;
        true
    } else {
        false
    };
    {
        let mut inner = state.inner.lock().await;
        inner.vault.settings.model = Some(model.clone());
        inner.vault.settings.model_effort = Some(effort.clone());
        add_activity(
            &mut inner,
            "info",
            &format!("Model set to {}", info.name),
            if wrote {
                "Codex app config updated."
            } else {
                "Saved as the Relay default."
            },
        );
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

/// Pick a model for one task attempt. If the account does not offer the
/// requested model, use the first model that account can use.
pub async fn resolve_job_model(
    state: &AppState,
    account_id: &str,
    requested: Option<&str>,
    requested_effort: Option<&str>,
) -> (String, String, Option<String>) {
    let (settings_model, settings_effort) = {
        let inner = state.inner.lock().await;
        (
            inner.vault.settings.model.clone(),
            inner.vault.settings.model_effort.clone(),
        )
    };
    let user = std::fs::read_to_string(codex_home().join("config.toml")).unwrap_or_default();
    let user: toml::Value = user.parse().unwrap_or(toml::Value::Table(Default::default()));
    let user_model = user.get("model").and_then(|v| v.as_str()).map(str::to_string);
    let user_effort = user
        .get("model_reasoning_effort")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let wanted = requested
        .map(str::to_string)
        .or(settings_model)
        .or(user_model)
        .unwrap_or_else(|| "gpt-6-luna".to_string());
    let wanted_effort = requested_effort
        .map(str::to_string)
        .or(settings_effort)
        .or(user_effort)
        .unwrap_or_else(|| "medium".to_string());
    match models_for_account(state, Some(account_id), false).await {
        Ok(cat) => {
            if let Some(m) = cat.models.iter().find(|m| m.id == wanted) {
                let effort = if m.efforts.iter().any(|x| x.id == wanted_effort) {
                    wanted_effort
                } else {
                    m.default_effort.clone()
                };
                (m.id.clone(), effort, None)
            } else if let Some(m) = cat.models.first() {
                (
                    m.id.clone(),
                    m.default_effort.clone(),
                    Some(format!(
                        "{} is not available on this account. Relay will use {}.",
                        wanted, m.name
                    )),
                )
            } else {
                (
                    wanted,
                    wanted_effort,
                    Some("This account lists no models. Relay will try your saved model.".to_string()),
                )
            }
        }
        Err(e) => (
            wanted,
            wanted_effort,
            Some(format!(
                "Could not check the model list: {e}. Relay will try your saved model."
            )),
        ),
    }
}

fn auth_json(auth: &AuthFile) -> Result<String, String> {
    let text = auth.to_json()?;
    Ok(text)
}

fn store_auth(acc: &mut StoredAccount, auth: &AuthFile) -> Result<(), String> {
    let text = auth_json(auth)?;
    acc.auth_enc = crypto::encrypt_text(&text)?;
    if acc.email.is_none() {
        acc.email = auth.email();
    }
    if acc.chatgpt_account_id.is_none() {
        acc.chatgpt_account_id = auth.chatgpt_account_id();
    }
    if acc.plan.is_none() {
        acc.plan = auth.plan_hint();
    }
    Ok(())
}

/* ------------------------------ login storage ----------------------------- */

pub struct AuthRegistration {
    pub id: String,
    pub created: bool,
    pub email: String,
}

pub async fn register_auth(
    state: &AppState,
    auth: AuthFile,
    make_active: bool,
    login_label: Option<String>,
) -> Result<AuthRegistration, String> {
    if !auth.is_chatgpt() {
        return Err(
            "This is not a ChatGPT login. Use your ChatGPT account (email or Google), not an API key."
                .to_string(),
        );
    }
    let email = auth
        .email()
        .or_else(|| auth.name())
        .unwrap_or_else(|| "ChatGPT account".to_string());
    // Import and login stay read-only: never rotate the refresh token here.
    // The poll loop refreshes idle accounts and the active one only when Codex is closed.
    let current = auth;
    let usage = fetch_usage(&state.http, &current).await.ok();
    let account_id = current.chatgpt_account_id();
    let plan = usage
        .as_ref()
        .map(|u| u.plan.clone())
        .or_else(|| current.plan_hint());
    let email = usage
        .as_ref()
        .and_then(|u| u.email.clone())
        .unwrap_or(email);

    let mut inner = state.inner.lock().await;
    let existing = inner.vault.accounts.iter().position(|a| {
        let same_account = match (&account_id, &a.chatgpt_account_id) {
            (Some(x), Some(y)) => x == y,
            _ => false,
        };
        let same_email = a
            .email
            .as_deref()
            .map(|e| e.eq_ignore_ascii_case(&email))
            .unwrap_or(false);
        same_account || same_email
    });
    let was_empty = inner.vault.accounts.is_empty();
    let id;
    let created;
    if let Some(idx) = existing {
        let acc = &mut inner.vault.accounts[idx];
        store_auth(acc, &current)?;
        acc.needs_login = false;
        acc.auth_error = None;
        if let Some(u) = &usage {
            acc.usage = Some(u.clone());
            acc.plan = Some(u.plan.clone());
        }
        acc.email = Some(email.clone());
        id = acc.id.clone();
        created = false;
    } else {
        let label = login_label
            .filter(|s| !s.trim().is_empty())
            .or_else(|| current.name())
            .or_else(|| {
                email
                    .split('@')
                    .next()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| "Account".to_string());
        let acc = StoredAccount {
            id: uuid::Uuid::new_v4().to_string(),
            label,
            email: Some(email.clone()),
            plan,
            chatgpt_account_id: account_id,
            added_at: now_secs(),
            last_used_at: None,
            auth_enc: crypto::encrypt_text(&auth_json(&current)?)?,
            usage,
            needs_login: false,
            auth_error: None,
        };
        id = acc.id.clone();
        inner.vault.accounts.push(acc);
        created = true;
    }
    if make_active && (was_empty || inner.vault.active_id.is_none()) {
        inner.vault.active_id = Some(id.clone());
    }
    add_activity(
        &mut inner,
        "login",
        if created {
            "Account added"
        } else {
            "Account sign-in refreshed"
        },
        &email,
    );
    persist_locked(state, &inner);
    Ok(AuthRegistration {
        id,
        created,
        email,
    })
}

/* -------------------------------- usage poll ------------------------------- */

struct FetchInput {
    id: String,
    auth_json: String,
    active: bool,
    codex_running: bool,
    old_refresh: String,
}

struct FetchResult {
    id: String,
    usage: Result<Usage, String>,
    needs_login: bool,
    new_auth: Option<AuthFile>,
    old_refresh: String,
}

async fn fetch_one(client: reqwest::Client, input: FetchInput) -> FetchResult {
    let mut auth = match AuthFile::parse(&input.auth_json) {
        Ok(a) => a,
        Err(e) => {
            return FetchResult {
                id: input.id,
                usage: Err(e),
                needs_login: true,
                new_auth: None,
                old_refresh: input.old_refresh,
            }
        }
    };
    let mut changed = false;
    let exp = auth.access_exp();
    if exp > 0 && exp < now_secs() + 180 {
        if input.active && input.codex_running {
            return FetchResult {
                id: input.id,
                usage: Err("Waiting for Codex to refresh this sign-in.".to_string()),
                needs_login: false,
                new_auth: None,
                old_refresh: input.old_refresh,
            };
        }
        match refresh_auth_token(&client, &auth).await {
            Ok(a) => {
                auth = a;
                changed = true;
            }
            Err(e) => {
                return FetchResult {
                    id: input.id,
                    usage: Err(e),
                    needs_login: true,
                    new_auth: None,
                    old_refresh: input.old_refresh,
                }
            }
        }
    }
    match fetch_usage(&client, &auth).await {
        Ok(u) => FetchResult {
            id: input.id,
            usage: Ok(u),
            needs_login: false,
            new_auth: changed.then_some(auth),
            old_refresh: input.old_refresh,
        },
        Err(UsageError::Unauthorized) => {
            if input.active && input.codex_running {
                return FetchResult {
                    id: input.id,
                    usage: Err("Waiting for Codex to refresh this sign-in.".to_string()),
                    needs_login: false,
                    new_auth: changed.then_some(auth),
                    old_refresh: input.old_refresh,
                };
            }
            if changed {
                return FetchResult {
                    id: input.id,
                    usage: Err("Sign in again. The saved login is no longer valid.".to_string()),
                    needs_login: true,
                    new_auth: Some(auth),
                    old_refresh: input.old_refresh,
                };
            }
            match refresh_auth_token(&client, &auth).await {
                Ok(a) => {
                    auth = a;
                    match fetch_usage(&client, &auth).await {
                        Ok(u) => FetchResult {
                            id: input.id,
                            usage: Ok(u),
                            needs_login: false,
                            new_auth: Some(auth),
                            old_refresh: input.old_refresh,
                        },
                        Err(_) => FetchResult {
                            id: input.id,
                            usage: Err(
                                "Sign in again. The saved login is no longer valid.".to_string()
                            ),
                            needs_login: true,
                            new_auth: Some(auth),
                            old_refresh: input.old_refresh,
                        },
                    }
                }
                Err(e) => FetchResult {
                    id: input.id,
                    usage: Err(e),
                    needs_login: true,
                    new_auth: None,
                    old_refresh: input.old_refresh,
                },
            }
        }
        Err(UsageError::Message(e)) => FetchResult {
            id: input.id,
            usage: Err(e),
            needs_login: false,
            new_auth: changed.then_some(auth),
            old_refresh: input.old_refresh,
        },
    }
}

struct BusyGuard<'a>(&'a AtomicBool);
impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

pub async fn refresh_usage(app: &AppHandle, state: &AppState, manual: bool) {
    if state
        .refresh_busy
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    let _guard = BusyGuard(&state.refresh_busy);

    let (inputs, running) = {
        let mut inner = state.inner.lock().await;
        sync_active_from_codex(&mut inner);
        let running = codex_is_running();
        inner.runtime.codex_running = running;
        let active = inner.vault.active_id.clone();
        let job_account = inner
            .runtime
            .runner_job
            .as_ref()
            .and_then(|jid| inner.vault.jobs.iter().find(|j| &j.id == jid))
            .and_then(|j| j.account_id.clone());
        let mut inputs = Vec::new();
        for a in inner.vault.accounts.iter() {
            if Some(&a.id) == job_account.as_ref() {
                // The running task owns this login; do not refresh its token here.
                continue;
            }
            let auth_json = match crypto::decrypt_text(&a.auth_enc) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let old_refresh = AuthFile::parse(&auth_json)
                .ok()
                .and_then(|x| x.refresh_token().map(str::to_string))
                .unwrap_or_default();
            inputs.push(FetchInput {
                id: a.id.clone(),
                auth_json,
                active: Some(&a.id) == active.as_ref(),
                codex_running: running,
                old_refresh,
            });
        }
        (inputs, running)
    };

    let mut set = tokio::task::JoinSet::new();
    for input in inputs {
        let client = state.http.clone();
        set.spawn(async move { fetch_one(client, input).await });
    }
    let mut results = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(r) = res {
            results.push(r);
        }
    }

    let mut active_writes: Vec<(String, String, String)> = Vec::new();
    {
        let mut inner = state.inner.lock().await;
        for r in results {
            let mut refreshed_text = None;
            if let Some(new_auth) = &r.new_auth {
                if let Ok(text) = auth_json(new_auth) {
                    if let Ok(enc) = crypto::encrypt_text(&text) {
                        refreshed_text = Some((text, enc));
                    }
                }
            }
            let id = r.id.clone();
            let is_active = inner.vault.active_id.as_deref() == Some(id.as_str());
            if let Some(a) = inner.vault.accounts.iter_mut().find(|a| a.id == id) {
                if let Some((text, enc)) = &refreshed_text {
                    a.auth_enc = enc.clone();
                    if a.email.is_none() {
                        a.email = r
                            .new_auth
                            .as_ref()
                            .and_then(|x| x.email());
                    }
                    if is_active {
                        active_writes.push((id.clone(), r.old_refresh.clone(), text.clone()));
                    }
                }
                match &r.usage {
                    Ok(u) => {
                        a.usage = Some(u.clone());
                        a.plan = Some(u.plan.clone());
                        if a.email.is_none() {
                            a.email = u.email.clone();
                        }
                        a.auth_error = None;
                        a.needs_login = false;
                    }
                    Err(e) => {
                        a.auth_error = Some(e.clone());
                        if r.needs_login {
                            a.needs_login = true;
                        }
                    }
                }
            }
            let clear_limit = inner
                .vault
                .accounts
                .iter()
                .find(|a| a.id == id)
                .and_then(|a| a.usage.as_ref())
                .map(|u| !u.is_blocked_at(now_secs()))
                .unwrap_or(false);
            if clear_limit {
                inner.runtime.limited.remove(&id);
            }
        }
        inner.runtime.last_check = now_secs();
        inner.runtime.codex_running = running;
        persist_locked(state, &inner);
    }

    // Keep the live Codex login in step with a token refresh we did.
    if let Ok(_sw) = state.switch_lock.try_lock() {
        for (id, old_refresh, text) in active_writes {
            let active = {
                let inner = state.inner.lock().await;
                inner.vault.active_id.as_deref() == Some(id.as_str())
            };
            if !active {
                continue;
            }
            let current = std::fs::read_to_string(codex_auth_path())
                .ok()
                .and_then(|t| AuthFile::parse(&t).ok())
                .and_then(|a| a.refresh_token().map(str::to_string))
                .unwrap_or_default();
            if current == old_refresh && !old_refresh.is_empty() {
                let _ = write_codex_auth(state, &text);
            }
        }
    }

    if manual {
        emit(app).await;
    }
}

/* --------------------------------- switch --------------------------------- */

pub async fn do_switch(
    app: &AppHandle,
    state: &AppState,
    target_id: &str,
    reason: &str,
) -> Result<(), String> {
    let _switch = state.switch_lock.lock().await;

    let (target_text, target_email) = {
        let mut inner = state.inner.lock().await;
        sync_active_from_codex(&mut inner);
        if inner.vault.active_id.as_deref() == Some(target_id) {
            return Ok(());
        }
        let acc = inner
            .vault
            .accounts
            .iter()
            .find(|a| a.id == target_id)
            .ok_or_else(|| "That account is not in Relay any more.".to_string())?;
        let text = crypto::decrypt_text(&acc.auth_enc)
            .map_err(|e| format!("Could not read that saved login: {e}"))?;
        AuthFile::parse(&text)?;
        (text, acc.display_email())
    };

    let was_running = codex_is_running();
    if was_running {
        let closed = tokio::task::spawn_blocking(close_codex)
            .await
            .map_err(|e| e.to_string())?;
        if let Err(e) = closed {
            return Err(e);
        }
    }

    if let Err(e) = write_codex_auth(state, &target_text) {
        if was_running {
            let _ = tokio::task::spawn_blocking(launch_codex).await;
        }
        return Err(e);
    }

    {
        let mut inner = state.inner.lock().await;
        inner.vault.active_id = Some(target_id.to_string());
        if let Some(a) = inner
            .vault
            .accounts
            .iter_mut()
            .find(|a| a.id == target_id)
        {
            a.last_used_at = Some(now_secs());
            a.needs_login = false;
            a.auth_error = None;
        }
        inner.runtime.pending_return = false;
        inner.runtime.pending_switch = None;
        inner.runtime.last_switch = now_secs();
        inner.runtime.preferred_was_blocked = false;
        add_activity(
            &mut inner,
            "switch",
            &format!("Now using {target_email}"),
            reason,
        );
        persist_locked(state, &inner);
    }

    if was_running {
        let launched = tokio::task::spawn_blocking(launch_codex)
            .await
            .map_err(|e| e.to_string())?;
        if let Err(e) = launched {
            let mut inner = state.inner.lock().await;
            add_activity(
                &mut inner,
                "error",
                "Codex did not reopen",
                &e,
            );
            persist_locked(state, &inner);
        }
    }

    {
        let mut inner = state.inner.lock().await;
        inner.runtime.codex_running = codex_is_running();
    }

    if let Ok(inner) = state.inner.try_lock() {
        if inner.vault.settings.notifications {
            let _ = app
                .notification()
                .builder()
                .title("Codex Relay")
                .body(format!("Codex is now using {target_email}."))
                .show();
        }
    }

    emit(app).await;
    Ok(())
}

/* ------------------------------- auto switch ------------------------------ */

pub async fn evaluate_auto(app: &AppHandle, state: &AppState) {
    let (settings, active_id, preferred_id, active_acc, preferred_acc, running, limited) = {
        let inner = state.inner.lock().await;
        let settings = inner.vault.settings.clone();
        (
            settings,
            inner.vault.active_id.clone(),
            inner.vault.accounts.first().map(|a| a.id.clone()),
            inner
                .vault
                .active_id
                .as_ref()
                .and_then(|id| inner.vault.accounts.iter().find(|a| &a.id == id))
                .cloned(),
            inner.vault.accounts.first().cloned(),
            inner.runtime.codex_running,
            inner.runtime.limited.clone(),
        )
    };
    if settings.paused || !settings.auto_switch {
        return;
    }
    let Some(active_id) = active_id else { return };
    let Some(active) = active_acc else { return };
    let now = now_secs();
    {
        let inner = state.inner.lock().await;
        if now < inner.runtime.auto_snooze_until {
            return;
        }
    }
    let since_switch = {
        let inner = state.inner.lock().await;
        now - inner.runtime.last_switch
    };
    if since_switch < 20 {
        return;
    }
    let blocked = !is_usable(&active, &limited, now);
    // Drop a queued action when the situation changed.
    {
        let mut inner = state.inner.lock().await;
        let pending = inner.runtime.pending_switch.clone();
        if let Some(p) = pending {
            let target_ok = inner
                .vault
                .accounts
                .iter()
                .find(|a| a.id == p.account_id)
                .map(|a| is_usable(a, &inner.runtime.limited, now))
                .unwrap_or(false);
            if !blocked || !target_ok {
                inner.runtime.pending_switch = None;
            }
        }
        let active_is_preferred = Some(&active.id) == preferred_id.as_ref();
        if inner.runtime.pending_return && active_is_preferred {
            inner.runtime.pending_return = false;
        }
        let pref_blocked_now = preferred_id
            .as_ref()
            .and_then(|pid| inner.vault.accounts.iter().find(|a| &a.id == pid))
            .map(|p| !is_usable(p, &inner.runtime.limited, now))
            .unwrap_or(false);
        if pref_blocked_now {
            inner.runtime.preferred_was_blocked = true;
        }
    }

    if blocked {
        if Some(&active.id) == preferred_id.as_ref() {
            let mut inner = state.inner.lock().await;
            inner.runtime.preferred_was_blocked = true;
        }
        let target = {
            let inner = state.inner.lock().await;
            pick_best(
                &inner.vault.accounts,
                Some(&active_id),
                preferred_id.as_deref(),
                &inner.runtime.limited,
                now,
            )
        };
        match target {
            Some(target_id) => {
                let email = {
                    let inner = state.inner.lock().await;
                    inner
                        .vault
                        .accounts
                        .iter()
                        .find(|a| a.id == target_id)
                        .map(|a| a.display_email())
                };
                if running && !settings.auto_restart_codex {
                    let mut inner = state.inner.lock().await;
                    inner.runtime.pending_switch = Some(PendingSwitch {
                        account_id: target_id,
                        email,
                        reason: "Limit reached".to_string(),
                    });
                    persist_locked(state, &inner);
                    emit(app).await;
                    return;
                }
                let reason = format!("{} reached its limit", active.display_email());
                if let Err(e) = do_switch(app, state, &target_id, &reason).await {
                    let mut inner = state.inner.lock().await;
                    add_activity(&mut inner, "error", "Automatic switch failed", &e);
                    persist_locked(state, &inner);
                    emit(app).await;
                }
            }
            None => {
                let should_notify = {
                    let mut inner = state.inner.lock().await;
                    let due = now - inner.runtime.last_all_blocked_notice > 1800;
                    if due {
                        inner.runtime.last_all_blocked_notice = now;
                        add_activity(
                            &mut inner,
                            "limit",
                            "All accounts are at their limit",
                            "Relay will switch when one resets.",
                        );
                        persist_locked(state, &inner);
                    }
                    due
                };
                if should_notify && settings.notifications {
                    let _ = app
                        .notification()
                        .builder()
                        .title("Codex Relay")
                        .body("All accounts are at their limit. Codex will resume when one resets.")
                        .show();
                }
                emit(app).await;
            }
        }
        return;
    }

    // Preferred account came back after being limited.
    if settings.return_to_preferred
        && Some(&active.id) != preferred_id.as_ref()
        && blocked == false
    {
        if let Some(p) = preferred_acc {
            let pref_blocked = !is_usable(&p, &limited, now);
            let was_blocked = {
                let inner = state.inner.lock().await;
                inner.runtime.preferred_was_blocked
            };
            if !pref_blocked && was_blocked {
                if running {
                    let mut inner = state.inner.lock().await;
                    inner.runtime.pending_return = true;
                    inner.runtime.pending_switch = None;
                    persist_locked(state, &inner);
                    emit(app).await;
                } else {
                    let _ = do_switch(app, state, &p.id, "Preferred account is free again").await;
                }
            }
        }
    }
}

/* --------------------------------- polling -------------------------------- */

pub fn spawn_poller(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(700)).await;
        loop {
            let state = app.state::<AppState>();
            if state.quit.load(Ordering::SeqCst) {
                break;
            }
            refresh_usage(&app, &state, false).await;
            evaluate_auto(&app, &state).await;
            emit(&app).await;

            let (poll, hot) = {
                let inner = state.inner.lock().await;
                let mut hot = inner.runtime.pending_return
                    || inner.runtime.pending_switch.is_some();
                if let Some(a) = inner
                    .vault
                    .active_id
                    .as_ref()
                    .and_then(|id| inner.vault.accounts.iter().find(|a| &a.id == id))
                {
                    if a.usage.as_ref().map(|u| u.pct() >= 80.0).unwrap_or(false) {
                        hot = true;
                    }
                }
                (inner.vault.settings.poll_seconds.clamp(10, 600), hot)
            };
            let secs = if hot { poll.min(15).max(10) } else { poll };
            tokio::time::sleep(Duration::from_secs(secs)).await;
        }
    });
}

/* ---------------------------------- tray ---------------------------------- */

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn build_tray_menu(app: &AppHandle, snap: &Snapshot) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    let mut keep: Vec<tauri::menu::MenuItem<tauri::Wry>> = Vec::new();
    let head_label = match snap
        .accounts
        .iter()
        .find(|a| Some(&a.id) == snap.active_id.as_ref())
    {
        Some(a) => format!("Using {}", a.email.clone().unwrap_or_else(|| a.label.clone())),
        None => "No managed account".to_string(),
    };
    keep.push(
        MenuItemBuilder::with_id("head", head_label)
            .enabled(false)
            .build(app)?,
    );

    let mut account_items: Vec<tauri::menu::MenuItem<tauri::Wry>> = Vec::new();
    for a in snap.accounts.iter().take(9) {
        let pct = a.usage.as_ref().map(|u| u.pct().round() as i64).unwrap_or(-1);
        let label = if pct >= 0 {
            format!(
                "{}{}  ·  {}%",
                if Some(&a.id) == snap.active_id.as_ref() { "✓ " } else { "" },
                a.email.clone().unwrap_or_else(|| a.label.clone()),
                pct
            )
        } else {
            format!(
                "{}{}",
                if Some(&a.id) == snap.active_id.as_ref() { "✓ " } else { "" },
                a.email.clone().unwrap_or_else(|| a.label.clone())
            )
        };
        account_items.push(
            MenuItemBuilder::with_id(format!("acct:{}", a.id), label).build(app)?,
        );
    }
    let mut sub = SubmenuBuilder::new(app, "Use account");
    for it in &account_items {
        sub = sub.item(it);
    }
    let sub = sub.build()?;

    keep.push(
        MenuItemBuilder::with_id(
            "toggle",
            if snap.paused {
                "Resume auto-switch"
            } else {
                "Pause auto-switch"
            },
        )
        .build(app)?,
    );
    keep.push(MenuItemBuilder::with_id("refresh", "Check usage now").build(app)?);
    keep.push(MenuItemBuilder::with_id("open", "Open dashboard").build(app)?);
    keep.push(MenuItemBuilder::with_id("codex", "Open Codex").build(app)?);
    keep.push(MenuItemBuilder::with_id("quit", "Quit Codex Relay").build(app)?);

    let mut menu = MenuBuilder::new(app);
    menu = menu.item(&keep[0]).separator().item(&sub).separator();
    menu = menu.item(&keep[1]).item(&keep[2]).separator();
    menu = menu.item(&keep[3]).item(&keep[4]).separator();
    menu = menu.item(&keep[5]);
    menu.build()
}

pub fn update_tray(app: &AppHandle, snap: &Snapshot) {
    let Some(tray) = app.tray_by_id("main") else {
        return;
    };
    if let Ok(menu) = build_tray_menu(app, snap) {
        let _ = tray.set_menu(Some(menu));
    }
    let tip = match snap
        .accounts
        .iter()
        .find(|a| Some(&a.id) == snap.active_id.as_ref())
    {
        Some(a) => format!(
            "Codex Relay · {} · {}%",
            a.email.clone().unwrap_or_else(|| a.label.clone()),
            a.usage.as_ref().map(|u| u.pct().round() as i64).unwrap_or(0)
        ),
        None => "Codex Relay".to_string(),
    };
    let _ = tray.set_tooltip(Some(tip));
}

pub fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let menu = build_tray_menu(app.handle(), &Snapshot {
        accounts: vec![],
        active_id: None,
        preferred_id: None,
        next_id: None,
        codex_running: false,
        codex_email: None,
        unmanaged_login: false,
        paused: false,
        pending_return: false,
        pending_switch: None,
        all_blocked: false,
        settings: Settings::default(),
        activities: vec![],
        jobs: vec![],
        login: None,
        version: env!("CARGO_PKG_VERSION").to_string(),
        codex_cli: None,
        data_dir: String::new(),
        last_check_at: 0,
        running_job_id: None,
    })?;
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::AssetNotFound("app icon".into()))?;
    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("Codex Relay")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref().to_string();
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = app.state::<AppState>();
                if id == "quit" {
                    state.quit.store(true, Ordering::SeqCst);
                    app.exit(0);
                } else if id == "open" {
                    show_main(&app);
                } else if id == "codex" {
                    let _ = tauri::async_runtime::spawn_blocking(launch_codex).await;
                    let _ = refresh_usage(&app, &state, true).await;
                } else if id == "refresh" {
                    refresh_usage(&app, &state, true).await;
                    evaluate_auto(&app, &state).await;
                } else if id == "toggle" {
                    {
                        let mut inner = state.inner.lock().await;
                        inner.vault.settings.paused = !inner.vault.settings.paused;
                        persist_locked(&state, &inner);
                    }
                    emit(&app).await;
                } else if let Some(target) = id.strip_prefix("acct:") {
                    let _ = do_switch(&app, &state, target, "Chosen from the tray").await;
                }
            });
        })
        .on_tray_icon_event(|tray, event| {
            if let tauri::tray::TrayIconEvent::Click {
                button: tauri::tray::MouseButton::Left,
                button_state: tauri::tray::MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/* -------------------------------- snapshot -------------------------------- */

pub fn snapshot(inner: &Inner, state: &AppState) -> Snapshot {
    let now = now_secs();
    let active_id = inner.vault.active_id.clone();
    let preferred_id = inner.vault.accounts.first().map(|a| a.id.clone());
    let limited = &inner.runtime.limited;
    let next_id = pick_best(
        &inner.vault.accounts,
        active_id.as_deref(),
        preferred_id.as_deref(),
        limited,
        now,
    );
    let any_usable = inner
        .vault
        .accounts
        .iter()
        .any(|a| is_usable(a, limited, now));
    let accounts: Vec<AccountView> = inner
        .vault
        .accounts
        .iter()
        .enumerate()
        .map(|(i, a)| AccountView {
            id: a.id.clone(),
            label: a.label.clone(),
            email: a.email.clone(),
            plan: a
                .usage
                .as_ref()
                .map(|u| u.plan.clone())
                .or_else(|| a.plan.clone()),
            added_at: a.added_at,
            last_used_at: a.last_used_at,
            usage: a.usage.clone(),
            needs_login: a.needs_login,
            auth_error: a.auth_error.clone(),
            is_active: Some(&a.id) == active_id.as_ref(),
            is_preferred: i == 0,
            position: i,
        })
        .collect();
    let mut jobs: Vec<JobSummary> = inner.vault.jobs.iter().map(JobSummary::from_job).collect();
    jobs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Snapshot {
        accounts,
        active_id,
        preferred_id,
        next_id,
        codex_running: inner.runtime.codex_running,
        codex_email: inner.runtime.codex_email.clone(),
        unmanaged_login: inner.runtime.unmanaged_login,
        paused: inner.vault.settings.paused,
        pending_return: inner.runtime.pending_return,
        pending_switch: inner.runtime.pending_switch.clone(),
        all_blocked: !inner.vault.accounts.is_empty() && !any_usable,
        settings: inner.vault.settings.clone(),
        activities: inner.vault.activities.clone(),
        jobs,
        login: inner.runtime.login.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        codex_cli: inner.runtime.codex_cli.clone(),
        data_dir: state.dir.to_string_lossy().to_string(),
        last_check_at: inner.runtime.last_check,
        running_job_id: inner.runtime.runner_job.clone(),
    }
}

pub async fn emit(app: &AppHandle) {
    let state = app.state::<AppState>();
    let snap = {
        let inner = state.inner.lock().await;
        snapshot(&inner, &state)
    };
    let _ = app.emit("state://changed", snap.clone());
    update_tray(app, &snap);
}

/* -------------------------------- commands -------------------------------- */

pub fn init_state(_app: AppHandle) -> anyhow::Result<AppState> {
    let dir = app_dir();
    std::fs::create_dir_all(&dir)?;
    std::fs::create_dir_all(dir.join("backups"))?;
    std::fs::create_dir_all(dir.join("jobs"))?;
    let mut vault = load_vault(&dir);
    // Remove any plaintext login left behind by an interrupted sign-in or task.
    if let Ok(rd) = std::fs::read_dir(dir.join("jobs")) {
        for entry in rd.flatten() {
            let _ = std::fs::remove_file(entry.path().join("home").join("auth.json"));
        }
    }
    if let Ok(rd) = std::fs::read_dir(dir.join("logins")) {
        for entry in rd.flatten() {
            let _ = std::fs::remove_file(entry.path().join("auth.json"));
        }
    }
    for job in &mut vault.jobs {
        if job.status == "running" || job.status == "waiting" || job.status == "queued" {
            job.status = "failed".to_string();
            job.error = Some("Relay was closed while this task was running.".to_string());
            job.updated_at = now_secs();
        }
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(35))
        .user_agent("CodexRelay/0.1")
        .build()?;
    let mut inner = Inner {
        vault,
        runtime: Runtime {
            started_at: now_secs(),
            ..Default::default()
        },
    };
    if let Some(cli) = find_codex_cli(inner.vault.settings.codex_path.as_deref()) {
        inner.runtime.codex_cli = Some(cli.to_string_lossy().to_string());
    }
    sync_active_from_codex(&mut inner);
    inner.runtime.codex_running = codex_is_running();
    write_vault_file(&dir, &inner.vault);
    let state = AppState {
        dir,
        http: client,
        inner: tokio::sync::Mutex::new(inner),
        switch_lock: tokio::sync::Mutex::new(()),
        quit: AtomicBool::new(false),
        login_cancel: AtomicBool::new(false),
        runner_cancel: AtomicBool::new(false),
        refresh_busy: AtomicBool::new(false),
        runner_pid: AtomicU32::new(0),
    };
    Ok(state)
}

pub async fn build_snapshot(app: &AppHandle) -> Snapshot {
    let state = app.state::<AppState>();
    let inner = state.inner.lock().await;
    snapshot(&inner, &state)
}

#[tauri::command]
pub async fn     get_snapshot(_app: AppHandle, state: State<'_, AppState>) -> Result<Snapshot, String> {
    let mut inner = state.inner.lock().await;
    sync_active_from_codex(&mut inner);
    inner.runtime.codex_running = codex_is_running();
    let snap = snapshot(&inner, &state);
    Ok(snap)
}

#[tauri::command]
pub async fn refresh_now(app: AppHandle, state: State<'_, AppState>) -> Result<Snapshot, String> {
    refresh_usage(&app, &state, false).await;
    evaluate_auto(&app, &state).await;
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn import_current_account(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snapshot, String> {
    let path = codex_auth_path();
    let text = std::fs::read_to_string(&path).map_err(|_| {
        "Codex is not signed in. Open Codex, sign in, then try again.".to_string()
    })?;
    let auth = AuthFile::parse(&text)?;
    if !auth.is_chatgpt() {
        return Err("The current Codex login is not a ChatGPT account.".to_string());
    }
    let reg = register_auth(&state, auth, true, None).await?;
    {
        let mut inner = state.inner.lock().await;
        if inner.vault.active_id.as_deref() == Some(reg.id.as_str()) {
            inner.runtime.unmanaged_login = false;
        }
        add_activity(
            &mut inner,
            "login",
            if reg.created {
                "Current Codex account imported"
            } else {
                "Current Codex account refreshed"
            },
            &reg.email,
        );
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

fn read_tail(path: &Path, limit: usize) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let cleaned: String = text
        .chars()
        .filter(|c| *c != '\u{1b}')
        .collect();
    let start = cleaned.len().saturating_sub(limit);
    cleaned[start..].trim().to_string()
}

fn find_auth_url(text: &str) -> Option<String> {
    let idx = text.find("https://auth.openai.com")?;
    let tail = &text[idx..];
    let end = tail
        .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '<' || c == '>')
        .unwrap_or(tail.len());
    Some(tail[..end].to_string())
}

pub fn kill_pid(pid: u32) {
    if pid == 0 {
        return;
    }
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

async fn set_login(app: &AppHandle, state: &AppState, active: bool, url: Option<String>, message: &str) {
    let ui = {
        let mut inner = state.inner.lock().await;
        let started = inner
            .runtime
            .login
            .as_ref()
            .map(|l| l.started_at)
            .unwrap_or_else(now_secs);
        if !active {
            inner.runtime.login = None;
        } else {
            inner.runtime.login = Some(LoginUi {
                active: true,
                url,
                message: message.to_string(),
                started_at: started,
            });
        }
        inner.runtime.login.clone()
    };
    if let Some(ui) = ui {
        let _ = app.emit("login://status", ui);
    } else {
        let _ = app.emit("login://status", LoginUi {
            active: false,
            url: None,
            message: message.to_string(),
            started_at: 0,
        });
    }
    emit(app).await;
}

#[tauri::command]
pub async fn add_account(app: AppHandle, state: State<'_, AppState>) -> Result<Snapshot, String> {
    let already = {
        let inner = state.inner.lock().await;
        inner.runtime.login.is_some()
    };
    if already {
        return Err("A sign-in is already open. Finish or cancel it first.".to_string());
    }
    let cli = cli_path(&state).ok_or_else(|| {
        "Codex was not found. Install the Codex app, then try again.".to_string()
    })?;
    let id = uuid::Uuid::new_v4().to_string();
    let home = state.dir.join("logins").join(&id);
    std::fs::create_dir_all(&home).map_err(|e| format!("Could not create the sign-in folder: {e}"))?;
    let out_path = home.join("login.out");
    let err_path = home.join("login.err");
    let out = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
    let err = std::fs::File::create(&err_path).map_err(|e| e.to_string())?;
    state.login_cancel.store(false, Ordering::SeqCst);
    let mut child = codex_command(&cli)
        .arg("login")
        .env("CODEX_HOME", &home)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Could not start the Codex sign-in: {e}"))?;
    let pid = child.id();
    {
        let mut inner = state.inner.lock().await;
        inner.runtime.login_pid = pid;
        inner.runtime.login = Some(LoginUi {
            active: true,
            url: None,
            message: "Opening your browser…".to_string(),
            started_at: now_secs(),
        });
    }
    set_login(&app, &state, true, None, "Opening your browser to the ChatGPT sign-in page…").await;

    let deadline = Instant::now() + Duration::from_secs(360);
    let mut last_url: Option<String> = None;
    let mut tick = 0u32;
    let mut auth_path = home.join("auth.json");
    let result: Result<String, String> = loop {
        if state.login_cancel.load(Ordering::SeqCst) {
            kill_pid(pid);
            let _ = child.wait();
            break Err("Sign-in cancelled.".to_string());
        }
        if Instant::now() > deadline {
            kill_pid(pid);
            let _ = child.wait();
            break Err("The sign-in timed out. Try again.".to_string());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        tick += 1;

        if tick % 2 == 0 {
            let logs = format!(
                "{}\n{}",
                std::fs::read_to_string(&out_path).unwrap_or_default(),
                std::fs::read_to_string(&err_path).unwrap_or_default()
            );
            if let Some(url) = find_auth_url(&logs) {
                if last_url.as_deref() != Some(url.as_str()) {
                    last_url = Some(url.clone());
                    set_login(
                        &app,
                        &state,
                        true,
                        Some(url.clone()),
                        "Waiting for you to finish sign-in in the browser…",
                    )
                    .await;
                }
            } else if tick > 4 {
                let ui = {
                    let inner = state.inner.lock().await;
                    inner.runtime.login.clone()
                };
                if let Some(ui) = ui {
                    if ui.message.starts_with("Opening") {
                        set_login(
                            &app,
                            &state,
                            true,
                            None,
                            "Waiting for you to finish sign-in in the browser…",
                        )
                        .await;
                    }
                }
            }
        }

        if auth_path.is_file() {
            tokio::time::sleep(Duration::from_millis(400)).await;
            if let Ok(text) = std::fs::read_to_string(&auth_path) {
                if let Ok(auth) = AuthFile::parse(&text) {
                    if auth.is_chatgpt() {
                        break Ok(text);
                    }
                }
            }
        }

        match child.try_wait() {
            Ok(Some(_status)) => {
                if auth_path.is_file() {
                    tokio::time::sleep(Duration::from_millis(300)).await;
                    if let Ok(text) = std::fs::read_to_string(&auth_path) {
                        if let Ok(auth) = AuthFile::parse(&text) {
                            if auth.is_chatgpt() {
                                break Ok(text);
                            }
                        }
                    }
                }
                let tail = read_tail(&err_path, 900);
                let tail = if tail.is_empty() {
                    read_tail(&out_path, 900)
                } else {
                    tail
                };
                break Err(if tail.is_empty() {
                    "Codex closed the sign-in before it finished. Try again.".to_string()
                } else {
                    format!("Codex could not finish the sign-in:\n{tail}")
                });
            }
            Ok(None) => {}
            Err(e) => break Err(e.to_string()),
        }
    };

    kill_pid(pid);
    let _ = child.wait();
    {
        let mut inner = state.inner.lock().await;
        inner.runtime.login_pid = 0;
    }

    match result {
        Ok(text) => {
            set_login(&app, &state, true, last_url.clone(), "Reading your account…").await;
            let auth = AuthFile::parse(&text)?;
            let reg = match register_auth(&state, auth, false, None).await {
                Ok(r) => r,
                Err(e) => {
                    set_login(&app, &state, false, None, &e).await;
                    let _ = std::fs::remove_dir_all(&home);
                    return Err(e);
                }
            };
            {
                let mut inner = state.inner.lock().await;
                add_activity(
                    &mut inner,
                    "login",
                    if reg.created {
                        "Account added"
                    } else {
                        "Account refreshed"
                    },
                    &reg.email,
                );
                persist_locked(&state, &inner);
            }
            set_login(&app, &state, false, None, "Signed in.").await;
            let _ = std::fs::remove_dir_all(&home);
            emit(&app).await;
            Ok(build_snapshot(&app).await)
        }
        Err(e) => {
            set_login(&app, &state, false, None, &e).await;
            let _ = std::fs::remove_dir_all(&home);
            Err(e)
        }
    }
}

#[tauri::command]
pub async fn cancel_login(state: State<'_, AppState>) -> Result<(), String> {
    state.login_cancel.store(true, Ordering::SeqCst);
    let pid = {
        let inner = state.inner.lock().await;
        inner.runtime.login_pid
    };
    if pid != 0 {
        kill_pid(pid);
    }
    Ok(())
}

#[tauri::command]
pub async fn switch_account(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Snapshot, String> {
    do_switch(&app, &state, &id, "Chosen in Relay").await?;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn switch_to_preferred(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snapshot, String> {
    let preferred = {
        let inner = state.inner.lock().await;
        inner.vault.accounts.first().map(|a| a.id.clone())
    };
    if let Some(id) = preferred {
        do_switch(&app, &state, &id, "Preferred account").await?;
    }
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn remove_account(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Snapshot, String> {
    {
        let mut inner = state.inner.lock().await;
        if inner.vault.active_id.as_deref() == Some(id.as_str()) {
            return Err(
                "This account is active in Codex. Switch to another account first.".to_string(),
            );
        }
        if let Some(pos) = inner.vault.accounts.iter().position(|a| a.id == id) {
            let acc = inner.vault.accounts.remove(pos);
            inner.runtime.limited.remove(&id);
            add_activity(
                &mut inner,
                "info",
                "Account removed",
                &acc.display_email(),
            );
            persist_locked(&state, &inner);
        }
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn rename_account(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    label: String,
) -> Result<Snapshot, String> {
    let label = label.trim().chars().take(40).collect::<String>();
    if label.is_empty() {
        return Err("The name cannot be empty.".to_string());
    }
    {
        let mut inner = state.inner.lock().await;
        if let Some(a) = inner.vault.accounts.iter_mut().find(|a| a.id == id) {
            a.label = label;
        }
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn reorder_accounts(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<Snapshot, String> {
    {
        let mut inner = state.inner.lock().await;
        let old = inner.vault.accounts.clone();
        let mut next: Vec<StoredAccount> = Vec::new();
        for id in &ids {
            if let Some(a) = old.iter().find(|a| &a.id == id) {
                if !next.iter().any(|x| &x.id == id) {
                    next.push(a.clone());
                }
            }
        }
        for a in old {
            if !next.iter().any(|x| x.id == a.id) {
                next.push(a);
            }
        }
        inner.vault.accounts = next;
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Snapshot, String> {
    {
        let mut inner = state.inner.lock().await;
        let mut next = settings;
        next.poll_seconds = next.poll_seconds.clamp(10, 600);
        let path_changed = next.codex_path != inner.vault.settings.codex_path;
        inner.vault.settings = next;
        if path_changed {
            let found = find_codex_cli(inner.vault.settings.codex_path.as_deref());
            inner.runtime.codex_cli = found.map(|p| p.to_string_lossy().to_string());
        }
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn set_paused(
    app: AppHandle,
    state: State<'_, AppState>,
    paused: bool,
) -> Result<Snapshot, String> {
    {
        let mut inner = state.inner.lock().await;
        inner.vault.settings.paused = paused;
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn dismiss_pending(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snapshot, String> {
    {
        let mut inner = state.inner.lock().await;
        inner.runtime.pending_return = false;
        inner.runtime.pending_switch = None;
        inner.runtime.preferred_was_blocked = false;
        inner.runtime.auto_snooze_until = now_secs() + 900;
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn open_codex(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tokio::task::spawn_blocking(launch_codex)
        .await
        .map_err(|e| e.to_string())??;
    refresh_usage(&app, &state, true).await;
    emit(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    let url = url.trim().to_string();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only web links can be opened.".to_string());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn open_data_dir(state: State<'_, AppState>) -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(&state.dir)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn quit_app(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.quit.store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}

/* ------------------------------ shared runner ----------------------------- */

pub fn pick_for_job(inner: &Inner) -> Option<String> {
    let now = now_secs();
    pick_job_account(
        &inner.vault.accounts,
        inner.vault.active_id.as_deref(),
        inner.vault.accounts.first().map(|a| a.id.as_str()),
        &inner.runtime.limited,
        now,
    )
}

pub fn decrypt_account(inner: &Inner, id: &str) -> Result<(AuthFile, String), String> {
    let acc = inner
        .vault
        .accounts
        .iter()
        .find(|a| a.id == id)
        .ok_or_else(|| "Account not found.".to_string())?;
    let text = crypto::decrypt_text(&acc.auth_enc).map_err(|e| e.to_string())?;
    let auth = AuthFile::parse(&text)?;
    Ok((auth, acc.display_email()))
}

pub fn codex_cli_for_state(state: &AppState) -> Option<PathBuf> {
    cli_path(state)
}

pub fn job_home(state: &AppState, job_id: &str) -> PathBuf {
    state.dir.join("jobs").join(job_id).join("home")
}

pub fn save_job(state: &AppState, inner: &mut Inner, job: Job) {
    if let Some(slot) = inner.vault.jobs.iter_mut().find(|j| j.id == job.id) {
        *slot = job;
    } else {
        inner.vault.jobs.push(job);
    }
    if inner.vault.jobs.len() > 40 {
        let mut sorted = inner.vault.jobs.clone();
        sorted.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        sorted.truncate(40);
        inner.vault.jobs = sorted;
    }
}

pub fn get_job_snapshot(inner: &Inner, id: &str) -> Option<Job> {
    inner.vault.jobs.iter().find(|j| j.id == id).cloned()
}

#[cfg(test)]
mod tests {
    use super::set_config_model;

    #[test]
    fn replaces_top_level_model_keys_and_keeps_tables() {
        let src = "model = \"old\"\nmodel_reasoning_effort = \"low\"\n\n[projects.'C:\\x']\nmodel = \"nested\"\ntrust_level = \"trusted\"\n";
        let out = set_config_model(src, "model", "\"new\"");
        assert!(out.starts_with("model = \"new\"\n"));
        assert_eq!(out.matches("model = \"new\"").count(), 1);
        assert!(!out.contains("\"old\""));
        assert!(out.contains("model = \"nested\""));
        let out = set_config_model(&out, "model_reasoning_effort", "\"high\"");
        assert!(out.contains("model_reasoning_effort = \"high\""));
        assert!(!out.contains("\"low\""));
    }

    #[test]
    fn adds_missing_model_keys_at_the_top() {
        let out = set_config_model(
            "approval_policy = \"on-request\"\n",
            "model",
            "\"gpt-6-luna\"",
        );
        assert!(out.starts_with("model = \"gpt-6-luna\"\n"));
        assert!(out.contains("approval_policy"));
        assert!(out.ends_with('\n'));
    }
}

