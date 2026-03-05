//! HoverTranslate 应用入口
//!
//! 主要功能：
//! - 全局 F4 快捷键触发截图
//! - 截图后自动执行单词级 OCR 识别
//! - 在 tooltip 浮窗显示鼠标悬停的英文单词
//! - AI Agent 个人助理功能

mod ocr;
mod screenshot;
mod agent;
mod infrastructure;
mod modules;
mod utils;

use screenshot::ScreenshotResult;
use std::sync::{Arc, Mutex};

#[cfg(target_os = "windows")]
use tauri::Manager;

// ============================================================================
// Agent 状态管理
// ============================================================================

/// Agent 全局状态
struct AgentState {
    config: Arc<Mutex<infrastructure::config::AppConfig>>,
    executor: Arc<Mutex<Arc<agent::executor::TaskExecutor>>>,
}


// ============================================================================
// Tauri 命令
// ============================================================================

/// 执行截图命令
#[tauri::command]
fn take_screenshot() -> Result<ScreenshotResult, String> {
    screenshot::take_screenshot()
}

/// 清理截图临时文件
#[tauri::command]
fn cleanup_screenshot(path: String) -> Result<(), String> {
    screenshot::cleanup_screenshot(&path)
}

/// 执行 Agent 任务
#[tauri::command]
async fn execute_agent_task(
    input: String,
    state: tauri::State<'_, AgentState>,
) -> Result<agent::types::TaskResult, String> {
    use agent::types::{Task, TaskStatus};
    use chrono::Utc;

    let task = Task {
        id: uuid::Uuid::new_v4().to_string(),
        input: input.clone(),
        intent: None,
        status: TaskStatus::Pending,
        created_at: Utc::now().timestamp(),
    };

    // 获取 executor 的克隆，避免跨 await 持有锁
    let executor = {
        let guard = state.executor.lock().map_err(|e| e.to_string())?;
        Arc::clone(&*guard)
    };

    executor
        .execute_with_confirmation(task)
        .await
        .map_err(|e| e.to_string())
}

/// 获取 Agent 配置
#[tauri::command]
async fn get_agent_config(
    state: tauri::State<'_, AgentState>,
) -> Result<infrastructure::config::AppConfig, String> {
    let config = state.config.lock().map_err(|e| e.to_string())?;
    Ok(config.clone())
}

/// 更新 Agent 配置
#[tauri::command]
async fn update_agent_config(
    config: infrastructure::config::AppConfig,
    state: tauri::State<'_, AgentState>,
) -> Result<(), String> {
    use infrastructure::ai_client::AIClient;
    use agent::dispatcher::AgentDispatcher;
    use agent::executor::TaskExecutor;

    // 保存到文件
    config.save().map_err(|e| e.to_string())?;
    log::info!("[配置] 配置已保存到文件");

    // 从凭证管理器读取 API Key
    let api_key = infrastructure::credential::retrieve_credential("openai", "api_key")
        .map_err(|e| format!("读取 API Key 失败: {}", e))?;

    // 重新创建 AI 客户端（使用新配置）
    let ai_client = Arc::new(
        AIClient::new(config.ai_model.clone(), api_key)
            .map_err(|e| format!("创建 AI 客户端失败: {}", e))?
    );
    log::info!("[配置] AI 客户端已使用新配置重新创建");

    // 重新创建调度器和执行器
    let dispatcher = Arc::new(AgentDispatcher::new(ai_client));
    let new_executor = Arc::new(TaskExecutor::new(dispatcher));
    log::info!("[配置] 调度器和执行器已重新创建");

    // 更新内存中的配置
    {
        let mut state_config = state.config.lock().map_err(|e| e.to_string())?;
        *state_config = config;
    }

    // 更新执行器
    {
        let mut state_executor = state.executor.lock().map_err(|e| e.to_string())?;
        *state_executor = new_executor;
    }

    log::info!("[配置] 配置热更新完成，无需重启应用");
    Ok(())
}

/// 存储凭证
#[tauri::command]
async fn store_credential_cmd(
    service: String,
    username: String,
    password: String,
) -> Result<(), String> {
    infrastructure::credential::store_credential(&service, &username, &password)
        .map_err(|e| e.to_string())
}

/// 使用 Exa 进行网络搜索
#[tauri::command]
async fn web_search_with_exa(query: String, num_results: Option<u32>) -> Result<String, String> {
    use serde_json::json;
    
    let api_key = std::env::var("EXA_API_KEY")
        .map_err(|_| "未配置 EXA_API_KEY 环境变量。请设置后重启应用。".to_string())?;
    
    let max_results = num_results.unwrap_or(8).min(20);
    
    let client = reqwest::Client::new();
    let response = client
        .post("https://api.exa.ai/search")
        .header("Content-Type", "application/json")
        .header("x-api-key", &api_key)
        .json(&json!({
            "query": query,
            "numResults": max_results,
            "type": "auto",
            "contents": {
                "text": {
                    "maxCharacters": 500
                }
            }
        }))
        .send()
        .await
        .map_err(|e| format!("Exa API 请求失败: {}", e))?;
    
    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        return Err(format!("Exa API 返回错误 [{}]: {}", status, error_text));
    }
    
    let result_text = response.text().await
        .map_err(|e| format!("读取响应失败: {}", e))?;
    
    Ok(result_text)
}

/// 读取凭证
#[tauri::command]
async fn retrieve_credential_cmd(
    service: String,
    username: String,
) -> Result<String, String> {
    infrastructure::credential::retrieve_credential(&service, &username)
        .map_err(|e| e.to_string())
}


// ============================================================================
// 应用入口
// ============================================================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    // Windows 平台：注册全局快捷键处理器
    #[cfg(target_os = "windows")]
    {
        builder = builder.plugin(build_shortcut_plugin());
    }

    // 非 Windows 平台：注册空的快捷键插件
    #[cfg(not(target_os = "windows"))]
    {
        builder = builder.plugin(tauri_plugin_global_shortcut::Builder::new().build());
    }

    builder
        .setup(setup_app)
        .invoke_handler(tauri::generate_handler![
            take_screenshot,
            cleanup_screenshot,
            execute_agent_task,
            get_agent_config,
            update_agent_config,
            store_credential_cmd,
            retrieve_credential_cmd,
            web_search_with_exa,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// ============================================================================
// 应用初始化
// ============================================================================

/// 应用启动时的初始化逻辑
fn setup_app(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // 调试模式下启用日志插件
    if cfg!(debug_assertions) {
        app.handle().plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Debug)
                .build(),
        )?;
    }

    // 初始化 Agent 状态
    init_agent_state(app)?;

    // Windows 平台：注册 F4 和 F5 快捷键
    #[cfg(target_os = "windows")]
    {
        register_shortcuts(app)?;
    }

    Ok(())
}

/// 初始化 Agent 状态
fn init_agent_state(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use infrastructure::ai_client::AIClient;
    use infrastructure::config::AppConfig;
    use agent::dispatcher::AgentDispatcher;
    use agent::executor::TaskExecutor;

    // 加载配置
    let config = AppConfig::load()?;
    log::info!("[初始化] 配置加载成功");

    // 从凭证管理器读取 API Key（如果存在）
    let api_key = infrastructure::credential::retrieve_credential("openai", "api_key")
        .unwrap_or_else(|_| {
            log::warn!("[初始化] 未找到 API Key，请在设置中配置");
            String::new()
        });

    // 创建 AI 客户端
    let ai_client = Arc::new(AIClient::new(config.ai_model.clone(), api_key)?);
    log::info!("[初始化] AI 客户端创建成功");

    // 创建调度器和执行器
    let dispatcher = Arc::new(AgentDispatcher::new(ai_client));
    let executor = Arc::new(TaskExecutor::new(dispatcher));

    // 保存到应用状态
    app.manage(AgentState {
        config: Arc::new(Mutex::new(config)),
        executor: Arc::new(Mutex::new(executor)),
    });

    log::info!("[初始化] Agent 状态初始化完成");
    Ok(())
}


/// 注册全局快捷键（F4 和 F5）
#[cfg(target_os = "windows")]
fn register_shortcuts(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut};

    // 注册 F4 快捷键（截图 OCR）
    let f4_shortcut = Shortcut::new(None, Code::F4);
    app.global_shortcut().register(f4_shortcut)?;
    log::info!("[快捷键] F4 快捷键已注册（截图 OCR）");

    // 注册 F5 快捷键（Agent 面板）
    let f5_shortcut = Shortcut::new(None, Code::F5);
    app.global_shortcut().register(f5_shortcut)?;
    log::info!("[快捷键] F5 快捷键已注册（Agent 面板）");

    Ok(())
}

// ============================================================================
// 快捷键处理 (Windows)
// ============================================================================

/// 构建全局快捷键插件
#[cfg(target_os = "windows")]
fn build_shortcut_plugin() -> impl tauri::plugin::Plugin<tauri::Wry> {
    use tauri_plugin_global_shortcut::Code;

    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                let handle = app.clone();
                let key_code = shortcut.key;

                tauri::async_runtime::spawn(async move {
                    match key_code {
                        Code::F4 => {
                            // F4: 截图 OCR
                            if let Err(e) = trigger_screenshot(&handle).await {
                                log::error!("[快捷键] 截图失败: {}", e);
                            }
                        }
                        Code::F5 => {
                            // F5: Agent 面板
                            if let Err(e) = trigger_agent_panel(&handle).await {
                                log::error!("[快捷键] 打开 Agent 面板失败: {}", e);
                            }
                        }
                        _ => {}
                    }
                });
            }
        })
        .build()
}

/// 触发截图 + 单词级 OCR 流程
///
/// 流程：截图 → OCR → 命中判断 → 英文校验 → 显示/不显示
#[cfg(target_os = "windows")]
async fn trigger_screenshot(app: &tauri::AppHandle) -> Result<(), String> {
    log::info!("[触发] F4 快捷键按下，开始截图+OCR流程");
    let start_time = std::time::Instant::now();

    // 1. 执行截图
    let mut result = screenshot::take_screenshot()?;
    log::debug!(
        "[触发] 鼠标相对坐标: ({:.1}, {:.1})，屏幕坐标: ({}, {})",
        result.mouse_rel_x,
        result.mouse_rel_y,
        result.mouse_screen_x,
        result.mouse_screen_y
    );

    // 2. 执行单词级 OCR 识别
    log::info!("[触发] 开始单词级 OCR 识别...");
    let words = match ocr::perform_ocr(&result.path) {
        Ok(words) => words,
        Err(e) => {
            log::warn!("[触发] OCR 识别失败: {}", e);
            // 清理临时文件
            let _ = screenshot::cleanup_screenshot(&result.path);
            return Ok(()); // 不弹窗，静默返回
        }
    };

    // 3. 查找鼠标悬停位置的英文单词（命中判断 + 英文校验）
    let hovered_word = ocr::find_hovered_english_word(
        &words,
        result.mouse_rel_x,
        result.mouse_rel_y,
    );

    match hovered_word {
        Some(word) => {
            result.nearest_word = word;
            let elapsed = start_time.elapsed();
            log::info!(
                "[触发] 完成，耗时: {:?}，英文单词: '{}'",
                elapsed,
                result.nearest_word
            );
            // 4. 显示 tooltip 浮窗
            show_preview_window(app, &result)?;
        }
        None => {
            log::info!("[触发] 未命中英文单词，不弹窗");
            // 清理临时文件
            let _ = screenshot::cleanup_screenshot(&result.path);
        }
    }

    Ok(())
}

/// 显示单词 tooltip 浮窗
#[cfg(target_os = "windows")]
fn show_preview_window(app: &tauri::AppHandle, result: &ScreenshotResult) -> Result<(), String> {
    use urlencoding;

    // 关闭已存在的预览窗口
    if let Some(window) = app.get_webview_window("screenshot-preview") {
        log::debug!("[触发] 关闭已存在的预览窗口");
        let _ = window.close();
    }

    // 构建查询参数
    let query = format!(
        "word={}&path={}",
        urlencoding::encode(&result.nearest_word),
        urlencoding::encode(&result.path)
    );

    // 计算窗口宽度（根据单词长度动态调整，最小100px，最大300px）
    let char_count = result.nearest_word.chars().count();
    let window_width = (char_count as f64 * 12.0 + 40.0).clamp(100.0, 300.0);
    let window_height = 44.0;

    // 获取主窗口的缩放因子
    let scale_factor = app
        .get_webview_window("main")
        .map(|w| w.scale_factor().unwrap_or(1.0))
        .unwrap_or(1.0);

    // 计算窗口位置：鼠标下方偏移 15px，水平居中于鼠标
    // 注意：鼠标坐标是物理像素，需要除以缩放因子转换为逻辑像素
    let pos_x = (result.mouse_screen_x as f64 / scale_factor) - (window_width / 2.0);
    let pos_y = (result.mouse_screen_y as f64 / scale_factor) + 15.0;

    log::info!(
        "[触发] 创建浮窗: 鼠标屏幕({}, {})，缩放{:.2}，窗口位置({:.0}, {:.0})，单词: '{}'",
        result.mouse_screen_x,
        result.mouse_screen_y,
        scale_factor,
        pos_x,
        pos_y,
        result.nearest_word
    );

    // 使用完整 URL（开发模式下使用 localhost）
    let dev_url = "http://localhost:5173";
    let full_url = format!("{}/screenshot-preview?{}", dev_url, query);

    // 创建 tooltip 浮窗
    let _window = tauri::WebviewWindowBuilder::new(
        app,
        "screenshot-preview",
        tauri::WebviewUrl::External(full_url.parse().unwrap()),
    )
    .title("Word Tooltip")
    .inner_size(window_width, window_height)
    .position(pos_x, pos_y)
    .decorations(false)
    .always_on_top(true)
    .resizable(false)
    .focused(true)
    .build()
    .map_err(|e| {
        log::error!("[触发] 创建 tooltip 浮窗失败: {}", e);
        format!("Failed to create window: {}", e)
    })?;

    log::info!("[触发] tooltip 浮窗已创建");
    Ok(())
}

/// 触发 Agent 面板（切换主窗口显示/隐藏）
#[cfg(target_os = "windows")]
async fn trigger_agent_panel(app: &tauri::AppHandle) -> Result<(), String> {
    log::info!("[触发] F5 快捷键按下，切换 Agent 面板");

    // 获取主窗口
    if let Some(window) = app.get_webview_window("main") {
        // 检查窗口是否可见
        let is_visible = window.is_visible().map_err(|e| e.to_string())?;

        if is_visible {
            // 如果可见，则隐藏
            window.hide().map_err(|e| e.to_string())?;
            log::info!("[触发] Agent 面板已隐藏");
        } else {
            // 如果隐藏，则显示并聚焦
            window.show().map_err(|e| e.to_string())?;
            window.set_focus().map_err(|e| e.to_string())?;
            log::info!("[触发] Agent 面板已显示");
        }

        return Ok(());
    }

    Err("主窗口不存在".to_string())
}

