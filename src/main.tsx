import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import ScreenshotPreview from './ScreenshotPreview.tsx'
import AgentPanel from './pages/AgentPanel.tsx'

// 获取完整 URL 用于调试
const fullUrl = window.location.href;
const pathname = window.location.pathname;
const search = window.location.search;

console.log('[Router] 完整 URL:', fullUrl);
console.log('[Router] pathname:', pathname);
console.log('[Router] search:', search);

// 判断是否是 screenshot-preview 路由
// 同时检查 pathname 和 URL 中是否包含 screenshot-preview
const isScreenshotPreview =
  pathname === '/screenshot-preview' ||
  pathname.includes('screenshot-preview') ||
  fullUrl.includes('screenshot-preview');

// 判断是否是 agent-panel 路由
const isAgentPanel =
  pathname === '/agent-panel' ||
  pathname.includes('agent-panel') ||
  fullUrl.includes('agent-panel');

console.log('[Router] isScreenshotPreview:', isScreenshotPreview);
console.log('[Router] isAgentPanel:', isAgentPanel);

function Router() {
  if (isScreenshotPreview) {
    console.log('[Router] 渲染 ScreenshotPreview');
    return <ScreenshotPreview />;
  }
  if (isAgentPanel) {
    console.log('[Router] 渲染 AgentPanel');
    return <AgentPanel />;
  }
  console.log('[Router] 渲染 App');
  return <App />;
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Router />
  </StrictMode>,
)
