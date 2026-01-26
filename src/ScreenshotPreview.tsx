import { useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

// ============================================================================
// 组件
// ============================================================================

/**
 * 单词 Tooltip 浮窗组件
 */
function ScreenshotPreview() {
  // 解析 URL 参数
  const params = new URLSearchParams(window.location.search);
  const word = params.get('word') || '';
  const imagePath = params.get('path') || '';

  console.log('[Tooltip] word:', word, 'path:', imagePath);

  // 关闭窗口并清理临时文件
  const closeWindow = useCallback(async () => {
    if (imagePath) {
      try {
        await invoke('cleanup_screenshot', { path: imagePath });
      } catch (e) {
        console.error('[Tooltip] 清理失败:', e);
      }
    }
    const currentWindow = getCurrentWindow();
    await currentWindow.close();
  }, [imagePath]);

  // 注册键盘和焦点事件
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') closeWindow();
    };
    window.addEventListener('keydown', handleKeyDown);

    const currentWindow = getCurrentWindow();
    const unlistenBlur = currentWindow.onFocusChanged(({ payload: focused }) => {
      if (!focused) closeWindow();
    });

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      unlistenBlur.then((fn) => fn());
    };
  }, [closeWindow]);

  return (
    <>
      {/* 内联样式覆盖全局 CSS */}
      <style>{`
        html, body, #root {
          margin: 0 !important;
          padding: 0 !important;
          min-width: unset !important;
          min-height: unset !important;
          width: 100% !important;
          height: 100% !important;
          background: #2d2d2d !important;
          overflow: hidden !important;
        }
      `}</style>
      <div style={containerStyle}>
        <span style={wordStyle}>{word || '...'}</span>
      </div>
    </>
  );
}

// ============================================================================
// 样式（使用内联样式确保优先级）
// ============================================================================

const containerStyle: React.CSSProperties = {
  position: 'fixed',
  top: 0,
  left: 0,
  right: 0,
  bottom: 0,
  margin: 0,
  padding: '10px 16px',
  boxSizing: 'border-box',
  backgroundColor: '#2d2d2d',
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
  overflow: 'hidden',
};

const wordStyle: React.CSSProperties = {
  color: '#ffffff',
  fontSize: '16px',
  fontWeight: 500,
  fontFamily: 'Segoe UI, "Microsoft YaHei", sans-serif',
  whiteSpace: 'nowrap',
  overflow: 'hidden',
  textOverflow: 'ellipsis',
  maxWidth: '100%',
  userSelect: 'text',
  cursor: 'text',
};

export default ScreenshotPreview;
