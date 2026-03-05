use anyhow::Result;
use std::sync::{Arc, Mutex};

use crate::agent::types::{Intent, TaskResult};
use crate::infrastructure::ai_client::AIClient;
use crate::modules::{BrowserModule, SearchModule, OrganizerModule};

/// AI Agent 调度器
pub struct AgentDispatcher {
    ai_client: Arc<AIClient>,
    browser_module: Arc<Mutex<BrowserModule>>,
    search_module: Arc<SearchModule>,
    organizer_module: Arc<OrganizerModule>,
}

impl AgentDispatcher {
    /// 创建新的调度器
    pub fn new(ai_client: Arc<AIClient>) -> Self {
        Self {
            ai_client,
            browser_module: Arc::new(Mutex::new(BrowserModule::new())),
            search_module: Arc::new(SearchModule::new()),
            organizer_module: Arc::new(OrganizerModule::new()),
        }
    }

    /// 调度任务
    pub async fn dispatch(&self, user_input: &str) -> Result<TaskResult> {
        log::info!("[调度器] 开始处理用户输入: {}", user_input);

        // 1. 解析用户意图
        let intent = self.ai_client.parse_intent(user_input).await?;

        // 2. 根据意图路由到对应模块
        let result = self.route_to_module(intent).await?;

        log::info!("[调度器] 任务执行完成");
        Ok(result)
    }

    /// 路由到对应模块
    async fn route_to_module(&self, intent: Intent) -> Result<TaskResult> {
        use crate::agent::types::ModuleType;

        match intent.module_type {
            ModuleType::Browser => {
                self.handle_browser_action(intent).await
            }
            ModuleType::Search => {
                self.handle_search_action(intent).await
            }
            ModuleType::Organizer => {
                self.handle_organizer_action(intent).await
            }
            ModuleType::OCR => {
                // TODO: 调用现有 OCR 模块
                Ok(TaskResult {
                    task_id: uuid::Uuid::new_v4().to_string(),
                    success: true,
                    message: "OCR 模块".to_string(),
                    data: Some(intent.params),
                })
            }
            ModuleType::Chat => {
                self.handle_chat_action(intent).await
            }
        }
    }

    /// 处理浏览器操作
    async fn handle_browser_action(&self, intent: Intent) -> Result<TaskResult> {
        let task_id = uuid::Uuid::new_v4().to_string();

        let mut browser = self.browser_module.lock().unwrap();

        match intent.action.as_str() {
            "navigate" => {
                let url = match intent.params.get("url").and_then(|v| v.as_str()) {
                    Some(u) => u,
                    None => {
                        return Ok(TaskResult {
                            task_id,
                            success: false,
                            message: "请告诉我要打开哪个网址，例如：\"打开百度\" 或 \"打开 https://www.baidu.com\"".to_string(),
                            data: Some(intent.params),
                        });
                    }
                };

                browser.navigate(url)?;

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("已打开页面: {}", url),
                    data: Some(intent.params),
                })
            }
            "login" => {
                let site = match intent.params.get("site").and_then(|v| v.as_str()) {
                    Some(s) => s,
                    None => {
                        return Ok(TaskResult {
                            task_id,
                            success: false,
                            message: "请告诉我要登录哪个网站，例如：\"登录百度，用户名是xxx，密码是xxx\"".to_string(),
                            data: Some(intent.params),
                        });
                    }
                };

                let username = match intent.params.get("username").and_then(|v| v.as_str()) {
                    Some(u) => u,
                    None => {
                        return Ok(TaskResult {
                            task_id,
                            success: false,
                            message: "请提供登录用户名".to_string(),
                            data: Some(intent.params),
                        });
                    }
                };

                let password = match intent.params.get("password").and_then(|v| v.as_str()) {
                    Some(p) => p,
                    None => {
                        return Ok(TaskResult {
                            task_id,
                            success: false,
                            message: "请提供登录密码".to_string(),
                            data: Some(intent.params),
                        });
                    }
                };

                let credentials = crate::modules::Credentials {
                    username: username.to_string(),
                    password: password.to_string(),
                };

                browser.auto_login(site, &credentials)?;

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("已登录: {}", site),
                    data: Some(intent.params),
                })
            }
            _ => {
                Ok(TaskResult {
                    task_id,
                    success: false,
                    message: format!("不支持的浏览器操作: {}", intent.action),
                    data: Some(intent.params),
                })
            }
        }
    }

    /// 处理搜索操作
    async fn handle_search_action(&self, intent: Intent) -> Result<TaskResult> {
        let task_id = uuid::Uuid::new_v4().to_string();

        match intent.action.as_str() {
            "search_files" => {
                let query = match intent.params.get("query").and_then(|v| v.as_str()) {
                    Some(q) => q,
                    None => {
                        return Ok(TaskResult {
                            task_id,
                            success: false,
                            message: "抱歉，我没有理解您要搜索什么。请明确告诉我搜索关键词，例如：\"搜索桌面上的 PDF 文件\"".to_string(),
                            data: Some(intent.params),
                        });
                    }
                };

                let path = intent.params.get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".");

                let results = self.search_module.search_files(query, path)?;

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("找到 {} 个文件", results.len()),
                    data: Some(serde_json::to_value(results)?),
                })
            }
            "search_content" => {
                let query = match intent.params.get("query").and_then(|v| v.as_str()) {
                    Some(q) => q,
                    None => {
                        return Ok(TaskResult {
                            task_id,
                            success: false,
                            message: "请告诉我要搜索的内容关键词".to_string(),
                            data: Some(intent.params),
                        });
                    }
                };

                let path = intent.params.get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".");

                let results = self.search_module.search_content(query, path)?;

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("找到 {} 个匹配内容", results.len()),
                    data: Some(serde_json::to_value(results)?),
                })
            }
            "web_search" => {
                let query = match intent.params.get("query").and_then(|v| v.as_str()) {
                    Some(q) => q,
                    None => {
                        return Ok(TaskResult {
                            task_id,
                            success: false,
                            message: "请告诉我要搜索什么内容".to_string(),
                            data: Some(intent.params),
                        });
                    }
                };

                let engine_str = intent.params.get("engine")
                    .and_then(|v| v.as_str())
                    .unwrap_or("baidu");

                let engine = match engine_str.to_lowercase().as_str() {
                    "google" => crate::modules::SearchEngine::Google,
                    "bing" => crate::modules::SearchEngine::Bing,
                    _ => crate::modules::SearchEngine::Baidu,
                };

                let results = self.search_module.web_search(query, engine).await?;

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("找到 {} 个网络搜索结果", results.len()),
                    data: Some(serde_json::to_value(results)?),
                })
            }
            _ => {
                Ok(TaskResult {
                    task_id,
                    success: false,
                    message: format!("不支持的搜索操作: {}", intent.action),
                    data: Some(intent.params),
                })
            }
        }
    }

    /// 处理整理模块操作
    async fn handle_organizer_action(&self, intent: Intent) -> Result<TaskResult> {
        let task_id = uuid::Uuid::new_v4().to_string();

        match intent.action.as_str() {
            "organize_by_type" => {
                let path = intent.params["path"]
                    .as_str()
                    .ok_or_else(|| anyhow::anyhow!("缺少 path 参数"))?;

                let recursive = intent.params["recursive"]
                    .as_bool()
                    .unwrap_or(false);

                let results = self.organizer_module.organize_by_type(path, recursive)?;

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("按类型分类完成，共 {} 个分类", results.len()),
                    data: Some(serde_json::to_value(results)?),
                })
            }
            "organize_by_date" => {
                let path = intent.params["path"]
                    .as_str()
                    .ok_or_else(|| anyhow::anyhow!("缺少 path 参数"))?;

                let by_created = intent.params["by_created"]
                    .as_bool()
                    .unwrap_or(false);

                let results = self.organizer_module.organize_by_date(path, by_created)?;

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("按日期整理完成，共 {} 个时间段", results.len()),
                    data: Some(serde_json::to_value(results)?),
                })
            }
            "find_duplicates" => {
                let path = intent.params["path"]
                    .as_str()
                    .ok_or_else(|| anyhow::anyhow!("缺少 path 参数"))?;

                let recursive = intent.params["recursive"]
                    .as_bool()
                    .unwrap_or(false);

                let min_size = intent.params["min_size"]
                    .as_u64()
                    .unwrap_or(1024); // 默认 1KB

                let results = self.organizer_module.find_duplicates(path, recursive, min_size)?;

                let total_duplicates: usize = results.iter().map(|g| g.duplicate_count).sum();

                Ok(TaskResult {
                    task_id,
                    success: true,
                    message: format!("找到 {} 组重复文件，共 {} 个重复项", results.len(), total_duplicates),
                    data: Some(serde_json::to_value(results)?),
                })
            }
            _ => {
                Ok(TaskResult {
                    task_id,
                    success: false,
                    message: format!("不支持的整理操作: {}", intent.action),
                    data: Some(intent.params),
                })
            }
        }
    }

    /// 处理聊天对话
    async fn handle_chat_action(&self, intent: Intent) -> Result<TaskResult> {
        let task_id = uuid::Uuid::new_v4().to_string();

        // 根据不同的聊天动作返回相应的回复
        let message = match intent.action.as_str() {
            "greeting" => "你好！我是你的智能助理。我可以帮你：\n• 打开网页和自动登录\n• 搜索文件和网络内容\n• 整理桌面文件\n• OCR 文字识别\n\n有什么我可以帮你的吗？",
            _ => "我明白了。有什么我可以帮你的吗？",
        };

        Ok(TaskResult {
            task_id,
            success: true,
            message: message.to_string(),
            data: Some(intent.params),
        })
    }
}

