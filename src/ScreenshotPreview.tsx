import { useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { convertFileSrc } from '@tauri-apps/api/core';

// ============================================================================
// 常量
// ============================================================================

/** OCR 文本区域高度（有文本时） */
const OCR_AREA_HEIGHT_WITH_TEXT = 150;

/** OCR 文本区域高度（无文本时） */
const OCR_AREA_HEIGHT_EMPTY = 50;

// ============================================================================
// 组件
// ============================================================================

function ScreenshotPreview() {
  // 解析 URL 参数
  const params = new URLSearchParams(window.location.search);
  const imagePath = params.get('path') || '';
  const height = parseInt(params.get('height') || '400', 10);
  const ocrText = params.get('ocr_text') || '';

  // 转换本地文件路径为可访问 URL
  const imageUrl = imagePath ? convertFileSrc(imagePath) : '';

  console.log('[预览] 组件加载', {
    imagePath,
    height,
    ocrTextLength: ocrText.length,
  });

  // 关闭窗口并清理临时文件
  const closeWindow = useCallback(async () => {
    console.log('[预览] 关闭窗口');

    if (imagePath) {
      try {
        await invoke('cleanup_screenshot', { path: imagePath });
        console.log('[预览] 临时文件已清理');
      } catch (e) {
        console.error('[预览] 清理临时文件失败:', e);
      }
    }

    const currentWindow = getCurrentWindow();
    await currentWindow.close();
  }, [imagePath]);

  // 注册键盘和焦点事件
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        console.log('[预览] ESC 键按下');
        closeWindow();
      }
    };

    window.addEventListener('keydown', handleKeyDown);

    // 监听窗口焦点变化
    const currentWindow = getCurrentWindow();
    const unlistenBlur = currentWindow.onFocusChanged(({ payload: focused }) => {
      if (!focused) {
        console.log('[预览] 窗口失去焦点');
        closeWindow();
      }
    });

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      unlistenBlur.then((fn) => fn());
    };
  }, [closeWindow]);

  // 计算 OCR 区域高度
  const ocrAreaHeight = ocrText
    ? OCR_AREA_HEIGHT_WITH_TEXT
    : OCR_AREA_HEIGHT_EMPTY;

  return (
    <div style={styles.container}>
      {/* 图片区域 */}
      <div style={{ ...styles.imageContainer, height: `${height}px` }}>
        {imageUrl && (
          <img src={imageUrl} alt="Screenshot" style={styles.image} />
        )}
      </div>

      {/* OCR 文本区域 */}
      <div style={{ ...styles.ocrContainer, height: `${ocrAreaHeight}px` }}>
        {ocrText ? (
          <pre style={styles.ocrText}>{ocrText}</pre>
        ) : (
          <div style={styles.ocrEmpty}>未识别到文本</div>
        )}
      </div>
    </div>
  );
}

// ============================================================================
// 样式
// ============================================================================

const styles: Record<string, React.CSSProperties> = {
  container: {
    width: '100vw',
    height: '100vh',
    margin: 0,
    padding: 0,
    overflow: 'hidden',
    backgroundColor: '#1a1a1a',
    display: 'flex',
    flexDirection: 'column',
  },
  imageContainer: {
    width: '100%',
    flexShrink: 0,
    backgroundColor: '#000',
  },
  image: {
    width: '100%',
    height: '100%',
    objectFit: 'contain',
  },
  ocrContainer: {
    width: '100%',
    backgroundColor: 'rgba(0, 0, 0, 0.85)',
    borderTop: '1px solid #333',
    overflow: 'auto',
    padding: '8px 12px',
    boxSizing: 'border-box',
  },
  ocrText: {
    margin: 0,
    padding: 0,
    color: '#e0e0e0',
    fontSize: '13px',
    lineHeight: '1.5',
    fontFamily: 'Consolas, "Microsoft YaHei", monospace',
    whiteSpace: 'pre-wrap',
    wordBreak: 'break-word',
    userSelect: 'text',
    cursor: 'text',
  },
  ocrEmpty: {
    color: '#888',
    fontSize: '13px',
    fontStyle: 'italic',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    height: '100%',
  },
};

export default ScreenshotPreview;
