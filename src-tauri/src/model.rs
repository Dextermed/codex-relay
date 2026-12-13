use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;

pub fn now_secs() -> i64 {
    chrono::Utc::now().timestamp()
}

pub fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/* ---------------------------------- usage --------------------------------- */

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    pub used_percent: f64,
    pub window_seconds: i64,
    pub reset_at: i64,
}

impl UsageWindow {
    pub fn maxed(&self, now: i64) -> bool {
        self.used_percent >= 99.5 && (self.reset_at == 0 || self.reset_at > now)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ModelEffort {
    pub id: String,
    pub description: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub default_effort: String,
    pub efforts: Vec<ModelEffort>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ModelCatalog {
    pub account_id: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub models: Vec<ModelInfo>,
    pub fetched_at: i64,
}

/// Read the visible models from the Codex catalog and order them the way
/// Codex orders its own picker (lowest priority number first).
pub fn parse_models(v: &Value) -> Vec<ModelInfo> {
    let mut list: Vec<(i64, ModelInfo)> = Vec::new();
    let arr = v
        .get("models")
        .and_then(|m| m.as_array())
        .cloned()
        .unwrap_or_default();
    for m in arr {
        if m.get("visibility").and_then(|x| x.as_str()) != Some("list") {
            continue;
        }
        let Some(id) = m
            .get("slug")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        if list.iter().any(|(_, x)| x.id == id) {
            continue;
        }
        let name = m
            .get("display_name")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(id)
            .to_string();
        let description = m
            .get("description")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let default_effort = m
            .get("default_reasoning_level")
            .and_then(|x| x.as_str())
            .unwrap_or("medium")
            .to_string();
        let efforts = m
            .get("supported_reasoning_levels")
            .and_then(|x| x.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|e| {
                        let id = e.get("effort").and_then(|x| x.as_str())?;
                        Some(ModelEffort {
                            id: id.to_string(),
                            description: e
                                .get("description")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let priority = m.get("priority").and_then(|x| x.as_i64()).unwrap_or(999);
        list.push((
            priority,
            ModelInfo {
                id: id.to_string(),
                name,
                description,
                default_effort,
                efforts,
            },
        ));
    }
    list.sort_by_key(|(p, _)| *p);
    list.into_iter().map(|(_, m)| m).collect()
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub plan: String,
    pub email: Option<String>,
    pub primary: Option<UsageWindow>,
    pub secondary: Option<UsageWindow>,
    pub limit_reached: bool,
    pub allowed: bool,
    pub credits_balance: Option<f64>,
    pub reset_credits: i64,
    pub checked_at: i64,
    pub error: Option<String>,
}

impl Usage {
    pub fn pct(&self) -> f64 {
        let mut p: f64 = 0.0;
        if let Some(w) = &self.primary {
            p = p.max(w.used_percent);
        }
        if let Some(w) = &self.secondary {
            p = p.max(w.used_percent);
        }
        p
    }

    pub fn headroom(&self) -> f64 {
        (100.0 - self.pct()).max(0.0)
    }

    pub fn is_blocked_at(&self, now: i64) -> bool {
        let p = self.primary.as_ref().map(|w| w.maxed(now)).unwrap_or(false);
        let s = self.secondary.as_ref().map(|w| w.maxed(now)).unwrap_or(false);
        if p || s {
            return true;
        }
        if self.limit_reached {
            // The flag can arrive with a just-under-100% window. Honor it only while
            // that window has not reset yet, so a stale snapshot stops blocking.
            let live = [self.primary.as_ref(), self.secondary.as_ref()]
                .into_iter()
                .flatten()
                .any(|w| w.used_percent >= 99.0 && (w.reset_at == 0 || w.reset_at > now));
            if live {
                return true;
            }
            if self.primary.is_none() && self.secondary.is_none() {
                return now - self.checked_at < 1800;
            }
        }
        false
    }

    pub fn next_reset(&self, now: i64) -> Option<i64> {
        [self.primary.as_ref(), self.secondary.as_ref()]
            .into_iter()
            .flatten()
            .filter(|w| w.reset_at > now)
            .map(|w| w.reset_at)
            .min()
    }
}

fn num(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(|x| {
        x.as_f64()
            .or_else(|| x.as_i64().map(|i| i as f64))
            .or_else(|| x.as_str().and_then(|s| s.parse::<f64>().ok()))
    })
}

fn int(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(|x| {
        x.as_i64()
            .or_else(|| x.as_f64().map(|f| f as i64))
            .or_else(|| x.as_str().and_then(|s| s.parse::<i64>().ok()))
    })
}

fn parse_window(v: Option<&Value>, now: i64) -> Option<UsageWindow> {
    let w = v?;
    if w.is_null() {
        return None;
    }
    let used_percent = num(w, "used_percent").unwrap_or(0.0);
    let window_seconds = int(w, "limit_window_seconds").unwrap_or(0);
    let reset_at = int(w, "reset_at")
        .or_else(|| int(w, "reset_after_seconds").map(|s| now + s))
        .unwrap_or(0);
    Some(UsageWindow {
        used_percent,
        window_seconds,
        reset_at,
    })
}

pub fn parse_usage(v: &Value, now: i64) -> Usage {
    let plan = v
        .get("plan_type")
        .and_then(|x| x.as_str())
        .unwrap_or("unknown")
        .to_string();
    let rl = v.get("rate_limit").cloned().unwrap_or(Value::Null);
    let primary = parse_window(rl.get("primary_window"), now);
    let secondary = parse_window(rl.get("secondary_window"), now);
    let limit_reached = rl
        .get("limit_reached")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let allowed = rl
        .get("allowed")
        .and_then(|x| x.as_bool())
        .unwrap_or(true);
    let credits_balance = v
        .get("credits")
        .and_then(|c| num(c, "balance"));
    let reset_credits = v
        .get("rate_limit_reset_credits")
        .and_then(|c| int(c, "available_count"))
        .unwrap_or(0);
    let email = v
        .get("email")
        .and_then(|x| x.as_str())
        .map(str::to_string);
    Usage {
        plan,
        email,
        primary,
        secondary,
        limit_reached,
        allowed,
        credits_balance,
        reset_credits,
        checked_at: now,
        error: None,
    }
}

/* -------------------------------- accounts -------------------------------- */

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StoredAccount {
    pub id: String,
    pub label: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub chatgpt_account_id: Option<String>,
    pub added_at: i64,
    pub last_used_at: Option<i64>,
    pub auth_enc: String,
    pub usage: Option<Usage>,
    pub needs_login: bool,
    pub auth_error: Option<String>,
}

impl StoredAccount {
    pub fn display_email(&self) -> String {
        self.email.clone().unwrap_or_else(|| self.label.clone())
    }

    pub fn headroom(&self) -> f64 {
        self.usage.as_ref().map(|u| u.headroom()).unwrap_or(40.0)
    }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AccountView {
    pub id: String,
    pub label: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub added_at: i64,
    pub last_used_at: Option<i64>,
    pub usage: Option<Usage>,
    pub needs_login: bool,
    pub auth_error: Option<String>,
    pub is_active: bool,
    pub is_preferred: bool,
    pub position: usize,
}

pub fn is_usable(a: &StoredAccount, limited: &HashMap<String, i64>, now: i64) -> bool {
    if a.needs_login {
        return false;
    }
    if limited.get(&a.id).map(|t| *t > now).unwrap_or(false) {
        return false;
    }
    match &a.usage {
        Some(u) => !u.is_blocked_at(now),
        None => true,
    }
}

/// Best usable account. Prefers the preferred account when it is usable,
/// otherwise the account with the most headroom.
pub fn pick_best(
    accounts: &[StoredAccount],
    exclude: Option<&str>,
    preferred: Option<&str>,
    limited: &HashMap<String, i64>,
    now: i64,
) -> Option<String> {
    let usable: Vec<&StoredAccount> = accounts
        .iter()
        .filter(|a| Some(a.id.as_str()) != exclude && is_usable(a, limited, now))
        .collect();
    if usable.is_empty() {
        return None;
    }
    if let Some(p) = preferred {
        if let Some(a) = usable.iter().find(|a| a.id == p) {
            return Some(a.id.clone());
        }
    }
    usable
        .iter()
        .max_by(|a, b| {
            a.headroom()
                .partial_cmp(&b.headroom())
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.added_at.cmp(&a.added_at))
        })
        .map(|a| a.id.clone())
}

/// Account for a background task: avoid the account the Codex app is using,
/// so two processes never refresh the same login.
pub fn pick_job_account(
    accounts: &[StoredAccount],
    active: Option<&str>,
    preferred: Option<&str>,
    limited: &HashMap<String, i64>,
    now: i64,
) -> Option<String> {
    let usable: Vec<&StoredAccount> = accounts
        .iter()
        .filter(|a| is_usable(a, limited, now))
        .collect();
    if usable.is_empty() {
        return None;
    }
    let off_active: Vec<&StoredAccount> = usable
        .iter()
        .copied()
        .filter(|a| Some(a.id.as_str()) != active)
        .collect();
    if !off_active.is_empty() {
        return pick_best(
            &off_active.into_iter().cloned().collect::<Vec<_>>(),
            None,
            preferred,
            limited,
            now,
        );
    }
    usable
        .iter()
        .max_by(|a, b| {
            a.headroom()
                .partial_cmp(&b.headroom())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|a| a.id.clone())
}

/* ------------------------------- auth files ------------------------------- */

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct OAuthProvenance {
    #[serde(default)]
    pub issuer: Option<String>,
    #[serde(default)]
    pub client_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct TokenData {
    #[serde(default)]
    pub id_token: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub account_id: Option<String>,
    #[serde(default)]
    pub login_owner_id: Option<String>,
    #[serde(default)]
    pub oauth_provenance: Option<OAuthProvenance>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct AuthFile {
    #[serde(default)]
    pub auth_mode: String,
    #[serde(rename = "OPENAI_API_KEY", default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub tokens: Option<TokenData>,
    #[serde(default)]
    pub last_refresh: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

const DEFAULT_CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";

fn jwt_claims(token: &str) -> Option<Value> {
    use base64::Engine;
    let payload = token.split('.').nth(1)?;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(payload))
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}

impl AuthFile {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("Codex login file is not valid JSON: {e}"))
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn tokens(&self) -> Option<&TokenData> {
        self.tokens.as_ref()
    }

    pub fn is_chatgpt(&self) -> bool {
        match &self.tokens {
            Some(t) => !t.access_token.is_empty(),
            None => false,
        }
    }

    pub fn access_token(&self) -> Option<&str> {
        self.tokens
            .as_ref()
            .map(|t| t.access_token.as_str())
            .filter(|s| !s.is_empty())
    }

    pub fn refresh_token(&self) -> Option<&str> {
        self.tokens
            .as_ref()
            .map(|t| t.refresh_token.as_str())
            .filter(|s| !s.is_empty())
    }

    pub fn id_claims(&self) -> Option<Value> {
        jwt_claims(&self.tokens.as_ref()?.id_token)
    }

    pub fn access_claims(&self) -> Option<Value> {
        jwt_claims(&self.tokens.as_ref()?.access_token)
    }

    pub fn email(&self) -> Option<String> {
        self.id_claims()
            .and_then(|c| c.get("email").and_then(|e| e.as_str()).map(str::to_string))
            .or_else(|| {
                self.access_claims().and_then(|c| {
                    c.get("email").and_then(|e| e.as_str()).map(str::to_string)
                })
            })
    }

    pub fn name(&self) -> Option<String> {
        self.id_claims()
            .and_then(|c| c.get("name").and_then(|e| e.as_str()).map(str::to_string))
    }

    pub fn chatgpt_account_id(&self) -> Option<String> {
        if let Some(t) = &self.tokens {
            if let Some(id) = t.account_id.clone().filter(|s| !s.is_empty()) {
                return Some(id);
            }
        }
        let pick = |c: &Value| {
            c.get("https://api.openai.com/auth")
                .and_then(|a| a.get("chatgpt_account_id"))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        self.id_claims().as_ref().and_then(pick).or_else(|| {
            self.access_claims().as_ref().and_then(pick)
        })
    }

    pub fn plan_hint(&self) -> Option<String> {
        let pick = |c: &Value| {
            c.get("https://api.openai.com/auth")
                .and_then(|a| a.get("chatgpt_plan_type"))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        self.id_claims().as_ref().and_then(pick)
    }

    pub fn access_exp(&self) -> i64 {
        self.access_claims()
            .and_then(|c| c.get("exp").and_then(|v| v.as_i64()))
            .unwrap_or(0)
    }

    pub fn client_id(&self) -> String {
        self.tokens
            .as_ref()
            .and_then(|t| t.oauth_provenance.as_ref())
            .and_then(|p| p.client_id.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_CLIENT_ID.to_string())
    }

    pub fn with_tokens(&self, access: String, refresh: String, id: String) -> AuthFile {
        let mut next = self.clone();
        let tokens = next.tokens.get_or_insert_with(TokenData::default);
        tokens.access_token = access;
        tokens.refresh_token = refresh;
        if !id.is_empty() {
            tokens.id_token = id;
        }
        next.last_refresh = Some(now_rfc3339());
        next
    }
}

/* -------------------------------- settings -------------------------------- */

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub auto_switch: bool,
    pub return_to_preferred: bool,
    pub poll_seconds: u64,
    pub auto_restart_codex: bool,
    pub notifications: bool,
    pub codex_path: Option<String>,
    pub paused: bool,
    pub model: Option<String>,
    pub model_effort: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_switch: true,
            return_to_preferred: true,
            poll_seconds: 30,
            auto_restart_codex: true,
            notifications: true,
            codex_path: None,
            paused: false,
            model: None,
            model_effort: None,
        }
    }
}

/* ------------------------------- activities ------------------------------- */

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Activity {
    pub id: String,
    pub ts: i64,
    pub kind: String,
    pub title: String,
    pub detail: String,
}

/* ---------------------------------- jobs ---------------------------------- */

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct JobEvent {
    pub ts: i64,
    pub kind: String,
    pub title: String,
    pub detail: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub folder: String,
    pub sandbox: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
    pub status: String,
    pub account_id: Option<String>,
    pub account_email: Option<String>,
    pub thread_id: Option<String>,
    pub switches: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_message: Option<String>,
    pub error: Option<String>,
    pub events: Vec<JobEvent>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct JobSummary {
    pub id: String,
    pub title: String,
    pub folder: String,
    pub model: Option<String>,
    pub status: String,
    pub account_id: Option<String>,
    pub account_email: Option<String>,
    pub switches: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_message: Option<String>,
    pub error: Option<String>,
}

impl JobSummary {
    pub fn from_job(j: &Job) -> Self {
        Self {
            id: j.id.clone(),
            title: j.title.clone(),
            folder: j.folder.clone(),
            model: j.model.clone(),
            status: j.status.clone(),
            account_id: j.account_id.clone(),
            account_email: j.account_email.clone(),
            switches: j.switches,
            created_at: j.created_at,
            updated_at: j.updated_at,
            last_message: j.last_message.clone(),
            error: j.error.clone(),
        }
    }
}

/* --------------------------------- vault ---------------------------------- */

pub fn default_vault() -> VaultFile {
    VaultFile::default()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct VaultFile {
    pub version: u32,
    pub active_id: Option<String>,
    pub accounts: Vec<StoredAccount>,
    pub settings: Settings,
    pub activities: Vec<Activity>,
    pub jobs: Vec<Job>,
}

impl Default for VaultFile {
    fn default() -> Self {
        Self {
            version: 1,
            active_id: None,
            accounts: Vec::new(),
            settings: Settings::default(),
            activities: Vec::new(),
            jobs: Vec::new(),
        }
    }
}

/* -------------------------------- snapshot -------------------------------- */

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LoginUi {
    pub active: bool,
    pub url: Option<String>,
    pub message: String,
    pub started_at: i64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PendingSwitch {
    pub account_id: String,
    pub email: Option<String>,
    pub reason: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub accounts: Vec<AccountView>,
    pub active_id: Option<String>,
    pub preferred_id: Option<String>,
    pub next_id: Option<String>,
    pub codex_running: bool,
    pub codex_email: Option<String>,
    pub unmanaged_login: bool,
    pub paused: bool,
    pub pending_return: bool,
    pub pending_switch: Option<PendingSwitch>,
    pub all_blocked: bool,
    pub settings: Settings,
    pub activities: Vec<Activity>,
    pub jobs: Vec<JobSummary>,
    pub login: Option<LoginUi>,
    pub version: String,
    pub codex_cli: Option<String>,
    pub data_dir: String,
    pub last_check_at: i64,
    pub running_job_id: Option<String>,
}

/* ---------------------------------- tests --------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Value {
        json!({
            "plan_type": "plus",
            "rate_limit": {
                "allowed": true,
                "limit_reached": false,
                "primary_window": {
                    "used_percent": 42,
                    "limit_window_seconds": 18000,
                    "reset_after_seconds": 3600,
                    "reset_at": 1799772593
                },
                "secondary_window": {
                    "used_percent": 71,
                    "limit_window_seconds": 604800,
                    "reset_after_seconds": 86400,
                    "reset_at": 1799858993
                }
            },
            "credits": { "balance": "12.5" },
            "rate_limit_reset_credits": { "available_count": 2 }
        })
    }

    fn account(id: &str, email: &str, pct: f64, added: i64) -> StoredAccount {
        StoredAccount {
            id: id.into(),
            label: email.into(),
            email: Some(email.into()),
            plan: Some("plus".into()),
            chatgpt_account_id: None,
            added_at: added,
            last_used_at: None,
            auth_enc: String::new(),
            usage: Some(Usage {
                plan: "plus".into(),
                email: None,
                primary: Some(UsageWindow {
                    used_percent: pct,
                    window_seconds: 18000,
                    reset_at: now_secs() + 3600,
                }),
                secondary: None,
                limit_reached: false,
                allowed: true,
                credits_balance: None,
                reset_credits: 0,
                checked_at: now_secs(),
                error: None,
            }),
            needs_login: false,
            auth_error: None,
        }
    }

    #[test]
    fn parses_usage_windows_and_credits() {
        let u = parse_usage(&fixture(), 1799770000);
        assert_eq!(u.plan, "plus");
        assert_eq!(u.pct(), 71.0);
        assert!((u.headroom() - 29.0).abs() < 0.01);
        assert_eq!(u.primary.as_ref().unwrap().window_seconds, 18000);
        assert_eq!(u.reset_credits, 2);
        assert_eq!(u.credits_balance, Some(12.5));
        assert!(!u.is_blocked_at(1799770000));
    }

    #[test]
    fn detects_a_reached_limit_only_before_reset() {
        let mut v = fixture();
        v["rate_limit"]["primary_window"]["used_percent"] = json!(100);
        v["rate_limit"]["limit_reached"] = json!(true);
        v["rate_limit"]["allowed"] = json!(false);
        v["rate_limit"]["primary_window"]["reset_at"] = json!(1799772593);
        let u = parse_usage(&v, 1799770000);
        assert!(u.is_blocked_at(1799770000));
        // After the reset the stored snapshot must stop blocking.
        assert!(!u.is_blocked_at(1799772594));
        assert!(!u.allowed); // allowed stays as the API said
    }

    #[test]
    fn preferred_account_wins_when_usable() {
        let a = account("a", "a@x.com", 10.0, 1);
        let b = account("b", "b@x.com", 80.0, 2);
        let c = account("c", "c@x.com", 5.0, 3);
        let pick = pick_best(
            &[a, b, c],
            None,
            Some("a"),
            &HashMap::new(),
            now_secs(),
        );
        assert_eq!(pick.as_deref(), Some("a"));
    }

    #[test]
    fn picks_most_room_when_preferred_is_limited() {
        let a = account("a", "a@x.com", 100.0, 1);
        let b = account("b", "b@x.com", 60.0, 2);
        let c = account("c", "c@x.com", 20.0, 3);
        let pick = pick_best(
            &[a, b, c],
            None,
            Some("a"),
            &HashMap::new(),
            now_secs(),
        );
        assert_eq!(pick.as_deref(), Some("c"));
    }

    #[test]
    fn job_pick_avoids_the_active_account() {
        let a = account("a", "a@x.com", 5.0, 1);
        let b = account("b", "b@x.com", 30.0, 2);
        let pick = pick_job_account(
            &[a, b],
            Some("a"),
            Some("a"),
            &HashMap::new(),
            now_secs(),
        );
        assert_eq!(pick.as_deref(), Some("b"));
    }

    #[test]
    fn recent_limit_hit_blocks_an_account() {
        let a = account("a", "a@x.com", 5.0, 1);
        let mut limited = HashMap::new();
        limited.insert("a".to_string(), now_secs() + 300);
        assert_eq!(
            pick_best(&[a], None, None, &limited, now_secs()),
            None
        );
    }

    #[test]
    fn auth_file_keeps_unknown_fields() {
        let text = r#"{
          "auth_mode":"chatgpt",
          "OPENAI_API_KEY":null,
          "tokens":{
            "id_token":"x.y.z",
            "access_token":"a.b.c",
            "refresh_token":"r",
            "account_id":"acct-1",
            "oauth_provenance":{"issuer":"https://auth.openai.com","client_id":"app_x"},
            "custom":"kept"
          },
          "last_refresh":"2026-01-01T00:00:00Z",
          "other_sessions":{"x":1}
        }"#;
        let a = AuthFile::parse(text).unwrap();
        assert_eq!(a.chatgpt_account_id().as_deref(), Some("acct-1"));
        assert_eq!(a.client_id(), "app_x");
        let out = a.to_json().unwrap();
        assert!(out.contains("other_sessions"));
        assert!(out.contains("custom"));
    }

    #[test]
    fn parses_only_listed_models_in_priority_order() {
        let v = serde_json::json!({"models": [
            {"slug":"b","display_name":"B","description":"second","visibility":"list","priority":5,"default_reasoning_level":"high","supported_reasoning_levels":[{"effort":"low","description":"Fast"},{"effort":"high","description":"Deep"}]},
            {"slug":"hidden","display_name":"Hidden","visibility":"hide","priority":1},
            {"slug":"a","display_name":"A","visibility":"list","priority":2},
            {"slug":"a","display_name":"A duplicate","visibility":"list","priority":3}
        ]});
        let models = parse_models(&v);
        assert_eq!(models.len(), 2);
        assert_eq!(models[0].id, "a");
        assert_eq!(models[0].default_effort, "medium");
        assert_eq!(models[1].id, "b");
        assert_eq!(models[1].efforts.len(), 2);
        assert_eq!(models[1].efforts[1].id, "high");
    }
}
