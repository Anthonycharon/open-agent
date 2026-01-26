//! OCR 模块 - 使用 Windows.Media.Ocr 进行单词级文本识别
//!
//! 使用方法：
//! ```ignore
//! use crate::ocr::{perform_ocr, find_hovered_english_word};
//! let words = perform_ocr("path/to/image.png")?;
//! let word = find_hovered_english_word(&words, mouse_x, mouse_y);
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
// 公开数据结构
// ============================================================================

/// OCR 单词信息，包含文本和边界框
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct OcrWordInfo {
    /// 单词文本
    pub text: String,
    /// 边界框左上角 X 坐标
    pub x: f64,
    /// 边界框左上角 Y 坐标
    pub y: f64,
    /// 边界框宽度
    pub width: f64,
    /// 边界框高度
    pub height: f64,
}

impl OcrWordInfo {
    /// 判断指定点是否在边界框内
    pub fn contains_point(&self, px: f64, py: f64) -> bool {
        px >= self.x
            && px <= self.x + self.width
            && py >= self.y
            && py <= self.y + self.height
    }
}

// ============================================================================
// 公开 API
// ============================================================================

/// 对指定图片执行 OCR 识别，返回单词级信息
///
/// # Arguments
/// * `image_path` - 图片文件的绝对路径（支持 PNG、JPG 等格式）
///
/// # Returns
/// * `Ok(Vec<OcrWordInfo>)` - 识别出的单词列表，包含位置信息
/// * `Err(String)` - 错误信息
#[cfg(target_os = "windows")]
pub fn perform_ocr(image_path: &str) -> Result<Vec<OcrWordInfo>, String> {
    log::info!("[OCR] 开始单词级识别: {}", image_path);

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
        Ok(words) => {
            log::info!("[OCR] 识别完成: {} 个单词", words.len());
            for word in words.iter().take(5) {
                log::debug!(
                    "[OCR] 单词: '{}' @ ({:.1}, {:.1}) {}x{}",
                    word.text,
                    word.x,
                    word.y,
                    word.width,
                    word.height
                );
            }
            if words.len() > 5 {
                log::debug!("[OCR] ... 还有 {} 个单词", words.len() - 5);
            }
        }
        Err(e) => {
            log::error!("[OCR] 识别失败: {}", e);
        }
    }

    result
}

/// 非 Windows 平台的占位实现
#[cfg(not(target_os = "windows"))]
pub fn perform_ocr(_image_path: &str) -> Result<Vec<OcrWordInfo>, String> {
    Err("OCR 仅支持 Windows 系统".to_string())
}

/// 查找鼠标悬停位置的英文单词
///
/// 判断逻辑：
/// 1. 鼠标坐标必须在某个单词的边界框内（命中判断）
/// 2. 该单词必须是纯英文（允许 a-zA-Z、-、'）
///
/// # Arguments
/// * `words` - OCR 识别出的单词列表
/// * `mouse_x` - 鼠标相对 X 坐标
/// * `mouse_y` - 鼠标相对 Y 坐标
///
/// # Returns
/// * `Some(String)` - 命中的英文单词
/// * `None` - 未命中任何单词，或命中的单词非英文
pub fn find_hovered_english_word(
    words: &[OcrWordInfo],
    mouse_x: f64,
    mouse_y: f64,
) -> Option<String> {
    log::debug!(
        "[OCR] 查找 hover 单词，鼠标位置: ({:.1}, {:.1})",
        mouse_x,
        mouse_y
    );

    // 1. 查找鼠标命中的单词
    let hovered_word = words.iter().find(|w| w.contains_point(mouse_x, mouse_y));

    match hovered_word {
        Some(word) => {
            log::debug!(
                "[OCR] 命中单词: '{}' @ ({:.1}, {:.1})",
                word.text,
                word.x,
                word.y
            );

            // 2. 判断是否为英文单词
            if is_english_word(&word.text) {
                log::info!("[OCR] 识别为英文单词: '{}'", word.text);
                Some(word.text.clone())
            } else {
                log::info!("[OCR] 非英文单词，跳过: '{}'", word.text);
                None
            }
        }
        None => {
            log::debug!("[OCR] 鼠标未命中任何单词");
            None
        }
    }
}

/// 判断是否为英文单词
///
/// 规则：
/// - 允许：a-zA-Z、-（连字符）、'（撇号，如 don't）
/// - 不允许：CJK、数字、其它符号
/// - 必须至少包含一个字母
fn is_english_word(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }

    let mut has_letter = false;

    for ch in text.chars() {
        match ch {
            'a'..='z' | 'A'..='Z' => {
                has_letter = true;
            }
            '-' | '\'' => {
                // 允许连字符和撇号
            }
            _ => {
                // 其他字符（数字、CJK、符号等）→ 不是英文单词
                return false;
            }
        }
    }

    has_letter
}

// ============================================================================
// 内部实现 - OCR 流程
// ============================================================================

/// OCR 内部实现
#[cfg(target_os = "windows")]
fn perform_ocr_internal(image_path: &str) -> Result<Vec<OcrWordInfo>, String> {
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

    // 提取单词级信息
    extract_words(&ocr_result)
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

/// 从 OCR 结果中提取单词级信息
#[cfg(target_os = "windows")]
fn extract_words(result: &OcrResult) -> Result<Vec<OcrWordInfo>, String> {
    let lines = result
        .Lines()
        .map_err(|e| format!("无法获取文本行: {}", e))?;

    let mut words = Vec::new();

    for line in lines {
        let line_words = line.Words().map_err(|e| format!("无法获取单词: {}", e))?;

        for word in line_words {
            let text = word
                .Text()
                .map(|t| t.to_string())
                .unwrap_or_default();

            // 跳过空单词
            if text.is_empty() {
                continue;
            }

            let bounding_rect = word
                .BoundingRect()
                .map_err(|e| format!("无法获取边界框: {}", e))?;

            words.push(OcrWordInfo {
                text,
                x: bounding_rect.X as f64,
                y: bounding_rect.Y as f64,
                width: bounding_rect.Width as f64,
                height: bounding_rect.Height as f64,
            });
        }
    }

    Ok(words)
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
    use super::*;

    #[test]
    fn test_contains_point() {
        let word = OcrWordInfo {
            text: "test".to_string(),
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 50.0,
        };
        // 在框内
        assert!(word.contains_point(50.0, 40.0));
        // 在边界上
        assert!(word.contains_point(10.0, 20.0));
        assert!(word.contains_point(110.0, 70.0));
        // 在框外
        assert!(!word.contains_point(5.0, 40.0));
        assert!(!word.contains_point(50.0, 15.0));
    }

    #[test]
    fn test_is_english_word() {
        // 纯英文
        assert!(is_english_word("hello"));
        assert!(is_english_word("Hello"));
        assert!(is_english_word("WORLD"));

        // 带连字符
        assert!(is_english_word("well-known"));
        assert!(is_english_word("state-of-the-art"));

        // 带撇号
        assert!(is_english_word("don't"));
        assert!(is_english_word("it's"));
        assert!(is_english_word("I'm"));

        // 非英文 - 数字
        assert!(!is_english_word("123"));
        assert!(!is_english_word("hello123"));
        assert!(!is_english_word("123hello"));

        // 非英文 - 中文
        assert!(!is_english_word("你好"));
        assert!(!is_english_word("hello你好"));

        // 非英文 - 其他符号
        assert!(!is_english_word("hello!"));
        assert!(!is_english_word("hello@world"));

        // 边界情况
        assert!(!is_english_word(""));
        assert!(!is_english_word("-"));
        assert!(!is_english_word("'"));
        assert!(!is_english_word("-'-"));
    }

    #[test]
    fn test_find_hovered_english_word() {
        let words = vec![
            OcrWordInfo {
                text: "hello".to_string(),
                x: 0.0,
                y: 0.0,
                width: 50.0,
                height: 20.0,
            },
            OcrWordInfo {
                text: "你好".to_string(),
                x: 60.0,
                y: 0.0,
                width: 40.0,
                height: 20.0,
            },
            OcrWordInfo {
                text: "world".to_string(),
                x: 110.0,
                y: 0.0,
                width: 50.0,
                height: 20.0,
            },
        ];

        // 命中英文单词
        assert_eq!(
            find_hovered_english_word(&words, 25.0, 10.0),
            Some("hello".to_string())
        );
        assert_eq!(
            find_hovered_english_word(&words, 130.0, 10.0),
            Some("world".to_string())
        );

        // 命中非英文单词 → None
        assert_eq!(find_hovered_english_word(&words, 75.0, 10.0), None);

        // 未命中任何单词 → None
        assert_eq!(find_hovered_english_word(&words, 55.0, 10.0), None);
        assert_eq!(find_hovered_english_word(&words, 25.0, 30.0), None);
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn test_ocr_nonexistent_file() {
        let result = perform_ocr("nonexistent.png");
        assert!(result.is_err());
    }
}
