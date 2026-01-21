import { useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { convertFileSrc } from '@tauri-apps/api/core';

function ScreenshotPreview() {
  const params = new URLSearchParams(window.location.search);
  const imagePath = params.get('path') || '';
  const width = parseInt(params.get('width') || '600', 10);
  const height = parseInt(params.get('height') || '400', 10);

  const imageUrl = imagePath ? convertFileSrc(imagePath) : '';

  const closeWindow = async () => {
    if (imagePath) {
      try {
        await invoke('cleanup_screenshot', { path: imagePath });
      } catch (e) {
        console.error('Failed to cleanup screenshot:', e);
      }
    }
    const currentWindow = getCurrentWindow();
    await currentWindow.close();
  };

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        closeWindow();
      }
    };

    const handleBlur = () => {
      closeWindow();
    };

    window.addEventListener('keydown', handleKeyDown);

    const currentWindow = getCurrentWindow();
    const unlistenBlur = currentWindow.onFocusChanged(({ payload: focused }) => {
      if (!focused) {
        closeWindow();
      }
    });

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      unlistenBlur.then(fn => fn());
    };
  }, [imagePath]);

  return (
    <div
      style={{
        width: '100vw',
        height: '100vh',
        margin: 0,
        padding: 0,
        overflow: 'hidden',
        backgroundColor: '#000',
      }}
    >
      {imageUrl && (
        <img
          src={imageUrl}
          alt="Screenshot"
          style={{
            width: '100%',
            height: '100%',
            objectFit: 'contain',
          }}
        />
      )}
    </div>
  );
}

export default ScreenshotPreview;
