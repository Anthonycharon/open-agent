mod screenshot;

use screenshot::ScreenshotResult;

#[cfg(target_os = "windows")]
use tauri::Manager;

#[tauri::command]
fn take_screenshot() -> Result<ScreenshotResult, String> {
    screenshot::take_screenshot()
}

#[tauri::command]
fn cleanup_screenshot(path: String) -> Result<(), String> {
    screenshot::cleanup_screenshot(&path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(target_os = "windows")]
    {
        builder = builder.plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        let handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Err(e) = trigger_screenshot(&handle).await {
                                log::error!("Screenshot failed: {}", e);
                            }
                        });
                    }
                })
                .build(),
        );
    }

    #[cfg(not(target_os = "windows"))]
    {
        builder = builder.plugin(tauri_plugin_global_shortcut::Builder::new().build());
    }

    builder
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            #[cfg(target_os = "windows")]
            {
                use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut};
                let shortcut = Shortcut::new(None, Code::F4);
                app.global_shortcut().register(shortcut)?;
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![take_screenshot, cleanup_screenshot])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(target_os = "windows")]
async fn trigger_screenshot(app: &tauri::AppHandle) -> Result<(), String> {
    use urlencoding;

    let result = screenshot::take_screenshot()?;

    let url = format!(
        "/screenshot-preview?path={}&width={}&height={}",
        urlencoding::encode(&result.path),
        result.width,
        result.height
    );

    if let Some(window) = app.get_webview_window("screenshot-preview") {
        let _ = window.close();
    }

    let _window = tauri::WebviewWindowBuilder::new(
        app,
        "screenshot-preview",
        tauri::WebviewUrl::App(url.into()),
    )
    .title("Screenshot Preview")
    .inner_size(result.width as f64, result.height as f64)
    .decorations(false)
    .always_on_top(true)
    .resizable(false)
    .focused(true)
    .build()
    .map_err(|e| format!("Failed to create window: {}", e))?;

    Ok(())
}
