import './ResultDisplay.css';

interface ResultDisplayProps {
  data: any;
  type?: 'auto' | 'table' | 'card' | 'list';
}

function ResultDisplay({ data, type = 'auto' }: ResultDisplayProps) {
  if (!data) return null;

  // 自动检测数据类型
  const detectType = () => {
    if (type !== 'auto') return type;

    if (Array.isArray(data)) {
      if (data.length > 0 && typeof data[0] === 'object') {
        return 'table';
      }
      return 'list';
    }

    if (typeof data === 'object') {
      return 'card';
    }

    return 'list';
  };

  const displayType = detectType();

  // 表格展示
  if (displayType === 'table' && Array.isArray(data) && data.length > 0) {
    const keys = Object.keys(data[0]);

    return (
      <div className="result-table-container">
        <table className="result-table">
          <thead>
            <tr>
              {keys.map((key) => (
                <th key={key}>{key}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {data.map((row, index) => (
              <tr key={index}>
                {keys.map((key) => (
                  <td key={key}>{formatValue(row[key])}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    );
  }

  // 卡片展示
  if (displayType === 'card' && typeof data === 'object' && !Array.isArray(data)) {
    return (
      <div className="result-card">
        {Object.entries(data).map(([key, value]) => (
          <div key={key} className="result-card-item">
            <span className="result-card-key">{key}:</span>
            <span className="result-card-value">{formatValue(value)}</span>
          </div>
        ))}
      </div>
    );
  }

  // 列表展示
  if (displayType === 'list') {
    const items = Array.isArray(data) ? data : [data];

    return (
      <ul className="result-list">
        {items.map((item, index) => (
          <li key={index} className="result-list-item">
            {formatValue(item)}
          </li>
        ))}
      </ul>
    );
  }

  // 默认 JSON 展示
  return (
    <pre className="result-json">
      {JSON.stringify(data, null, 2)}
    </pre>
  );
}

// 格式化值
function formatValue(value: any): string {
  if (value === null || value === undefined) return '-';
  if (typeof value === 'boolean') return value ? '✓' : '✗';
  if (typeof value === 'object') return JSON.stringify(value);
  if (typeof value === 'number') {
    // 如果是文件大小，格式化为可读格式
    if (value > 1024 * 1024 * 1024) {
      return `${(value / (1024 * 1024 * 1024)).toFixed(2)} GB`;
    }
    if (value > 1024 * 1024) {
      return `${(value / (1024 * 1024)).toFixed(2)} MB`;
    }
    if (value > 1024) {
      return `${(value / 1024).toFixed(2)} KB`;
    }
    return `${value} B`;
  }
  return String(value);
}

export default ResultDisplay;
