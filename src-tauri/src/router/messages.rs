//! 前端助手（便签）消息 API
//! 数据持久化到用户配置目录的 assistant_messages.json，重启不丢失；
//! 所有访问同一服务器的电脑/标签页共享同一份数据（单一数据源）

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use super::RouterState;

/// 单条消息
#[derive(Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub text: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 共享消息状态：内存 Vec + JSON 文件持久化
#[derive(Clone)]
pub struct MessagesState {
    inner: Arc<Mutex<Vec<Message>>>,
    path: std::path::PathBuf,
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl MessagesState {
    /// 从持久化文件加载；文件不存在或损坏则为空列表
    pub fn load() -> Self {
        let path = crate::paths::messages_path().unwrap_or_else(|_| {
            std::env::current_dir().unwrap_or_default().join("assistant_messages.json")
        });
        let list = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<Message>>(&s).ok())
            .unwrap_or_default();
        Self { inner: Arc::new(Mutex::new(list)), path }
    }

    fn persist(&self, list: &[Message]) {
        if let Ok(json) = serde_json::to_string_pretty(list) {
            let _ = std::fs::write(&self.path, json);
        }
    }

    pub fn list(&self) -> Vec<Message> {
        self.inner.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn create(&self, text: String) -> Message {
        let msg = Message {
            id: uuid::Uuid::new_v4().to_string(),
            text,
            created_at: now_millis(),
            updated_at: now_millis(),
        };
        let mut g = self.inner.lock().unwrap();
        g.push(msg.clone());
        self.persist(&g);
        msg
    }

    pub fn update(&self, id: &str, text: String) -> Option<Message> {
        let mut g = self.inner.lock().unwrap();
        let found = g.iter_mut().find(|m| m.id == id)?;
        found.text = text;
        found.updated_at = now_millis();
        let cloned = found.clone();
        self.persist(&g);
        Some(cloned)
    }

    pub fn delete(&self, id: &str) -> bool {
        let mut g = self.inner.lock().unwrap();
        let before = g.len();
        g.retain(|m| m.id != id);
        let removed = g.len() != before;
        if removed {
            self.persist(&g);
        }
        removed
    }
}

#[derive(Deserialize)]
pub struct CreateReq { pub text: String }

#[derive(Deserialize)]
pub struct UpdateReq { pub text: String }

/// GET /api/assistant/messages
pub async fn list_messages(State(s): State<RouterState>) -> Json<Vec<Message>> {
    Json(s.messages.list())
}

/// POST /api/assistant/messages
pub async fn create_message(
    State(s): State<RouterState>,
    Json(body): Json<CreateReq>,
) -> Json<Message> {
    Json(s.messages.create(body.text.trim().to_string()))
}

/// PUT /api/assistant/messages/:id
pub async fn update_message(
    State(s): State<RouterState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateReq>,
) -> Json<serde_json::Value> {
    match s.messages.update(&id, body.text.trim().to_string()) {
        Some(m) => Json(serde_json::to_value(m).unwrap()),
        None => Json(serde_json::json!({ "error": "not found" })),
    }
}

/// DELETE /api/assistant/messages/:id
pub async fn delete_message(
    State(s): State<RouterState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let removed = s.messages.delete(&id);
    Json(serde_json::json!({ "ok": removed }))
}