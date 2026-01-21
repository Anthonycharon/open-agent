import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import ScreenshotPreview from './ScreenshotPreview.tsx'

const path = window.location.pathname;

function Router() {
  if (path === '/screenshot-preview') {
    return <ScreenshotPreview />;
  }
  return <App />;
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Router />
  </StrictMode>,
)
