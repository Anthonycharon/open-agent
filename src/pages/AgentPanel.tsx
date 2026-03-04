import { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import SettingsPanel from '../components/SettingsPanel';
import ConfirmDialog from '../components/ConfirmDialog';
import ResultDisplay from '../components/ResultDisplay';
import TaskHistory from '../components/TaskHistory';
import { useConfirm } from '../hooks/useConfirm';
import './AgentPanel.css';

interface Message {
  role: 'user' | 'assistant' | 'system';
  content: string;
  timestamp: string;
  data?: any;
}

interface TaskResult {
  task_id: string;
  success: boolean;
  message: string;
  data?: any;
}

function AgentPanel() {
  const [input, setInput] = useState('');
  const [messages, setMessages] = useState<Message[]>([]);
  const [isProcessing, setIsProcessing] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [showHistory, setShowHistory] = useState(false);
  const [theme, setTheme] = useState<'light' | 'dark'>('dark');
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const { confirmState, confirm } = useConfirm();

  // 自动滚动到底部
  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  };

  useEffect(() => {
    scrollToBottom();
  }, [messages]);

  // 添加欢迎消息
  useEffect(() => {
    setMessages([
      {
        role: 'system',
        content: '你好！我是你的个人助理 Agent。我可以帮你：\n\n' +
          '🌐 浏览器自动化（登录网站、填写表单）\n' +
          '🔍 内容搜索（本地文件、网络搜索）\n' +
          '📁 桌面整理（文件分类、查找重复）\n\n' +
          '请输入你的指令，例如：\n' +
          '• "帮我登录知乎"\n' +
          '• "搜索桌面上的PDF文件"\n' +
          '• "整理下载文件夹"\n' +
          '• "查找重复的图片"',
        timestamp: new Date().toLocaleTimeString(),
      },
    ]);
  }, []);

  // 处理用户输入
  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!input.trim() || isProcessing) return;

    // 检测敏感操作关键词
    const sensitiveKeywords = ['删除', '登录', '整理', '移动文件', '清理'];
    const isSensitive = sensitiveKeywords.some(keyword => input.includes(keyword));

    // 如果是敏感操作，先确认
    if (isSensitive) {
      const confirmed = await confirm({
        title: '确认操作',
        message: `你即将执行：${input}\n\n这可能会修改文件或访问敏感信息，是否继续？`,
        type: 'warning',
        confirmText: '继续执行',
        cancelText: '取消',
      });

      if (!confirmed) {
        return;
      }
    }

    const userMessage: Message = {
      role: 'user',
      content: input,
      timestamp: new Date().toLocaleTimeString(),
    };

    setMessages((prev) => [...prev, userMessage]);
    setInput('');
    setIsProcessing(true);

    try {
      const result = await invoke<TaskResult>('execute_agent_task', {
        input: input,
      });

      const assistantMessage: Message = {
        role: 'assistant',
        content: result.success
          ? `✅ ${result.message}`
          : `❌ ${result.message}`,
        timestamp: new Date().toLocaleTimeString(),
        data: result.data,
      };

      setMessages((prev) => [...prev, assistantMessage]);
    } catch (error) {
      const errorMessage: Message = {
        role: 'assistant',
        content: `❌ 执行失败: ${error}`,
        timestamp: new Date().toLocaleTimeString(),
      };
      setMessages((prev) => [...prev, errorMessage]);
    } finally {
      setIsProcessing(false);
    }
  };

  return (
    <div className={`agent-panel theme-${theme}`}>
      <div className="agent-header">
        <h1>🤖 个人助理 Agent</h1>
        <div className="header-actions">
          <button
            className="settings-btn"
            onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}
            title="切换主题"
          >
            {theme === 'dark' ? '☀️' : '🌙'}
          </button>
          <button
            className="settings-btn"
            onClick={() => setShowHistory(!showHistory)}
          >
            📋 历史
          </button>
          <button
            className="settings-btn"
            onClick={() => setShowSettings(!showSettings)}
          >
            ⚙️ 设置
          </button>
        </div>
      </div>

      {showSettings && (
        <SettingsPanel onClose={() => setShowSettings(false)} />
      )}

      {showHistory && (
        <TaskHistory messages={messages} onClose={() => setShowHistory(false)} />
      )}

      <div className="messages-container">
        {messages.map((msg, index) => (
          <div key={index} className={`message message-${msg.role}`}>
            <div className="message-header">
              <span className="message-role">
                {msg.role === 'user' ? '👤 你' : msg.role === 'assistant' ? '🤖 助理' : '💡 系统'}
              </span>
              <span className="message-time">{msg.timestamp}</span>
            </div>
            <div className="message-content">
              {msg.content.split('\n').map((line, i) => (
                <div key={i}>{line}</div>
              ))}
              {msg.data && <ResultDisplay data={msg.data} />}
            </div>
          </div>
        ))}
        <div ref={messagesEndRef} />
      </div>

      <form className="input-form" onSubmit={handleSubmit}>
        <input
          type="text"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="输入指令，例如：帮我登录知乎"
          disabled={isProcessing}
          className="input-field"
        />
        <button type="submit" disabled={isProcessing || !input.trim()} className="submit-btn">
          {isProcessing ? '处理中...' : '发送'}
        </button>
      </form>

      {confirmState.isOpen && (
        <ConfirmDialog
          title={confirmState.title}
          message={confirmState.message}
          type={confirmState.type}
          confirmText={confirmState.confirmText}
          cancelText={confirmState.cancelText}
          onConfirm={confirmState.onConfirm}
          onCancel={confirmState.onCancel}
        />
      )}
    </div>
  );
}

export default AgentPanel;

