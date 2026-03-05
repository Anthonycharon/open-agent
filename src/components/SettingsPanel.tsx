import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import './SettingsPanel.css';

interface AIModelConfig {
  base_url: string;
  model_name: string;
  temperature: number;
  max_tokens: number;
}

interface ShortcutConfig {
  screenshot_ocr: string;
  agent_panel: string;
}

interface ModuleConfig {
  browser_enabled: boolean;
  search_enabled: boolean;
  organizer_enabled: boolean;
}

interface AppConfig {
  ai_model: AIModelConfig;
  shortcuts: ShortcutConfig;
  modules: ModuleConfig;
}

interface SettingsPanelProps {
  onClose: () => void;
}

function SettingsPanel({ onClose }: SettingsPanelProps) {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [apiKey, setApiKey] = useState('');
  const [showApiKey, setShowApiKey] = useState(false);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState('');

  // 加载配置
  useEffect(() => {
    loadConfig();
  }, []);

  const loadConfig = async () => {
    try {
      const cfg = await invoke<AppConfig>('get_agent_config');
      setConfig(cfg);

      // 尝试读取 API Key
      try {
        const key = await invoke<string>('retrieve_credential_cmd', {
          service: 'openai',
          username: 'api_key',
        });
        setApiKey(key);
      } catch {
        // API Key 不存在
      }
    } catch (error) {
      setMessage(`加载配置失败: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  const handleSave = async () => {
    if (!config) return;

    setSaving(true);
    setMessage('');

    try {
      // 保存配置
      await invoke('update_agent_config', { config });

      // 保存 API Key
      if (apiKey.trim()) {
        await invoke('store_credential_cmd', {
          service: 'openai',
          username: 'api_key',
          password: apiKey,
        });
      }

      setMessage('✅ 保存成功');
      setTimeout(() => setMessage(''), 3000);
    } catch (error) {
      setMessage(`❌ 保存失败: ${error}`);
    } finally {
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div className="settings-panel">
        <div className="settings-loading">加载中...</div>
      </div>
    );
  }

  if (!config) {
    return (
      <div className="settings-panel">
        <div className="settings-error">配置加载失败</div>
      </div>
    );
  }

  return (
    <div className="settings-panel">
      <div className="settings-container">
        <div className="settings-header">
          <h2>⚙️ 设置</h2>
          <button className="close-btn" onClick={onClose}>✕</button>
        </div>

        <div className="settings-content">
        {/* AI 模型配置 */}
        <section className="settings-section">
          <h3>🤖 AI 模型配置</h3>

          <div className="form-group">
            <label>API Base URL</label>
            <input
              type="text"
              value={config.ai_model.base_url}
              onChange={(e) => setConfig({
                ...config,
                ai_model: { ...config.ai_model, base_url: e.target.value }
              })}
              placeholder="https://api.openai.com/v1"
            />
            <span className="form-hint">兼容 OpenAI API 的服务地址</span>
          </div>

          <div className="form-group">
            <label>API Key</label>
            <div className="input-with-icon">
              <input
                type={showApiKey ? "text" : "password"}
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                placeholder="sk-..."
              />
              <button
                type="button"
                className="toggle-visibility-btn"
                onClick={() => setShowApiKey(!showApiKey)}
                title={showApiKey ? "隐藏" : "显示"}
              >
                {showApiKey ? '👁️' : '👁️‍🗨️'}
              </button>
            </div>
            <span className="form-hint">API 密钥（安全存储在 Windows 凭证管理器）</span>
          </div>

          <div className="form-group">
            <label>模型名称</label>
            <input
              type="text"
              value={config.ai_model.model_name}
              onChange={(e) => setConfig({
                ...config,
                ai_model: { ...config.ai_model, model_name: e.target.value }
              })}
              placeholder="gpt-4"
            />
          </div>

          <div className="form-row">
            <div className="form-group">
              <label>Temperature</label>
              <input
                type="number"
                min="0"
                max="2"
                step="0.1"
                value={config.ai_model.temperature}
                onChange={(e) => setConfig({
                  ...config,
                  ai_model: { ...config.ai_model, temperature: parseFloat(e.target.value) }
                })}
              />
            </div>

            <div className="form-group">
              <label>Max Tokens</label>
              <input
                type="number"
                min="100"
                max="32000"
                step="100"
                value={config.ai_model.max_tokens}
                onChange={(e) => setConfig({
                  ...config,
                  ai_model: { ...config.ai_model, max_tokens: parseInt(e.target.value) }
                })}
              />
            </div>
          </div>
        </section>

        {/* 快捷键配置 */}
        <section className="settings-section">
          <h3>⌨️ 快捷键配置</h3>

          <div className="form-group">
            <label>截图 OCR</label>
            <input
              type="text"
              value={config.shortcuts.screenshot_ocr}
              readOnly
              disabled
            />
            <span className="form-hint">当前固定为 F4（未来版本支持自定义）</span>
          </div>

          <div className="form-group">
            <label>Agent 面板</label>
            <input
              type="text"
              value={config.shortcuts.agent_panel}
              readOnly
              disabled
            />
            <span className="form-hint">当前固定为 F5（未来版本支持自定义）</span>
          </div>
        </section>

        {/* 模块配置 */}
        <section className="settings-section">
          <h3>🔧 功能模块</h3>

          <div className="form-checkbox">
            <input
              type="checkbox"
              id="browser-enabled"
              checked={config.modules.browser_enabled}
              onChange={(e) => setConfig({
                ...config,
                modules: { ...config.modules, browser_enabled: e.target.checked }
              })}
            />
            <label htmlFor="browser-enabled">浏览器自动化</label>
          </div>

          <div className="form-checkbox">
            <input
              type="checkbox"
              id="search-enabled"
              checked={config.modules.search_enabled}
              onChange={(e) => setConfig({
                ...config,
                modules: { ...config.modules, search_enabled: e.target.checked }
              })}
            />
            <label htmlFor="search-enabled">内容搜索</label>
          </div>

          <div className="form-checkbox">
            <input
              type="checkbox"
              id="organizer-enabled"
              checked={config.modules.organizer_enabled}
              onChange={(e) => setConfig({
                ...config,
                modules: { ...config.modules, organizer_enabled: e.target.checked }
              })}
            />
            <label htmlFor="organizer-enabled">桌面整理</label>
          </div>
        </section>
        </div>

        {message && (
          <div className={`settings-message ${message.startsWith('✅') ? 'success' : 'error'}`}>
            {message}
          </div>
        )}

        <div className="settings-footer">
          <button className="btn-secondary" onClick={onClose}>取消</button>
          <button className="btn-primary" onClick={handleSave} disabled={saving}>
            {saving ? '保存中...' : '保存'}
          </button>
        </div>
      </div>
    </div>
  );
}

export default SettingsPanel;

