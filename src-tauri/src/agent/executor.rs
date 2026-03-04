use anyhow::Result;
use std::sync::Arc;

use crate::agent::dispatcher::AgentDispatcher;
use crate::agent::types::{Task, TaskResult, TaskStatus};

/// 任务执行器
pub struct TaskExecutor {
    dispatcher: Arc<AgentDispatcher>,
}

impl TaskExecutor {
    /// 创建新的执行器
    pub fn new(dispatcher: Arc<AgentDispatcher>) -> Self {
        Self { dispatcher }
    }

    /// 执行任务（带确认机制）
    pub async fn execute_with_confirmation(&self, mut task: Task) -> Result<TaskResult> {
        log::info!("[执行器] 开始执行任务: {}", task.id);

        // 1. 检查是否需要确认
        if self.requires_confirmation(&task) {
            task.status = TaskStatus::WaitingConfirmation;
            log::info!("[执行器] 任务需要用户确认");
            // TODO: 发送确认请求到前端
            // 这里暂时直接执行
        }

        // 2. 更新状态为运行中
        task.status = TaskStatus::Running;

        // 3. 执行任务
        let result = self.dispatcher.dispatch(&task.input).await;

        // 4. 更新状态
        match &result {
            Ok(_) => {
                task.status = TaskStatus::Completed;
                log::info!("[执行器] 任务执行成功: {}", task.id);
            }
            Err(e) => {
                task.status = TaskStatus::Failed(e.to_string());
                log::error!("[执行器] 任务执行失败: {}", e);
            }
        }

        result
    }

    /// 判断是否需要确认
    fn requires_confirmation(&self, task: &Task) -> bool {
        // 根据任务类型判断是否需要确认
        if let Some(intent) = &task.intent {
            use crate::agent::types::ModuleType;
            match intent.module_type {
                ModuleType::Browser => {
                    // 浏览器操作可能需要确认（如登录）
                    intent.action.contains("login") || intent.action.contains("submit")
                }
                ModuleType::Organizer => {
                    // 文件操作需要确认
                    true
                }
                _ => false,
            }
        } else {
            false
        }
    }
}
