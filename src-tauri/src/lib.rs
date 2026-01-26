//! HoverTranslate 应用入口
//!
//! 主要功能：
//! - 全局 F4 快捷键触发截图
//! - 截图后自动执行单词级 OCR 识别
//! - 在 tooltip 浮窗显示鼠标悬停的英文单词

mod ocr;
mod screenshot;

use screenshot::ScreenshotResult;

#[cfg(target_os = "windows")]
use tauri::Manager;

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
        .invoke_handler(tauri::generate_handler![take_screenshot, cleanup_screenshot])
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

    // Windows 平台：注册 F4 快捷键
    #[cfg(target_os = "windows")]
    {
        register_f4_shortcut(app)?;
    }

    Ok(())
}

/// 注册 F4 全局快捷键
#[cfg(target_os = "windows")]
fn register_f4_shortcut(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut};

    let shortcut = Shortcut::new(None, Code::F4);
    app.global_shortcut().register(shortcut)?;
    log::info!("[快捷键] F4 快捷键已注册");

    Ok(())
}

// ============================================================================
// 快捷键处理 (Windows)
// ============================================================================

/// 构建全局快捷键插件
#[cfg(target_os = "windows")]
fn build_shortcut_plugin() -> impl tauri::plugin::Plugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = trigger_screenshot(&handle).await {
                        log::error!("[快捷键] 截图失败: {}", e);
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
