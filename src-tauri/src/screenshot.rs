//! 截图模块 - 实现屏幕区域捕获功能
//!
//! 使用方法：
//! ```ignore
//! use crate::screenshot::take_screenshot;
//! let result = take_screenshot()?;
//! println!("截图保存至: {}", result.path);
//! ```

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

/// 默认截图宽度（小区域用于单词级OCR）
#[cfg(target_os = "windows")]
const CAPTURE_WIDTH: u32 = 200;

/// 默认截图高度（小区域用于单词级OCR）
#[cfg(target_os = "windows")]
const CAPTURE_HEIGHT: u32 = 150;

/// 截图结果，包含图片路径、尺寸、鼠标坐标和最近单词
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScreenshotResult {
    pub path: String,
    pub width: u32,
    pub height: u32,
    /// 鼠标在截图内的相对 X 坐标
    pub mouse_rel_x: f64,
    /// 鼠标在截图内的相对 Y 坐标
    pub mouse_rel_y: f64,
    /// 鼠标屏幕绝对 X 坐标
    pub mouse_screen_x: i32,
    /// 鼠标屏幕绝对 Y 坐标
    pub mouse_screen_y: i32,
    /// 最近单词（由调用方填充）
    pub nearest_word: String,
}

// ============================================================================
// 公开 API
// ============================================================================

/// 执行截图：获取鼠标位置周围的屏幕区域
///
/// 截图区域为 200x150 像素，以鼠标当前位置为中心
#[cfg(target_os = "windows")]
pub fn take_screenshot() -> Result<ScreenshotResult, String> {
    log::info!("[截图] 开始截图...");
    let start_time = std::time::Instant::now();

    // 获取鼠标位置
    let (mouse_x, mouse_y) = get_mouse_position()?;

    // 查找鼠标所在屏幕
    let screen = find_screen_at_position(mouse_x, mouse_y)?;
    let screen_info = screen.display_info;

    // 计算截图区域
    let capture_rect = calculate_capture_rect(
        mouse_x,
        mouse_y,
        screen_info.width,
        screen_info.height,
    );

    // 捕获屏幕区域
    let image = capture_screen_area(&screen, &capture_rect)?;

    // 保存到临时文件
    let path = save_to_temp(&image)?;

    // 计算鼠标在截图内的相对坐标
    let mouse_rel_x = (mouse_x - capture_rect.x) as f64;
    let mouse_rel_y = (mouse_y - capture_rect.y) as f64;
    log::debug!(
        "[截图] 鼠标相对坐标: ({:.1}, {:.1})",
        mouse_rel_x,
        mouse_rel_y
    );

    let elapsed = start_time.elapsed();
    log::info!("[截图] 截图完成, 耗时: {:?}", elapsed);

    Ok(ScreenshotResult {
        path: path.to_string_lossy().to_string(),
        width: image.width(),
        height: image.height(),
        mouse_rel_x,
        mouse_rel_y,
        mouse_screen_x: mouse_x,
        mouse_screen_y: mouse_y,
        nearest_word: String::new(), // 由调用方填充
    })
}

/// 清理截图临时文件
pub fn cleanup_screenshot(path: &str) -> Result<(), String> {
    log::debug!("[截图] 清理临时文件: {}", path);
    std::fs::remove_file(path).map_err(|e| {
        log::error!("[截图] 删除临时文件失败: {} - {}", path, e);
        format!("Failed to remove file: {}", e)
    })?;
    log::debug!("[截图] 临时文件已删除");
    Ok(())
}

/// 非 Windows 平台的占位实现
#[cfg(not(target_os = "windows"))]
pub fn take_screenshot() -> Result<ScreenshotResult, String> {
    log::error!("[截图] 当前系统不支持截图功能");
    Err("Screenshot is only supported on Windows".to_string())
}

// ============================================================================
// 内部实现 - 鼠标与屏幕
// ============================================================================

/// 获取当前鼠标位置
#[cfg(target_os = "windows")]
fn get_mouse_position() -> Result<(i32, i32), String> {
    unsafe {
        let mut point = POINT::default();
        GetCursorPos(&mut point).map_err(|e| {
            log::error!("[截图] 获取鼠标位置失败: {}", e);
            format!("Failed to get cursor position: {}", e)
        })?;
        log::debug!("[截图] 鼠标位置: ({}, {})", point.x, point.y);
        Ok((point.x, point.y))
    }
}

/// 查找指定坐标所在的屏幕
#[cfg(target_os = "windows")]
fn find_screen_at_position(x: i32, y: i32) -> Result<Screen, String> {
    let screens = Screen::all().map_err(|e| {
        log::error!("[截图] 获取屏幕列表失败: {}", e);
        format!("Failed to get screens: {}", e)
    })?;

    log::debug!("[截图] 检测到 {} 个屏幕", screens.len());

    // 查找包含指定坐标的屏幕
    let screen = screens
        .into_iter()
        .find(|s| {
            let info = s.display_info;
            x >= info.x
                && x < info.x + info.width as i32
                && y >= info.y
                && y < info.y + info.height as i32
        })
        // 如果没找到，使用第一个屏幕作为后备
        .or_else(|| Screen::all().ok()?.into_iter().next())
        .ok_or_else(|| {
            log::error!("[截图] 未找到可用屏幕");
            "No screen found".to_string()
        })?;

    log::debug!(
        "[截图] 使用屏幕: 位置({}, {}), 尺寸 {}x{}",
        screen.display_info.x,
        screen.display_info.y,
        screen.display_info.width,
        screen.display_info.height
    );

    Ok(screen)
}

// ============================================================================
// 内部实现 - 截图区域计算
// ============================================================================

/// 截图区域矩形
#[cfg(target_os = "windows")]
struct CaptureRect {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// 计算截图区域，确保不超出屏幕边界
#[cfg(target_os = "windows")]
fn calculate_capture_rect(
    mouse_x: i32,
    mouse_y: i32,
    screen_width: u32,
    screen_height: u32,
) -> CaptureRect {
    let half_width = CAPTURE_WIDTH as i32 / 2;
    let half_height = CAPTURE_HEIGHT as i32 / 2;

    // 计算初始位置（以鼠标为中心）
    let mut x = mouse_x - half_width;
    let mut y = mouse_y - half_height;

    // 边界约束 - 水平方向
    if x < 0 {
        x = 0;
    } else if x + CAPTURE_WIDTH as i32 > screen_width as i32 {
        x = screen_width as i32 - CAPTURE_WIDTH as i32;
    }

    // 边界约束 - 垂直方向
    if y < 0 {
        y = 0;
    } else if y + CAPTURE_HEIGHT as i32 > screen_height as i32 {
        y = screen_height as i32 - CAPTURE_HEIGHT as i32;
    }

    log::debug!(
        "[截图] 截图区域: 起点({}, {}), 尺寸 {}x{}",
        x,
        y,
        CAPTURE_WIDTH,
        CAPTURE_HEIGHT
    );

    CaptureRect {
        x,
        y,
        width: CAPTURE_WIDTH,
        height: CAPTURE_HEIGHT,
    }
}

// ============================================================================
// 内部实现 - 屏幕捕获与保存
// ============================================================================

/// 捕获指定屏幕的指定区域
#[cfg(target_os = "windows")]
fn capture_screen_area(
    screen: &Screen,
    rect: &CaptureRect,
) -> Result<ImageBuffer<Rgba<u8>, Vec<u8>>, String> {
    let image = screen
        .capture_area(rect.x, rect.y, rect.width, rect.height)
        .map_err(|e| {
            log::error!("[截图] 屏幕区域捕获失败: {}", e);
            format!("Failed to capture screen area: {}", e)
        })?;

    log::debug!("[截图] 捕获完成: {}x{}", image.width(), image.height());
    Ok(image)
}

/// 将图片保存到临时文件
#[cfg(target_os = "windows")]
fn save_to_temp(image: &ImageBuffer<Rgba<u8>, Vec<u8>>) -> Result<PathBuf, String> {
    let temp_file = Builder::new()
        .prefix("screenshot_")
        .suffix(".png")
        .tempfile()
        .map_err(|e| {
            log::error!("[截图] 创建临时文件失败: {}", e);
            format!("Failed to create temp file: {}", e)
        })?;

    let (_, path) = temp_file.keep().map_err(|e| {
        log::error!("[截图] 保留临时文件失败: {}", e);
        format!("Failed to keep temp file: {}", e)
    })?;

    image.save(&path).map_err(|e| {
        log::error!("[截图] 保存图片失败: {}", e);
        format!("Failed to save image: {}", e)
    })?;

    log::info!("[截图] 图片已保存: {}", path.display());
    Ok(path)
}
