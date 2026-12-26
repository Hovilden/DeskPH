//! Cliente mínimo de OBS WebSocket v5.
//!
//! Se conecta solo cuando hace falta (poll cada 3 s o una acción), se
//! autentica con SHA-256 + base64 y cierra la conexión. No requiere plugins
//! adicionales en el PC más allá de activar el servidor WebSocket de OBS.

use crate::config::ObsConfig;
use crate::state::SharedState;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::net::TcpStream;
use std::time::Duration;
use tungstenite::{client, Message};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsStatus {
    pub connected: bool,
    pub error: String,
    pub scenes: Vec<String>,
    pub current_scene: String,
    pub streaming: bool,
    pub recording: bool,
    pub virtual_cam: bool,
    pub audio_inputs: Vec<ObsAudioInput>,
    pub scene_items: Vec<ObsSceneItem>,
    pub version: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsAudioInput {
    pub name: String,
    pub muted: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObsSceneItem {
    pub name: String,
    pub enabled: bool,
}

struct Client {
    ws: tungstenite::WebSocket<TcpStream>,
    counter: u64,
}

impl Client {
    fn connect(cfg: &ObsConfig) -> Result<Self, String> {
        let host = cfg.host.trim();
        if host.is_empty() {
            return Err("Host de OBS vacío".into());
        }
        let stream = TcpStream::connect((host, cfg.port)).map_err(|e| e.to_string())?;
        stream
            .set_read_timeout(Some(Duration::from_secs(4)))
            .map_err(|e| e.to_string())?;
        stream
            .set_write_timeout(Some(Duration::from_secs(4)))
            .map_err(|e| e.to_string())?;
        let request = format!("ws://{host}:{}/", cfg.port);
        let (mut ws, _) = client(request.as_str(), stream).map_err(|e| e.to_string())?;

        let hello = read_json(&mut ws)?;
        if hello.get("op").and_then(Value::as_i64) != Some(0) {
            return Err("OBS no envió el saludo inicial".into());
        }
        let data = hello.get("d").cloned().unwrap_or_else(|| json!({}));
        let mut identify = json!({
            "op": 1,
            "d": { "rpcVersion": 1, "eventSubscriptions": 0 }
        });
        if let Some(auth) = data.get("authentication") {
            let salt = auth.get("salt").and_then(Value::as_str).unwrap_or_default();
            let challenge = auth
                .get("challenge")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mut hasher = Sha256::new();
            hasher.update(cfg.password.as_bytes());
            hasher.update(salt.as_bytes());
            let secret = base64::engine::general_purpose::STANDARD.encode(hasher.finalize());
            let mut hasher = Sha256::new();
            hasher.update(secret.as_bytes());
            hasher.update(challenge.as_bytes());
            let auth = base64::engine::general_purpose::STANDARD.encode(hasher.finalize());
            identify["d"]["authentication"] = json!(auth);
        }
        ws.send(Message::text(identify.to_string()))
            .map_err(|e| e.to_string())?;
        loop {
            let msg = read_json(&mut ws)?;
            match msg.get("op").and_then(Value::as_i64) {
                Some(2) => break,
                Some(9) => {
                    let reason = msg
                        .get("d")
                        .and_then(|d| d.get("error"))
                        .and_then(Value::as_str)
                        .unwrap_or("Autenticación OBS rechazada");
                    return Err(reason.to_string());
                }
                _ => {}
            }
        }
        Ok(Self { ws, counter: 0 })
    }

    fn request(&mut self, request_type: &str, data: Option<Value>) -> Result<Value, String> {
        self.counter += 1;
        let request_id = format!("deskph-{}", self.counter);
        let mut d = json!({
            "requestType": request_type,
            "requestId": request_id,
        });
        if let Some(data) = data {
            d["requestData"] = data;
        }
        let payload = json!({ "op": 6, "d": d });
        self.ws
            .send(Message::text(payload.to_string()))
            .map_err(|e| e.to_string())?;
        loop {
            let msg = read_json(&mut self.ws)?;
            if msg.get("op").and_then(Value::as_i64) != Some(7) {
                continue;
            }
            let response = msg.get("d").cloned().unwrap_or_else(|| json!({}));
            if response.get("requestId").and_then(Value::as_str) != Some(request_id.as_str()) {
                continue;
            }
            let status = response
                .get("requestStatus")
                .cloned()
                .unwrap_or_else(|| json!({}));
            if status.get("result").and_then(Value::as_bool) == Some(false) {
                let comment = status
                    .get("comment")
                    .and_then(Value::as_str)
                    .unwrap_or("OBS rechazó la petición");
                return Err(comment.to_string());
            }
            return Ok(response
                .get("responseData")
                .cloned()
                .unwrap_or_else(|| json!({})));
        }
    }

    fn close(mut self) {
        let _ = self.ws.close(None);
        let _ = self.ws.flush();
    }
}

fn read_json(ws: &mut tungstenite::WebSocket<TcpStream>) -> Result<Value, String> {
    loop {
        let message = ws.read().map_err(|e| e.to_string())?;
        match message {
            Message::Text(text) => {
                return serde_json::from_str(text.as_str()).map_err(|e| e.to_string())
            }
            Message::Binary(bytes) => {
                return serde_json::from_slice(&bytes).map_err(|e| e.to_string())
            }
            Message::Ping(payload) => {
                let _ = ws.send(Message::Pong(payload));
            }
            Message::Close(_) => return Err("OBS cerró la conexión".into()),
            _ => {}
        }
    }
}

fn bool_field(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn poll(cfg: &ObsConfig) -> ObsStatus {
    let mut status = ObsStatus::default();
    if !cfg.enabled {
        return status;
    }
    let result = (|| -> Result<(), String> {
        let mut client = Client::connect(cfg)?;
        let version = client.request("GetVersion", None)?;
        status.version = version
            .get("obsVersion")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let scenes = client.request("GetSceneList", None)?;
        status.current_scene = scenes
            .get("currentProgramSceneName")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        status.scenes = scenes
            .get("scenes")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|scene| scene.get("sceneName").and_then(Value::as_str))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let stream = client.request("GetStreamStatus", None);
        status.streaming = stream
            .as_ref()
            .map(|value| bool_field(value, "outputActive"))
            .unwrap_or(false);
        let record = client.request("GetRecordStatus", None);
        status.recording = record
            .as_ref()
            .map(|value| bool_field(value, "outputActive"))
            .unwrap_or(false);
        let cam = client.request("GetVirtualCamStatus", None);
        status.virtual_cam = cam
            .as_ref()
            .map(|value| bool_field(value, "outputActive"))
            .unwrap_or(false);

        if let Ok(inputs) = client.request("GetInputList", None) {
            if let Some(list) = inputs.get("inputs").and_then(Value::as_array) {
                for input in list {
                    let Some(name) = input.get("inputName").and_then(Value::as_str) else {
                        continue;
                    };
                    let Ok(mute) =
                        client.request("GetInputMute", Some(json!({ "inputName": name })))
                    else {
                        continue;
                    };
                    if let Some(muted) = mute.get("inputMuted").and_then(Value::as_bool) {
                        status.audio_inputs.push(ObsAudioInput {
                            name: name.to_string(),
                            muted,
                        });
                    }
                }
            }
        }

        if !status.current_scene.is_empty() {
            if let Ok(items) = client.request(
                "GetSceneItemList",
                Some(json!({ "sceneName": status.current_scene })),
            ) {
                if let Some(list) = items.get("sceneItems").and_then(Value::as_array) {
                    for item in list {
                        let Some(name) = item.get("sourceName").and_then(Value::as_str) else {
                            continue;
                        };
                        status.scene_items.push(ObsSceneItem {
                            name: name.to_string(),
                            enabled: item
                                .get("sceneItemEnabled")
                                .and_then(Value::as_bool)
                                .unwrap_or(true),
                        });
                    }
                }
            }
        }
        client.close();
        Ok(())
    })();
    match result {
        Ok(()) => {
            status.connected = true;
        }
        Err(error) => {
            status.connected = false;
            status.error = error;
        }
    }
    status
}

pub fn action(cfg: &ObsConfig, request_type: &str, data: Option<Value>) -> Result<(), String> {
    if !cfg.enabled {
        return Err("OBS está desactivado".into());
    }
    let mut client = Client::connect(cfg)?;
    client.request(request_type, data)?;
    client.close();
    Ok(())
}

pub fn next_scene(cfg: &ObsConfig) -> Result<(), String> {
    if !cfg.enabled {
        return Err("OBS está desactivado".into());
    }
    let mut client = Client::connect(cfg)?;
    let data = client.request("GetSceneList", None)?;
    let current = data
        .get("currentProgramSceneName")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let scenes: Vec<String> = data
        .get("scenes")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|scene| scene.get("sceneName").and_then(Value::as_str))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if scenes.is_empty() {
        return Err("OBS no tiene escenas".into());
    }
    let index = scenes.iter().position(|scene| scene == current).unwrap_or(0);
    let next = &scenes[(index + 1) % scenes.len()];
    client.request(
        "SetCurrentProgramScene",
        Some(json!({ "sceneName": next })),
    )?;
    client.close();
    Ok(())
}

pub fn toggle_input_mute(cfg: &ObsConfig, input: &str) -> Result<(), String> {
    if input.trim().is_empty() {
        return Err("Elige una fuente de audio".into());
    }
    action(
        cfg,
        "ToggleInputMute",
        Some(json!({ "inputName": input.trim() })),
    )
}

pub fn toggle_scene_item(cfg: &ObsConfig, source: &str) -> Result<(), String> {
    if source.trim().is_empty() {
        return Err("Elige una fuente".into());
    }
    if !cfg.enabled {
        return Err("OBS está desactivado".into());
    }
    let mut client = Client::connect(cfg)?;
    let scenes = client.request("GetSceneList", None)?;
    let scene = scenes
        .get("currentProgramSceneName")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if scene.is_empty() {
        return Err("OBS no tiene una escena activa".into());
    }
    let items = client.request(
        "GetSceneItemList",
        Some(json!({ "sceneName": scene })),
    )?;
    let item = items
        .get("sceneItems")
        .and_then(Value::as_array)
        .and_then(|list| {
            list.iter()
                .find(|item| item.get("sourceName").and_then(Value::as_str) == Some(source.trim()))
        })
        .ok_or_else(|| format!("La fuente {source} no está en la escena actual"))?;
    let id = item
        .get("sceneItemId")
        .and_then(Value::as_i64)
        .ok_or_else(|| "OBS no devolvió el id de la fuente".to_string())?;
    let enabled = item
        .get("sceneItemEnabled")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    client.request(
        "SetSceneItemEnabled",
        Some(json!({
            "sceneName": scene,
            "sceneItemId": id,
            "sceneItemEnabled": !enabled,
        })),
    )?;
    client.close();
    Ok(())
}

pub fn spawn(shared: SharedState) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(3));
        let cfg = shared
            .lock()
            .map(|guard| guard.config.obs.clone())
            .unwrap_or_default();
        if !cfg.enabled {
            continue;
        }
        let status = poll(&cfg);
        if let Ok(mut guard) = shared.lock() {
            guard.obs = status;
        }
    });
}

