use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::json;
use std::time::Duration;

use crate::agent::types::{Intent, Message};
use crate::infrastructure::config::AIModelConfig;

/// AI 客户端
pub struct AIClient {
    client: Client,
    config: AIModelConfig,
    api_key: String,
}

impl AIClient {
    /// 创建新的 AI 客户端
    pub fn new(config: AIModelConfig, api_key: String) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("创建 HTTP 客户端失败")?;

        Ok(Self {
            client,
            config,
            api_key,
        })
    }

    /// 调用 Chat API
    pub async fn chat(&self, messages: Vec<Message>) -> Result<String> {
        let url = format!("{}/chat/completions", self.config.base_url);

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&json!({
                "model": self.config.model_name,
                "messages": messages,
                "temperature": self.config.temperature,
                "max_tokens": self.config.max_tokens,
            }))
            .send()
            .await
            .context("发送请求失败")?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("API 请求失败 [{}]: {}", status, error_text);
        }

        let response_json: serde_json::Value = response
            .json()
            .await
            .context("解析响应失败")?;

        let content = response_json["choices"][0]["message"]["content"]
            .as_str()
            .context("响应格式错误")?
            .to_string();

        Ok(content)
    }

    /// 解析用户意图
    pub async fn parse_intent(&self, user_input: &str) -> Result<Intent> {
        let system_prompt = r#"你是一个智能助理的意图解析器。根据用户输入，判断用户想要使用哪个功能模块，并提取所需参数。

可用模块：
- browser: 浏览器自动化
  * navigate: 打开网页，需要参数 {"url": "网址"}
  * login: 登录网站，需要参数 {"site": "网站名", "username": "用户名", "password": "密码"}
  
- search: 内容搜索
  * search_files: 搜索文件，需要参数 {"query": "搜索关键词", "path": "搜索路径（可选，默认为当前目录）"}
  * search_content: 搜索文件内容，需要参数 {"query": "搜索关键词", "path": "搜索路径（可选）"}
  * web_search: 网络搜索，需要参数 {"query": "搜索关键词", "engine": "搜索引擎（可选，默认baidu）"}
  
- organizer: 桌面整理
  * organize_by_type: 按类型整理，需要参数 {"path": "目录路径", "recursive": true/false}
  * organize_by_date: 按日期整理，需要参数 {"path": "目录路径", "by_created": true/false}
  * find_duplicates: 查找重复文件，需要参数 {"path": "目录路径", "recursive": true/false, "min_size": 最小文件大小}
  
- ocr: OCR 识别（截图识别文字）

- chat: 一般对话（问候、闲聊、问答等不需要特定功能的交互）

请以 JSON 格式返回，包含以下字段：
{
  "module_type": "模块类型",
  "action": "具体动作",
  "params": {必需参数},
  "confidence": 置信度（0-1）
}

重要：必须从用户输入中提取所有必需的参数！

示例：
用户输入："帮我打开百度"
返回：{"module_type": "browser", "action": "navigate", "params": {"url": "https://www.baidu.com"}, "confidence": 0.95}

用户输入："搜索桌面上的 PDF 文件"
返回：{"module_type": "search", "action": "search_files", "params": {"query": "*.pdf", "path": "Desktop"}, "confidence": 0.9}

用户输入："搜索claude教程"
返回：{"module_type": "search", "action": "web_search", "params": {"query": "claude教程", "engine": "baidu"}, "confidence": 0.9}

用户输入："你好"
返回：{"module_type": "chat", "action": "greeting", "params": {}, "confidence": 0.95}
"#;

        let messages = vec![
            Message {
                role: "system".to_string(),
                content: system_prompt.to_string(),
            },
            Message {
                role: "user".to_string(),
                content: user_input.to_string(),
            },
        ];

        let response = self.chat(messages).await?;

        // 尝试从响应中提取 JSON
        let json_str = if let Some(start) = response.find('{') {
            if let Some(end) = response.rfind('}') {
                &response[start..=end]
            } else {
                &response
            }
        } else {
            &response
        };

        let intent: Intent = serde_json::from_str(json_str)
            .context(format!("解析意图失败，AI 响应: {}", response))?;

        log::info!("[AI] 意图解析成功: {:?}", intent.module_type);
        Ok(intent)
    }
}

