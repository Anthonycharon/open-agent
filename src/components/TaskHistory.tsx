import { useState, useEffect } from 'react';
import './TaskHistory.css';

interface HistoryItem {
  id: string;
  input: string;
  result: string;
  success: boolean;
  timestamp: string;
}

interface TaskHistoryProps {
  messages: any[];
  onClose: () => void;
}

function TaskHistory({ messages, onClose }: TaskHistoryProps) {
  const [history, setHistory] = useState<HistoryItem[]>([]);

  useEffect(() => {
    // 从消息中提取任务历史
    const items: HistoryItem[] = [];
    for (let i = 0; i < messages.length; i++) {
      const msg = messages[i];
      if (msg.role === 'user') {
        const nextMsg = messages[i + 1];
        if (nextMsg && nextMsg.role === 'assistant') {
          items.push({
            id: `${i}`,
            input: msg.content,
            result: nextMsg.content,
            success: nextMsg.content.startsWith('✅'),
            timestamp: msg.timestamp,
          });
        }
      }
    }
    setHistory(items.reverse());
  }, [messages]);

  return (
    <div className="task-history-overlay" onClick={onClose}>
      <div className="task-history" onClick={(e) => e.stopPropagation()}>
        <div className="task-history-header">
          <h2>📋 任务历史</h2>
          <button className="close-btn" onClick={onClose}>✕</button>
        </div>

        <div className="task-history-content">
          {history.length === 0 ? (
            <div className="task-history-empty">暂无任务历史</div>
          ) : (
            <div className="task-history-list">
              {history.map((item) => (
                <div key={item.id} className={`history-item ${item.success ? 'success' : 'failed'}`}>
                  <div className="history-item-header">
                    <span className="history-item-status">
                      {item.success ? '✅' : '❌'}
                    </span>
                    <span className="history-item-time">{item.timestamp}</span>
                  </div>
                  <div className="history-item-input">
                    <strong>指令：</strong>{item.input}
                  </div>
                  <div className="history-item-result">
                    <strong>结果：</strong>{item.result}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

export default TaskHistory;
