use serde::{Deserialize, Serialize};

/// 模块类型枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ModuleType {
    Browser,
    Search,
    Organizer,
    OCR,
}

/// AI 解析的用户意图
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intent {
    pub module_type: ModuleType,
    pub action: String,
    pub params: serde_json::Value,
    pub confidence: f32,
}

/// 任务状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Running,
    WaitingConfirmation,
    Completed,
    Failed(String),
}

/// 任务定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub input: String,
    pub intent: Option<Intent>,
    pub status: TaskStatus,
    pub created_at: i64,
}

/// 任务执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: String,
    pub success: bool,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

/// AI 消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}
