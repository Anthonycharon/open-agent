#[cfg(target_os = "windows")]
use std::path::PathBuf;

#[cfg(target_os = "windows")]
use screenshots::image::{ImageBuffer, Rgba};
#[cfg(target_os = "windows")]
use screenshots::Screen;
#[cfg(target_os = "windows")]
use tempfile::Builder;
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::POINT;
#[cfg(target_os = "windows")]
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

#[cfg(target_os = "windows")]
const CAPTURE_WIDTH: u32 = 600;
#[cfg(target_os = "windows")]
const CAPTURE_HEIGHT: u32 = 400;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScreenshotResult {
    pub path: String,
    pub width: u32,
    pub height: u32,
}

#[cfg(target_os = "windows")]
pub fn get_mouse_position() -> Result<(i32, i32), String> {
    unsafe {
        let mut point = POINT::default();
        GetCursorPos(&mut point).map_err(|e| format!("Failed to get cursor position: {}", e))?;
        Ok((point.x, point.y))
    }
}

#[cfg(target_os = "windows")]
pub fn calculate_capture_rect(mouse_x: i32, mouse_y: i32, screen_width: u32, screen_height: u32) -> (i32, i32, u32, u32) {
    let half_width = CAPTURE_WIDTH as i32 / 2;
    let half_height = CAPTURE_HEIGHT as i32 / 2;

    let mut x = mouse_x - half_width;
    let mut y = mouse_y - half_height;

    if x < 0 {
        x = 0;
    } else if x + CAPTURE_WIDTH as i32 > screen_width as i32 {
        x = screen_width as i32 - CAPTURE_WIDTH as i32;
    }

    if y < 0 {
        y = 0;
    } else if y + CAPTURE_HEIGHT as i32 > screen_height as i32 {
        y = screen_height as i32 - CAPTURE_HEIGHT as i32;
    }

    (x, y, CAPTURE_WIDTH, CAPTURE_HEIGHT)
}

#[cfg(target_os = "windows")]
pub fn capture_screen_region(x: i32, y: i32, width: u32, height: u32) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    let screens = Screen::all().map_err(|e| format!("Failed to get screens: {}", e))?;

    let screen = screens
        .into_iter()
        .find(|s| {
            let info = s.display_info;
            x >= info.x && x < info.x + info.width as i32 &&
            y >= info.y && y < info.y + info.height as i32
        })
        .or_else(|| Screen::all().ok()?.into_iter().next())
        .ok_or("No screen found")?;

    let image = screen
        .capture_area(x, y, width, height)
        .map_err(|e| format!("Failed to capture screen area: {}", e))?;

    Ok(image)
}

#[cfg(target_os = "windows")]
pub fn save_to_temp(image: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> Result<PathBuf, String> {
    let temp_file = Builder::new()
        .prefix("screenshot_")
        .suffix(".png")
        .tempfile()
        .map_err(|e| format!("Failed to create temp file: {}", e))?;

    let (_, path) = temp_file
        .keep()
        .map_err(|e| format!("Failed to keep temp file: {}", e))?;

    image
        .save(&path)
        .map_err(|e| format!("Failed to save image: {}", e))?;

    Ok(path)
}

#[cfg(target_os = "windows")]
pub fn take_screenshot() -> Result<ScreenshotResult, String> {
    let (mouse_x, mouse_y) = get_mouse_position()?;

    let screens = Screen::all().map_err(|e| format!("Failed to get screens: {}", e))?;
    let screen = screens
        .into_iter()
        .find(|s| {
            let info = s.display_info;
            mouse_x >= info.x && mouse_x < info.x + info.width as i32 &&
            mouse_y >= info.y && mouse_y < info.y + info.height as i32
        })
        .or_else(|| Screen::all().ok()?.into_iter().next())
        .ok_or("No screen found")?;

    let screen_info = screen.display_info;
    let (x, y, width, height) = calculate_capture_rect(
        mouse_x,
        mouse_y,
        screen_info.width,
        screen_info.height
    );

    let image = capture_screen_region(x, y, width, height)?;
    let path = save_to_temp(&image)?;

    Ok(ScreenshotResult {
        path: path.to_string_lossy().to_string(),
        width: image.width(),
        height: image.height(),
    })
}

pub fn cleanup_screenshot(path: &str) -> Result<(), String> {
    std::fs::remove_file(path).map_err(|e| format!("Failed to remove file: {}", e))
}

#[cfg(not(target_os = "windows"))]
pub fn take_screenshot() -> Result<ScreenshotResult, String> {
    Err("Screenshot is only supported on Windows".to_string())
}
