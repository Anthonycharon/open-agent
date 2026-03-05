use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub ai_model: AIModelConfig,
    pub shortcuts: ShortcutConfig,
    pub modules: ModuleConfig,
}

/// AI 模型配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIModelConfig {
    pub base_url: String,
    pub model_name: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

/// 快捷键配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutConfig {
    pub screenshot_ocr: String,
    pub agent_panel: String,
}

/// 模块配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleConfig {
    pub browser_enabled: bool,
    pub search_enabled: bool,
    pub organizer_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ai_model: AIModelConfig {
                base_url: "https://api.openai.com/v1".to_string(),
                model_name: "gpt-4".to_string(),
                temperature: 0.7,
                max_tokens: 2000,
            },
            shortcuts: ShortcutConfig {
                screenshot_ocr: "F4".to_string(),
                agent_panel: "F5".to_string(),
            },
            modules: ModuleConfig {
                browser_enabled: true,
                search_enabled: true,
                organizer_enabled: true,
            },
        }
    }
}

impl AppConfig {
    /// 获取配置文件路径
    fn get_config_path() -> Result<PathBuf> {
        let home = dirs::home_dir().context("无法获取用户主目录")?;
        let config_dir = home.join(".hovertranslate");
        fs::create_dir_all(&config_dir)?;
        Ok(config_dir.join("config.toml"))
    }

    /// 加载配置
    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path()?;

        if !config_path.exists() {
            log::info!("[配置] 配置文件不存在，使用默认配置");
            let default_config = Self::default();
            default_config.save()?;
            return Ok(default_config);
        }

        let content = fs::read_to_string(&config_path)
            .context("读取配置文件失败")?;
        let config: AppConfig = toml::from_str(&content)
            .context("解析配置文件失败")?;

        log::info!("[配置] 配置加载成功");
        Ok(config)
    }

    /// 保存配置
    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path()?;
        let content = toml::to_string_pretty(self)
            .context("序列化配置失败")?;
        fs::write(&config_path, content)
            .context("写入配置文件失败")?;

        log::info!("[配置] 配置保存成功");
        Ok(())
    }
}

