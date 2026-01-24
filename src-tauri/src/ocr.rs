//! OCR 模块 - 使用 Windows.Media.Ocr 进行文本识别
//!
//! 使用方法：
//! ```rust
//! use crate::ocr::perform_ocr;
//! let text = perform_ocr("path/to/image.png")?;
//! ```

#[cfg(target_os = "windows")]
use std::path::Path;

#[cfg(target_os = "windows")]
use windows::{
    Foundation::{AsyncStatus, IAsyncOperation},
    Graphics::Imaging::{BitmapDecoder, SoftwareBitmap},
    Media::Ocr::{OcrEngine, OcrResult},
    Storage::{FileAccessMode, StorageFile},
};

// ============================================================================
// 公开 API
// ============================================================================

/// 对指定图片执行 OCR 识别
///
/// # Arguments
/// * `image_path` - 图片文件的绝对路径（支持 PNG、JPG 等格式）
///
/// # Returns
/// * `Ok(String)` - 识别出的文本，多行以换行符分隔
/// * `Err(String)` - 错误信息
#[cfg(target_os = "windows")]
pub fn perform_ocr(image_path: &str) -> Result<String, String> {
    log::info!("[OCR] 开始识别: {}", image_path);

    // 验证文件存在
    if !Path::new(image_path).exists() {
        let err = format!("图片文件不存在: {}", image_path);
        log::error!("[OCR] {}", err);
        return Err(err);
    }

    // 执行 OCR
    let result = perform_ocr_internal(image_path);

    // 记录结果日志
    match &result {
        Ok(text) => {
            let line_count = text.lines().count();
            let char_count = text.chars().count();
            log::info!("[OCR] 识别完成: {} 行, {} 字符", line_count, char_count);
            log::debug!("[OCR] 识别内容: {}", text);
        }
        Err(e) => {
            log::error!("[OCR] 识别失败: {}", e);
        }
    }

    result
}

/// 非 Windows 平台的占位实现
#[cfg(not(target_os = "windows"))]
pub fn perform_ocr(_image_path: &str) -> Result<String, String> {
    Err("OCR 仅支持 Windows 系统".to_string())
}

// ============================================================================
// 内部实现 - OCR 流程
// ============================================================================

/// OCR 内部实现
#[cfg(target_os = "windows")]
fn perform_ocr_internal(image_path: &str) -> Result<String, String> {
    // 将路径转换为 Windows 格式
    let path_str = image_path.replace("/", "\\");
    log::debug!("[OCR] 加载图片: {}", path_str);

    // 打开图片文件
    let file = open_storage_file(&path_str)?;
    log::debug!("[OCR] 文件已打开");

    // 解码图片为 SoftwareBitmap
    let bitmap = decode_image_to_bitmap(&file)?;
    log::debug!("[OCR] 图片已解码为 SoftwareBitmap");

    // 创建 OCR 引擎
    let engine = create_ocr_engine()?;

    // 执行 OCR 识别
    let ocr_result = recognize_text(&engine, &bitmap)?;

    // 提取文本
    extract_text(&ocr_result)
}

// ============================================================================
// 内部实现 - 文件操作
// ============================================================================

/// 打开 StorageFile
#[cfg(target_os = "windows")]
fn open_storage_file(path: &str) -> Result<StorageFile, String> {
    use windows::core::HSTRING;

    let path_hstring = HSTRING::from(path);
    let async_op = StorageFile::GetFileFromPathAsync(&path_hstring)
        .map_err(|e| format!("无法创建文件访问操作: {}", e))?;

    wait_for_async(async_op)
}

/// 解码图片为 SoftwareBitmap
#[cfg(target_os = "windows")]
fn decode_image_to_bitmap(file: &StorageFile) -> Result<SoftwareBitmap, String> {
    // 打开文件流
    let stream_op = file
        .OpenAsync(FileAccessMode::Read)
        .map_err(|e| format!("无法打开文件流: {}", e))?;
    let stream = wait_for_async(stream_op)?;
    log::debug!("[OCR] 文件流已打开");

    // 创建 BitmapDecoder
    let decoder_op =
        BitmapDecoder::CreateAsync(&stream).map_err(|e| format!("无法创建解码器: {}", e))?;
    let decoder = wait_for_async(decoder_op)?;
    log::debug!("[OCR] 解码器已创建");

    // 获取 SoftwareBitmap
    let bitmap_op = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|e| format!("无法获取位图: {}", e))?;
    let bitmap = wait_for_async(bitmap_op)?;

    // 记录图片尺寸
    let width = bitmap.PixelWidth().unwrap_or(0);
    let height = bitmap.PixelHeight().unwrap_or(0);
    log::debug!("[OCR] 图片尺寸: {}x{}", width, height);

    Ok(bitmap)
}

// ============================================================================
// 内部实现 - OCR 引擎
// ============================================================================

/// 创建 OCR 引擎
#[cfg(target_os = "windows")]
fn create_ocr_engine() -> Result<OcrEngine, String> {
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("无法创建 OCR 引擎: {}", e))?;

    log::debug!("[OCR] OCR 引擎已创建");
    Ok(engine)
}

/// 执行 OCR 识别
#[cfg(target_os = "windows")]
fn recognize_text(engine: &OcrEngine, bitmap: &SoftwareBitmap) -> Result<OcrResult, String> {
    let recognize_op = engine
        .RecognizeAsync(bitmap)
        .map_err(|e| format!("无法执行 OCR: {}", e))?;

    wait_for_async(recognize_op)
}

/// 从 OCR 结果中提取文本
#[cfg(target_os = "windows")]
fn extract_text(result: &OcrResult) -> Result<String, String> {
    let lines = result
        .Lines()
        .map_err(|e| format!("无法获取文本行: {}", e))?;

    let text_parts: Vec<String> = lines
        .into_iter()
        .filter_map(|line| line.Text().ok().map(|t| t.to_string()))
        .collect();

    Ok(text_parts.join("\n"))
}

// ============================================================================
// 内部实现 - 异步操作辅助
// ============================================================================

/// 等待 Windows 异步操作完成
///
/// 使用轮询方式等待，每次间隔 1ms
#[cfg(target_os = "windows")]
fn wait_for_async<T>(async_op: IAsyncOperation<T>) -> Result<T, String>
where
    T: windows::core::RuntimeType,
{
    use std::time::Duration;

    loop {
        let status = async_op
            .Status()
            .map_err(|e| format!("无法获取操作状态: {}", e))?;

        match status {
            AsyncStatus::Completed => {
                return async_op
                    .GetResults()
                    .map_err(|e| format!("无法获取操作结果: {}", e));
            }
            AsyncStatus::Error => {
                let error_code = async_op.ErrorCode().unwrap_or_default();
                return Err(format!("异步操作失败: {:?}", error_code));
            }
            AsyncStatus::Canceled => {
                return Err("异步操作已取消".to_string());
            }
            _ => {
                // Started 或其他状态，短暂等待后继续轮询
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    #[allow(unused_imports)]
    use super::*;

    #[test]
    #[cfg(target_os = "windows")]
    fn test_ocr_nonexistent_file() {
        let result = perform_ocr("nonexistent.png");
        assert!(result.is_err());
    }
}
