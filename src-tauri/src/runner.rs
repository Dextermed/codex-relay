use crate::model::*;
use crate::relay::{
    add_activity, build_snapshot, decrypt_account, emit, job_home, kill_pid, log, persist_locked,
    refresh_usage, AppState, Inner, CREATE_NO_WINDOW,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};

const CONTINUE_PROMPT: &str = "Continue the task exactly where you stopped. The previous attempt was interrupted because the account reached its Codex usage limit. Do not repeat work that is already done. Keep going until the task is complete.";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    pub folder: String,
    pub prompt: String,
    pub sandbox: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
}

fn codex_tokio_command(cli: &Path) -> tokio::process::Command {
    let ext = cli
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    if matches!(ext.as_deref(), Some("cmd") | Some("bat")) {
        let mut c = tokio::process::Command::new("cmd.exe");
        c.arg("/C").arg(cli);
        c
    } else {
        tokio::process::Command::new(cli)
    }
}

fn toml_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn write_job_config(
    home: &Path,
    sandbox: &str,
    model: Option<&str>,
    effort: Option<&str>,
) -> Result<(), String> {
    let user = std::fs::read_to_string(crate::relay::codex_home().join("config.toml"))
        .unwrap_or_default();
    let parsed: toml::Value = user
        .parse()
        .unwrap_or(toml::Value::Table(Default::default()));
    let model = model
        .or_else(|| parsed.get("model").and_then(|v| v.as_str()))
        .unwrap_or("gpt-6-luna");
    let effort = effort
        .or_else(|| {
            parsed
                .get("model_reasoning_effort")
                .and_then(|v| v.as_str())
        })
        .unwrap_or("medium");
    let mut text = String::new();
    text.push_str(&format!("model = {}\n", toml_string(model)));
    text.push_str(&format!(
        "model_reasoning_effort = {}\n",
        toml_string(effort)
    ));
    text.push_str("approval_policy = \"never\"\n");
    if sandbox != "full" {
        let mode = if sandbox == "read_only" {
            "read-only"
        } else {
            "workspace-write"
        };
        text.push_str(&format!("sandbox_mode = {}\n", toml_string(mode)));
    }
    std::fs::write(home.join("config.toml"), text)
        .map_err(|e| format!("Could not prepare the task folder: {e}"))
}

async fn push_event(app: &AppHandle, job_id: &str, kind: &str, title: String, detail: String) {
    let state = app.state::<AppState>();
    let mut inner = state.inner.lock().await;
    let mut payload = None;
    if let Some(job) = inner.vault.jobs.iter_mut().find(|j| j.id == job_id) {
        let ev = JobEvent {
            ts: now_secs(),
            kind: kind.to_string(),
            title: title.clone(),
            detail: detail.clone(),
        };
        job.events.push(ev.clone());
        if job.events.len() > 240 {
            let cut = job.events.len() - 240;
            job.events.drain(0..cut);
        }
        job.updated_at = now_secs();
        job.last_message = Some(if detail.is_empty() {
            title
        } else {
            detail.chars().take(180).collect()
        });
        let summary = JobSummary::from_job(job);
        persist_locked(&state, &inner);
        payload = Some((ev, summary));
    }
    drop(inner);
    if let Some((ev, summary)) = payload {
        let _ = app.emit(
            "job://event",
            json!({ "jobId": job_id, "event": ev, "summary": summary }),
        );
    }
}

async fn set_status(app: &AppHandle, job_id: &str, status: &str, error: Option<String>) {
    let state = app.state::<AppState>();
    let mut inner = state.inner.lock().await;
    let mut summary = None;
    if let Some(job) = inner.vault.jobs.iter_mut().find(|j| j.id == job_id) {
        job.status = status.to_string();
        job.error = error;
        job.updated_at = now_secs();
        summary = Some(JobSummary::from_job(job));
    }
    persist_locked(&state, &inner);
    drop(inner);
    if let Some(s) = summary {
        let _ = app.emit("job://summary", s);
    }
}

async fn set_thread(app: &AppHandle, job_id: &str, thread_id: &str) {
    let state = app.state::<AppState>();
    let mut inner = state.inner.lock().await;
    let mut summary = None;
    if let Some(job) = inner.vault.jobs.iter_mut().find(|j| j.id == job_id) {
        if job.thread_id.as_deref() != Some(thread_id) {
            job.thread_id = Some(thread_id.to_string());
            job.updated_at = now_secs();
            summary = Some(JobSummary::from_job(job));
        }
    }
    persist_locked(&state, &inner);
    drop(inner);
    if let Some(s) = summary {
        let _ = app.emit("job://summary", s);
    }
}

async fn set_account(
    app: &AppHandle,
    job_id: &str,
    account_id: &str,
    email: &str,
    bump: bool,
) -> Option<JobSummary> {
    let state = app.state::<AppState>();
    let mut inner = state.inner.lock().await;
    let mut summary = None;
    if let Some(job) = inner.vault.jobs.iter_mut().find(|j| j.id == job_id) {
        job.account_id = Some(account_id.to_string());
        job.account_email = Some(email.to_string());
        job.status = "running".to_string();
        job.error = None;
        if bump {
            job.switches += 1;
        }
        job.updated_at = now_secs();
        summary = Some(JobSummary::from_job(job));
    }
    persist_locked(&state, &inner);
    summary
}

async fn sync_job_auth(state: &AppState, job_id: &str, account_id: &str) {
    let path = job_home(state, job_id).join("auth.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => return,
    };
    if let Ok(auth) = AuthFile::parse(&text) {
        let mut inner = state.inner.lock().await;
        if let Some(acc) = inner
            .vault
            .accounts
            .iter_mut()
            .find(|a| a.id == account_id)
        {
            if let Ok(enc) = crate::crypto::encrypt_text(&text) {
                acc.auth_enc = enc;
            }
            if acc.email.is_none() {
                acc.email = auth.email();
            }
            if let Some(plan) = auth.plan_hint() {
                if acc.plan.is_none() {
                    acc.plan = Some(plan);
                }
            }
        }
        persist_locked(state, &inner);
    }
    let _ = std::fs::remove_file(&path);
}

fn looks_like_limit(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    t.contains("usage limit")
        || t.contains("usage_limit_reached")
        || t.contains("rate limit")
        || t.contains("rate_limit")
        || t.contains("quota")
        || t.contains("limit reached")
        || t.contains("429")
}

struct StreamOutcome {
    success: bool,
    limit_hit: bool,
    thread_id: Option<String>,
    error: Option<String>,
    stderr: String,
}

async fn handle_line(app: &AppHandle, job_id: &str, line: &str, out: &mut StreamOutcome) {
    let line = line.trim();
    if line.is_empty() {
        return;
    }
    let v: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(_) => {
            if line.len() < 600 {
                push_event(app, job_id, "info", "Codex".into(), line.to_string()).await;
            }
            return;
        }
    };
    match v["type"].as_str().unwrap_or("") {
        "thread.started" => {
            if let Some(id) = v["thread_id"].as_str() {
                out.thread_id = Some(id.to_string());
                set_thread(app, job_id, id).await;
            }
        }
        "turn.started" => {}
        "turn.completed" => {
            let input = v["usage"]["input_tokens"].as_i64().unwrap_or(0);
            let cached = v["usage"]["cached_input_tokens"].as_i64().unwrap_or(0);
            let output = v["usage"]["output_tokens"].as_i64().unwrap_or(0);
            let detail = if input + output > 0 {
                format!(
                    "{} input · {} cached · {} output tokens",
                    input, cached, output
                )
            } else {
                String::new()
            };
            push_event(app, job_id, "success", "Turn complete".into(), detail).await;
        }
        "turn.failed" => {
            let msg = v["error"]["message"]
                .as_str()
                .or_else(|| v["error"].as_str())
                .unwrap_or("Codex turn failed.")
                .to_string();
            if looks_like_limit(&msg) {
                out.limit_hit = true;
            }
            out.error = Some(msg.clone());
            push_event(app, job_id, "error", "Turn failed".into(), msg).await;
        }
        "error" => {
            let msg = v["message"]
                .as_str()
                .or_else(|| v["error"]["message"].as_str())
                .unwrap_or("Codex reported an error.")
                .to_string();
            if looks_like_limit(&msg) {
                out.limit_hit = true;
            }
            out.error = Some(msg.clone());
            push_event(app, job_id, "error", "Codex error".into(), msg).await;
        }
        "item.completed" => {
            let item = &v["item"];
            match item["type"].as_str().unwrap_or("") {
                "agent_message" => {
                    let text = item["text"].as_str().unwrap_or("").to_string();
                    if !text.trim().is_empty() {
                        push_event(
                            app,
                            job_id,
                            "agent",
                            "Codex".into(),
                            text.chars().take(14_000).collect(),
                        )
                        .await;
                    }
                }
                "command_execution" => {
                    let cmd = item["command"].as_str().unwrap_or("").to_string();
                    let exit = item["exit_code"].as_i64();
                    let mut output = item["aggregated_output"]
                        .as_str()
                        .unwrap_or("")
                        .to_string();
                    if output.len() > 2400 {
                        let cut = output.len() - 2400;
                        output = format!("…{}", &output[cut..]);
                    }
                    let detail = format!(
                        "${} \n{}\n{}",
                        if cmd.starts_with('$') { "" } else { " " },
                        output.trim_end(),
                        match exit {
                            Some(0) => "\n[exit 0]".to_string(),
                            Some(c) => format!("\n[exit {c}]"),
                            None => String::new(),
                        }
                    )
                    .replace("$ \n", "$ ");
                    push_event(app, job_id, "command", cmd, detail).await;
                }
                "file_change" => {
                    let mut paths = Vec::new();
                    if let Some(changes) = item["changes"].as_array() {
                        for c in changes {
                            if let Some(p) = c["path"].as_str() {
                                paths.push(p.to_string());
                            }
                        }
                    }
                    if !paths.is_empty() {
                        push_event(
                            app,
                            job_id,
                            "file",
                            "Files changed".into(),
                            paths.join("\n"),
                        )
                        .await;
                    }
                }
                "mcp_tool_call" => {
                    let server = item["server"].as_str().unwrap_or("MCP");
                    let tool = item["tool"].as_str().unwrap_or("");
                    push_event(
                        app,
                        job_id,
                        "info",
                        format!("{server} · {tool}"),
                        String::new(),
                    )
                    .await;
                }
                _ => {}
            }
        }
        _ => {}
    }
}

async fn stream_child(
    app: &AppHandle,
    job_id: &str,
    child: &mut tokio::process::Child,
) -> StreamOutcome {
    let stdout = match child.stdout.take() {
        Some(s) => s,
        None => {
            return StreamOutcome {
                success: false,
                limit_hit: false,
                thread_id: None,
                error: Some("Codex did not open its output.".into()),
                stderr: String::new(),
            }
        }
    };
    let stderr = child.stderr.take();
    let stderr_task = tokio::spawn(async move {
        let mut buf = String::new();
        if let Some(mut e) = stderr {
            let _ = e.read_to_string(&mut buf).await;
        }
        buf
    });
    let mut out = StreamOutcome {
        success: false,
        limit_hit: false,
        thread_id: None,
        error: None,
        stderr: String::new(),
    };
    let mut lines = BufReader::new(stdout).lines();
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => handle_line(app, job_id, &line, &mut out).await,
            Ok(None) => break,
            Err(_) => break,
        }
    }
    let status = child.wait().await;
    let stderr_text = stderr_task.await.unwrap_or_default();
    out.success = status.map(|s| s.success()).unwrap_or(false) && !out.limit_hit;
    out.stderr = stderr_text;
    out
}

async fn prepare_home(
    state: &AppState,
    job: &Job,
    account_id: &str,
    model: &str,
    effort: &str,
) -> Result<(PathBuf, String), String> {
    let home = job_home(state, &job.id);
    std::fs::create_dir_all(&home)
        .map_err(|e| format!("Could not make the task folder: {e}"))?;
    write_job_config(&home, &job.sandbox, Some(model), Some(effort))?;
    let (auth, email) = {
        let inner = state.inner.lock().await;
        decrypt_account(&inner, account_id)?
    };
    let text = auth.to_json()?;
    let path = home.join("auth.json");
    std::fs::write(&path, &text)
        .map_err(|e| format!("Could not write the task login: {e}"))?;
    Ok((home, email))
}

fn pick_after_limit(
    inner: &Inner,
    failed: &[String],
    preferred: Option<&str>,
) -> Option<String> {
    let candidates: Vec<StoredAccount> = inner
        .vault
        .accounts
        .iter()
        .filter(|a| !failed.iter().any(|f| f == &a.id))
        .cloned()
        .collect();
    let usable: Vec<StoredAccount> = candidates
        .into_iter()
        .filter(|a| is_usable(a, &inner.runtime.limited, now_secs()))
        .collect();
    if usable.is_empty() {
        return None;
    }
    let off_active: Vec<StoredAccount> = usable
        .iter()
        .filter(|a| Some(a.id.as_str()) != inner.vault.active_id.as_deref())
        .cloned()
        .collect();
    let pool = if off_active.is_empty() { usable } else { off_active };
    pick_best(&pool, None, preferred, &inner.runtime.limited, now_secs())
}

async fn run_job(app: AppHandle, job_id: String) {
    let state = app.state::<AppState>();
    let cli = match crate::relay::codex_cli_for_state(&state) {
        Some(c) => c,
        None => {
            set_status(
                &app,
                &job_id,
                "failed",
                Some("Codex was not found on this PC.".into()),
            )
            .await;
            push_event(
                &app,
                &job_id,
                "error",
                "Codex not found".into(),
                "Install the Codex app, then try again.".into(),
            )
            .await;
            finalize(&app, &job_id).await;
            return;
        }
    };
    set_status(&app, &job_id, "running", None).await;
    push_event(
        &app,
        &job_id,
        "info",
        "Task started".into(),
        "Relay runs Codex in a private home and moves it to the next account when one reaches its limit."
            .into(),
    )
    .await;

    let mut failed_accounts: Vec<String> = Vec::new();
    let mut first = true;
    let mut rotations: i64 = 0;

    'attempts: loop {
        if state.runner_cancel.load(Ordering::SeqCst) {
            set_status(&app, &job_id, "cancelled", None).await;
            push_event(&app, &job_id, "info", "Task cancelled".into(), String::new()).await;
            break;
        }
        let job = {
            let inner = state.inner.lock().await;
            match inner.vault.jobs.iter().find(|j| j.id == job_id) {
                Some(j) => j.clone(),
                None => break,
            }
        };
        let Some(account_id) = job.account_id.clone() else {
            set_status(
                &app,
                &job_id,
                "failed",
                Some("No account was assigned.".into()),
            )
            .await;
            break;
        };
        let (model, effort, note) = crate::relay::resolve_job_model(
            &state,
            &account_id,
            job.model.as_deref(),
            job.effort.as_deref(),
        )
        .await;
        if let Some(note) = note {
            push_event(&app, &job_id, "info", "Model".into(), note).await;
        }
        let (home, email) = match prepare_home(&state, &job, &account_id, &model, &effort).await {
            Ok(v) => v,
            Err(e) => {
                set_status(&app, &job_id, "failed", Some(e.clone())).await;
                push_event(&app, &job_id, "error", "Could not start".into(), e).await;
                break;
            }
        };
        {
            let mut inner = state.inner.lock().await;
            if let Some(j) = inner.vault.jobs.iter_mut().find(|j| j.id == job_id) {
                j.account_email = Some(email.clone());
            }
            persist_locked(&state, &inner);
        }
        if first {
            push_event(
                &app,
                &job_id,
                "info",
                format!("Running on {email} · {model}"),
                job.folder.clone(),
            )
            .await;
        }
        let resuming = !first && job.thread_id.is_some();
        let mut cmd = codex_tokio_command(&cli);
        cmd.env("CODEX_HOME", &home)
            .current_dir(&job.folder)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        cmd.arg("exec");
        if resuming {
            cmd.arg("resume")
                .arg(job.thread_id.as_deref().unwrap_or_default());
        }
        cmd.arg("--json").arg("--skip-git-repo-check").arg("--trust");
        if job.sandbox == "full" {
            cmd.arg("--dangerously-bypass-approvals-and-sandbox");
        }
        if resuming {
            cmd.arg(CONTINUE_PROMPT);
        } else {
            cmd.arg(&job.prompt);
        }

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let msg = format!("Codex did not start: {e}");
                set_status(&app, &job_id, "failed", Some(msg.clone())).await;
                push_event(&app, &job_id, "error", "Codex did not start".into(), msg).await;
                break;
            }
        };
        state
            .runner_pid
            .store(child.id().unwrap_or(0), Ordering::SeqCst);
        let outcome = stream_child(&app, &job_id, &mut child).await;
        state.runner_pid.store(0, Ordering::SeqCst);
        sync_job_auth(&state, &job_id, &account_id).await;

        if state.runner_cancel.load(Ordering::SeqCst) {
            set_status(&app, &job_id, "cancelled", None).await;
            push_event(&app, &job_id, "info", "Task cancelled".into(), String::new()).await;
            break;
        }

        if outcome.success {
            set_status(&app, &job_id, "done", None).await;
            push_event(
                &app,
                &job_id,
                "success",
                "Task complete".into(),
                if rotations > 0 {
                    format!("Finished after {rotations} account switch(es).")
                } else {
                    String::new()
                },
            )
            .await;
            break;
        }

        if outcome.limit_hit {
            rotations += 1;
            failed_accounts.push(account_id.clone());
            {
                let mut inner = state.inner.lock().await;
                inner
                    .runtime
                    .limited
                    .insert(account_id.clone(), now_secs() + 300);
                add_activity(
                    &mut inner,
                    "limit",
                    &format!("{email} reached its limit"),
                    &job.title,
                );
                persist_locked(&state, &inner);
            }
            push_event(
                &app,
                &job_id,
                "switch",
                format!("{email} reached its limit"),
                "Looking for the next account with room…".into(),
            )
            .await;

            if rotations > 8 {
                set_status(
                    &app,
                    &job_id,
                    "failed",
                    Some("Used too many accounts for one task.".into()),
                )
                .await;
                break;
            }

            let preferred = {
                let inner = state.inner.lock().await;
                inner.vault.accounts.first().map(|a| a.id.clone())
            };
            let next = {
                let inner = state.inner.lock().await;
                pick_after_limit(&inner, &failed_accounts, preferred.as_deref())
            };
            if let Some(next_id) = next {
                let next_email = {
                    let inner = state.inner.lock().await;
                    inner
                        .vault
                        .accounts
                        .iter()
                        .find(|a| a.id == next_id)
                        .map(|a| a.display_email())
                        .unwrap_or_default()
                };
                set_account(&app, &job_id, &next_id, &next_email, true).await;
                push_event(
                    &app,
                    &job_id,
                    "switch",
                    format!("Now using {next_email}"),
                    "The task continues on this account.".into(),
                )
                .await;
                first = false;
                continue 'attempts;
            }

            // Nothing free: wait for a window to reset.
            set_status(&app, &job_id, "waiting", None).await;
            let reset_hint = {
                let inner = state.inner.lock().await;
                inner
                    .vault
                    .accounts
                    .iter()
                    .filter_map(|a| a.usage.as_ref().and_then(|u| u.next_reset(now_secs())))
                    .min()
                    .map(|t| {
                        let mins = ((t - now_secs()).max(0) + 59) / 60;
                        format!("{mins} min")
                    })
                    .unwrap_or_else(|| "a while".into())
            };
            push_event(
                &app,
                &job_id,
                "info",
                "All accounts are limited".into(),
                format!(
                    "Waiting for a window to reset (soonest in {reset_hint}). The task will continue by itself."
                ),
            )
            .await;
            let mut waited: u64 = 0;
            loop {
                if state.runner_cancel.load(Ordering::SeqCst) {
                    set_status(&app, &job_id, "cancelled", None).await;
                    push_event(&app, &job_id, "info", "Task cancelled".into(), String::new())
                        .await;
                    break 'attempts;
                }
                tokio::time::sleep(Duration::from_secs(30)).await;
                waited += 30;
                refresh_usage(&app, &state, false).await;
                let preferred = {
                    let inner = state.inner.lock().await;
                    inner.vault.accounts.first().map(|a| a.id.clone())
                };
                let next = {
                    let inner = state.inner.lock().await;
                    let mut pool_failed = failed_accounts.clone();
                    pool_failed.retain(|id| {
                        inner
                            .vault
                            .accounts
                            .iter()
                            .find(|a| &a.id == id)
                            .and_then(|a| a.usage.as_ref())
                            .and_then(|u| u.next_reset(now_secs()))
                            .map(|t| t > now_secs())
                            .unwrap_or(true)
                    });
                    pick_after_limit(&inner, &pool_failed, preferred.as_deref())
                };
                if let Some(next_id) = next {
                    let next_email = {
                        let inner = state.inner.lock().await;
                        inner
                            .vault
                            .accounts
                            .iter()
                            .find(|a| a.id == next_id)
                            .map(|a| a.display_email())
                            .unwrap_or_default()
                    };
                    set_account(&app, &job_id, &next_id, &next_email, true).await;
                    push_event(
                        &app,
                        &job_id,
                        "switch",
                        format!("Now using {next_email}"),
                        "An account is free again. The task continues.".into(),
                    )
                    .await;
                    first = false;
                    continue 'attempts;
                }
                if waited > 6 * 3600 {
                    set_status(
                        &app,
                        &job_id,
                        "failed",
                        Some("No account became free within 6 hours.".into()),
                    )
                    .await;
                    break 'attempts;
                }
            }
        }

        let msg = outcome
            .error
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                let tail = outcome.stderr.trim();
                if tail.is_empty() {
                    None
                } else {
                    Some(tail.chars().rev().take(1200).collect::<String>().chars().rev().collect())
                }
            })
            .unwrap_or_else(|| "Codex stopped before the task was done.".to_string());
        {
            let state_ref = &state;
            log(state_ref, "error", &format!("task {job_id} failed: {msg}"));
        }
        push_event(&app, &job_id, "error", "Task failed".into(), msg.clone()).await;
        set_status(&app, &job_id, "failed", Some(msg)).await;
        break;
    }

    let _ = std::fs::remove_file(job_home(&state, &job_id).join("auth.json"));
    finalize(&app, &job_id).await;
}

async fn finalize(app: &AppHandle, job_id: &str) {
    let state = app.state::<AppState>();
    {
        let mut inner = state.inner.lock().await;
        inner.runtime.runner_job = None;
        persist_locked(&state, &inner);
    }
    state.runner_pid.store(0, Ordering::SeqCst);
    state.runner_cancel.store(false, Ordering::SeqCst);
    emit(app).await;
}

/* -------------------------------- commands -------------------------------- */

#[tauri::command]
pub async fn start_task(
    app: AppHandle,
    state: State<'_, AppState>,
    input: TaskInput,
) -> Result<Snapshot, String> {
    let folder = PathBuf::from(input.folder.trim());
    if !folder.is_dir() {
        return Err("Choose a folder that exists.".to_string());
    }
    let prompt = input.prompt.trim().to_string();
    if prompt.is_empty() {
        return Err("Write what Codex should do.".to_string());
    }
    let sandbox = match input.sandbox.as_str() {
        "read_only" | "workspace_write" | "full" => input.sandbox,
        _ => "workspace_write".to_string(),
    };
    let job_id;
    {
        let mut inner = state.inner.lock().await;
        if inner.runtime.runner_job.is_some() {
            return Err("A task is already running. Cancel it or wait for it to finish.".to_string());
        }
        let account_id = crate::relay::pick_for_job(&inner).ok_or_else(|| {
            "No account has room right now. Add one or wait for a reset.".to_string()
        })?;
        let email = inner
            .vault
            .accounts
            .iter()
            .find(|a| a.id == account_id)
            .map(|a| a.display_email())
            .unwrap_or_default();
        let title: String = prompt
            .lines()
            .next()
            .unwrap_or("Task")
            .chars()
            .take(85)
            .collect();
        let job = Job {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            prompt,
            folder: folder.to_string_lossy().to_string(),
            sandbox,
            model: input.model.clone(),
            effort: input.effort.clone(),
            status: "queued".to_string(),
            account_id: Some(account_id),
            account_email: Some(email),
            thread_id: None,
            switches: 0,
            created_at: now_secs(),
            updated_at: now_secs(),
            last_message: None,
            error: None,
            events: vec![JobEvent {
                ts: now_secs(),
                kind: "info".into(),
                title: "Queued".into(),
                detail: "Relay will start Codex in a private home.".into(),
            }],
        };
        job_id = job.id.clone();
        inner.vault.jobs.push(job);
        inner.runtime.runner_job = Some(job_id.clone());
        state.runner_cancel.store(false, Ordering::SeqCst);
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    let app2 = app.clone();
    let id = job_id.clone();
    tauri::async_runtime::spawn(async move {
        run_job(app2, id).await;
    });
    Ok(build_snapshot(&app).await)
}

#[tauri::command]
pub async fn cancel_task(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.runner_cancel.store(true, Ordering::SeqCst);
    let pid = state.runner_pid.load(Ordering::SeqCst);
    if pid != 0 {
        kill_pid(pid);
    }
    let running = {
        let inner = state.inner.lock().await;
        inner.runtime.runner_job.clone()
    };
    if let Some(id) = running {
        push_event(
            &app,
            &id,
            "info",
            "Cancelling…".into(),
            "Codex is stopping.".into(),
        )
        .await;
    }
    Ok(())
}

#[tauri::command]
pub async fn get_job(
    state: State<'_, AppState>,
    job_id: String,
) -> Result<Job, String> {
    let inner = state.inner.lock().await;
    inner
        .vault
        .jobs
        .iter()
        .find(|j| j.id == job_id)
        .cloned()
        .ok_or_else(|| "That task was not found.".to_string())
}

#[tauri::command]
pub async fn clear_jobs(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Snapshot, String> {
    {
        let mut inner = state.inner.lock().await;
        let running = inner.runtime.runner_job.clone();
        inner.vault.jobs.retain(|j| match &running {
            Some(id) => &j.id == id,
            None => {
                j.status == "running" || j.status == "waiting" || j.status == "queued"
            }
        });
        persist_locked(&state, &inner);
    }
    emit(&app).await;
    Ok(build_snapshot(&app).await)
}
