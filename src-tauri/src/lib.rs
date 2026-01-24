//! HoverTranslate 应用入口
//!
//! 主要功能：
//! - 全局 F4 快捷键触发截图
//! - 截图后自动执行 OCR 识别
//! - 在预览窗口显示截图和识别结果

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

/// 触发截图 + OCR 流程
#[cfg(target_os = "windows")]
async fn trigger_screenshot(app: &tauri::AppHandle) -> Result<(), String> {
    log::info!("[触发] F4 快捷键按下，开始截图+OCR流程");
    let start_time = std::time::Instant::now();

    // 1. 执行截图
    let mut result = screenshot::take_screenshot()?;

    // 2. 执行 OCR 识别
    log::info!("[触发] 开始 OCR 识别...");
    result.ocr_text = match ocr::perform_ocr(&result.path) {
        Ok(text) => text,
        Err(e) => {
            log::warn!("[触发] OCR 识别失败，将显示空文本: {}", e);
            String::new()
        }
    };

    let elapsed = start_time.elapsed();
    log::info!("[触发] 截图+OCR 完成，总耗时: {:?}", elapsed);

    // 3. 显示预览窗口
    show_preview_window(app, &result)?;

    Ok(())
}

/// 显示截图预览窗口
#[cfg(target_os = "windows")]
fn show_preview_window(app: &tauri::AppHandle, result: &ScreenshotResult) -> Result<(), String> {
    use urlencoding;

    // 关闭已存在的预览窗口
    if let Some(window) = app.get_webview_window("screenshot-preview") {
        log::debug!("[触发] 关闭已存在的预览窗口");
        let _ = window.close();
    }

    // 构建 URL
    let url = format!(
        "/screenshot-preview?path={}&width={}&height={}&ocr_text={}",
        urlencoding::encode(&result.path),
        result.width,
        result.height,
        urlencoding::encode(&result.ocr_text)
    );

    // 计算窗口尺寸
    let ocr_area_height = if result.ocr_text.is_empty() {
        50.0
    } else {
        150.0
    };
    let window_height = result.height as f64 + ocr_area_height;

    log::debug!("[触发] 创建预览窗口: {}x{}", result.width, window_height);

    // 创建预览窗口
    let _window = tauri::WebviewWindowBuilder::new(
        app,
        "screenshot-preview",
        tauri::WebviewUrl::App(url.into()),
    )
    .title("Screenshot Preview")
    .inner_size(result.width as f64, window_height)
    .decorations(false)
    .always_on_top(true)
    .resizable(false)
    .focused(true)
    .build()
    .map_err(|e| {
        log::error!("[触发] 创建预览窗口失败: {}", e);
        format!("Failed to create window: {}", e)
    })?;

    log::info!("[触发] 预览窗口已创建");
    Ok(())
}
