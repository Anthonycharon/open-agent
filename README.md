# OpenAgent

**OpenAgent** 是一个基于 **Tauri 2 框架**的智能桌面 Agent 应用，集成了 AI Agent 个人助理、全局快捷键触发、屏幕截图 OCR 识别、网络搜索和浏览器自动化等功能。

## ✨ 特性

- 🚀 **基于 Tauri 2** - 轻量级、高性能的桌面应用框架
- 🤖 **AI Agent 个人助理** - 支持多模块协作的任务执行
- ⌨️ **全局快捷键** - F4 截图 OCR、F5 打开 Agent 面板
- 📸 **屏幕截图 OCR** - 鼠标悬停位置的英文单词识别
- 🔍 **网络搜索** - 集成 Exa API 实现智能搜索
- 🔐 **安全凭证** - Windows 凭证管理器存储 API Key
- ⚙️ **配置热更新** - 无需重启应用即可更新配置

## 🏗️ 架构

### 技术栈

- **前端**: React 19 + TypeScript + Vite
- **后端**: Rust + Tauri 2
- **AI 客户端**: OpenAI API 兼容接口
- **OCR**: Windows.Media.Ocr (WinRT API)
- **搜索**: Exa AI Search API

### 核心功能

| 快捷键 | 功能 | 描述 |
|--------|------|------|
| `F4` | 截图 OCR | 截取鼠标中心区域，识别悬停的英文单词并显示 tooltip |
| `F5` | Agent 面板 | 显示/隐藏 AI Agent 交互界面 |

### 后端模块 (`src-tauri/src/`)

| 模块 | 职责 |
|------|------|
| `agent/` | AI Agent 调度器和任务执行器 |
| `modules/` | 浏览器自动化、搜索、信息整理模块 |
| `infrastructure/` | AI 客户端、配置管理、凭证存储 |
| `screenshot.rs` | 屏幕截图（鼠标位置中心 600x400 区域） |
| `ocr.rs` | OCR 识别（Windows.Media.Ocr） |

### 前端组件 (`src/`)

| 组件 | 用途 |
|------|------|
| `AgentPanel.tsx` | AI Agent 主界面，支持对话和任务执行 |
| `SettingsPanel.tsx` | 配置面板（API Key、模型选择等） |
| `ResultDisplay.tsx` | 任务结果展示 |
| `TaskHistory.tsx` | 任务历史记录 |
| `ScreenshotPreview.tsx` | 截图预览 + OCR 结果展示 |

## 🚀 快速开始

### 环境要求

- Node.js 18+
- Rust 1.70+
- Windows 10/11（OCR 功能需要 Windows）

### 安装依赖

```bash
npm install
```

### 开发模式

```bash
# 启动 Tauri 开发服务器（前端 + 后端热重载）
npm run tauri:dev
```

### 生产构建

```bash
# 构建应用安装包
npm run tauri:build
```

## ⚙️ 配置

### API Key 配置

1. 按 `F5` 打开 Agent 面板
2. 进入设置页面
3. 输入你的 OpenAI API Key
4. 凭证会自动保存到 Windows 凭证管理器

### 环境变量

```bash
# Exa API Key（用于网络搜索）
EXA_API_KEY=your_exa_api_key
```

## 📜 命令说明

| 命令 | 描述 |
|------|------|
| `npm run dev` | 仅启动 Vite 前端开发服务器 |
| `npm run build` | 构建前端生产版本 |
| `npm run tauri:dev` | 启动 Tauri 开发模式（推荐） |
| `npm run tauri:build` | 构建生产安装包 |
| `npm run lint` | 代码检查 |

## 📁 项目结构

```
open-agent/
├── src/                      # React 前端
│   ├── components/           # 可复用组件
│   ├── pages/               # 页面组件
│   ├── App.tsx              # 主应用组件
│   └── main.tsx             # 入口文件
├── src-tauri/               # Rust 后端
│   ├── src/
│   │   ├── agent/           # Agent 调度与执行
│   │   ├── modules/         # 功能模块
│   │   ├── infrastructure/  # 基础设施
│   │   ├── lib.rs           # Tauri 命令定义
│   │   └── main.rs          # 应用入口
│   └── tauri.conf.json      # Tauri 配置
├── package.json
└── README.md
```

## 🤝 贡献

欢迎提交 Issue 和 Pull Request!

## 📄 许可证

MIT License
