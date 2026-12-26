//! Detección de sesiones locales de agentes de programación.

use crate::telemetry::{AgentInfo, OpenCodeStatus, Tokens};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use sysinfo::System;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn mtime(path: &Path) -> Option<u64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    Some(
        modified
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0),
    )
}

fn newest_file(dir: &Path, extension: &str, depth: usize) -> Option<PathBuf> {
    if depth == 0 || !dir.is_dir() {
        return None;
    }
    let mut best: Option<(u64, PathBuf)> = None;
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(candidate) = newest_file(&path, extension, depth - 1) {
                let stamp = mtime(&candidate).unwrap_or(0);
                if best.as_ref().map(|(s, _)| stamp > *s).unwrap_or(true) {
                    best = Some((stamp, candidate));
                }
            }
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case(extension))
            .unwrap_or(false)
        {
            let stamp = mtime(&path).unwrap_or(0);
            if best.as_ref().map(|(s, _)| stamp > *s).unwrap_or(true) {
                best = Some((stamp, path));
            }
        }
    }
    best.map(|(_, path)| path)
}

fn read_tail(path: &Path, max_bytes: u64) -> String {
    let Ok(mut file) = File::open(path) else {
        return String::new();
    };
    let Ok(len) = file.metadata().map(|m| m.len()) else {
        return String::new();
    };
    let start = len.saturating_sub(max_bytes);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut bytes = Vec::new();
    let _ = file.take(max_bytes).read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).to_string()
}

fn user_home() -> Option<PathBuf> {
    dirs::home_dir()
}

fn active(stamp: Option<u64>) -> bool {
    stamp.map(|s| now_ms().saturating_sub(s) < 10 * 60_000).unwrap_or(false)
}

fn project_title(path: &Path) -> String {
    path.parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().replace('-', " / "))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Sesión".into())
}

fn claude() -> AgentInfo {
    let Some(home) = user_home() else {
        return missing("claude", "Claude Code", "No se encontró el perfil");
    };
    let root = home.join(".claude").join("projects");
    if !root.is_dir() {
        return missing("claude", "Claude Code", "No instalado o sin sesiones");
    }
    let Some(file) = newest_file(&root, "jsonl", 4) else {
        return AgentInfo {
            id: "claude".into(),
            name: "Claude Code".into(),
            ok: true,
            ..Default::default()
        };
    };
    let stamp = mtime(&file);
    let text = read_tail(&file, 192 * 1024);
    let mut model: Option<String> = None;
    let mut tokens = Tokens::default();
    let mut title: Option<String> = None;
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if let Some(m) = value
            .get("message")
            .and_then(|message| message.get("model"))
            .and_then(|model| model.as_str())
            .or_else(|| value.get("model").and_then(|model| model.as_str()))
        {
            model = Some(m.to_string());
        }
        if let Some(usage) = value
            .get("message")
            .and_then(|message| message.get("usage"))
            .or_else(|| value.get("usage"))
        {
            tokens.input = tokens.input.max(
                usage
                    .get("input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0),
            );
            tokens.output = tokens.output.max(
                usage
                    .get("output_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0),
            );
            tokens.cache_read = tokens.cache_read.max(
                usage
                    .get("cache_read_input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0),
            );
            tokens.cache_write = tokens.cache_write.max(
                usage
                    .get("cache_creation_input_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0),
            );
        }
        if title.is_none() {
            if let Some(cwd) = value
                .get("cwd")
                .and_then(|v| v.as_str())
                .or_else(|| value.get("projectPath").and_then(|v| v.as_str()))
            {
                title = Path::new(cwd).file_name().map(|n| n.to_string_lossy().to_string());
            }
        }
    }
    AgentInfo {
        id: "claude".into(),
        name: "Claude Code".into(),
        ok: true,
        active: active(stamp),
        title: title.or_else(|| Some(project_title(&file))),
        model,
        tokens,
        updated: stamp,
        error: None,
        ..Default::default()
    }
}

fn codex() -> AgentInfo {
    let Some(home) = user_home() else {
        return missing("codex", "Codex", "No se encontró el perfil");
    };
    let root = home.join(".codex").join("sessions");
    if !root.is_dir() {
        return missing("codex", "Codex", "No instalado o sin sesiones");
    }
    let Some(file) = newest_file(&root, "jsonl", 5) else {
        return AgentInfo {
            id: "codex".into(),
            name: "Codex".into(),
            ok: true,
            ..Default::default()
        };
    };
    let stamp = mtime(&file);
    let text = read_tail(&file, 192 * 1024);
    let mut model: Option<String> = None;
    let mut tokens = Tokens::default();
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if let Some(m) = value
            .get("model")
            .and_then(|v| v.as_str())
            .or_else(|| value.get("model_name").and_then(|v| v.as_str()))
        {
            model = Some(m.to_string());
        }
        if let Some(usage) = value
            .get("total_token_usage")
            .or_else(|| value.get("usage"))
            .or_else(|| value.get("info").and_then(|info| info.get("total_token_usage")))
        {
            tokens.input = usage
                .get("input_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(tokens.input);
            tokens.output = usage
                .get("output_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(tokens.output);
            tokens.cache_read = usage
                .get("cached_input_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(tokens.cache_read);
        }
    }
    AgentInfo {
        id: "codex".into(),
        name: "Codex".into(),
        ok: true,
        active: active(stamp),
        title: Some(project_title(&file)),
        model,
        tokens,
        updated: stamp,
        error: None,
        ..Default::default()
    }
}

fn antigravity(sys: &System) -> AgentInfo {
    let running = sys.processes().values().any(|process| {
        let name = process.name().to_string_lossy().to_lowercase();
        name.contains("antigravity") || name.contains("jetski")
    });
    let installed = user_home()
        .map(|home| {
            home.join(".antigravity").is_dir()
                || home.join(".antigravity-ide").is_dir()
                || home.join(".config").join("antigravity").is_dir()
                || home.join("AppData").join("Roaming").join("Antigravity").is_dir()
        })
        .unwrap_or(false);
    AgentInfo {
        id: "antigravity".into(),
        name: "Antigravity".into(),
        ok: running || installed,
        active: running,
        title: Some(if running {
            "Sesión en ejecución".into()
        } else {
            "Sin sesión activa".into()
        }),
        model: None,
        tokens: Tokens::default(),
        updated: Some(now_ms()),
        error: if running || installed {
            None
        } else {
            Some("No detectado".into())
        },
        ..Default::default()
    }
}

fn missing(id: &str, name: &str, error: &str) -> AgentInfo {
    AgentInfo {
        id: id.into(),
        name: name.into(),
        ok: false,
        error: Some(error.into()),
        ..Default::default()
    }
}

fn from_opencode(opencode: &OpenCodeStatus) -> AgentInfo {
    AgentInfo {
        id: "opencode".into(),
        name: "OpenCode".into(),
        ok: opencode.ok,
        active: opencode.active,
        title: opencode.title.clone(),
        model: opencode.model.clone(),
        tokens: opencode.tokens.clone(),
        updated: opencode.updated,
        error: opencode.error.clone(),
        ..Default::default()
    }
}

/// Devuelve siempre los cuatro proveedores (con `ok=false` si no están).
pub fn collect(sys: &System, opencode: &OpenCodeStatus) -> Vec<AgentInfo> {
    vec![
        from_opencode(opencode),
        claude(),
        codex(),
        antigravity(sys),
    ]
}
