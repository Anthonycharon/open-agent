# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

HoverTranslate 是一个基于 Tauri 2 框架的 Windows 桌面应用，通过全局快捷键（F4）触发屏幕截图并自动进行 OCR 文本识别，在预览窗口中展示结果。

## 常用命令

```bash
# 开发环境启动（前端 + Rust 后端热重载）
npm run tauri:dev

# 生产构建
npm run tauri:build

# 仅前端开发（不启动 Tauri）
npm run dev

# 前端构建
npm run build

# 代码检查
npm run lint
```

## 架构

### 技术栈

- **前端**: React 19 + TypeScript + Vite
- **后端**: Rust + Tauri 2
- **OCR**: Windows.Media.Ocr (WinRT API)
- **截图**: screenshots crate + Windows API

### 核心数据流

```
F4快捷键 → Rust全局快捷键监听 → 截图(鼠标位置中心600x400)
→ OCR文本识别(Windows.Media.Ocr) → 创建预览窗口展示结果
```

### 后端模块 (`src-tauri/src/`)

| 文件 | 职责 |
|------|------|
| `lib.rs` | Tauri 应用初始化、快捷键注册（F4）、窗口管理、命令导出 |
| `screenshot.rs` | 屏幕截图：获取鼠标位置 → 定位屏幕 → 计算截取区域 → 保存临时PNG |
| `ocr.rs` | OCR识别：读取图像 → 调用 WinRT OCR API → 返回识别文本 |
| `main.rs` | Tauri 入口 |

### 前端路由 (`src/`)

| 路由 | 组件 | 用途 |
|------|------|------|
| `/` | `App.tsx` | 主窗口 |
| `/screenshot-preview` | `ScreenshotPreview.tsx` | 截图预览+OCR结果展示（ESC或失焦关闭） |

路由分发在 `main.tsx` 中根据 `window.location.pathname` 决定。

### 窗口架构

应用使用多窗口模式（在 `capabilities/default.json` 中配置）：
- `main`: 主应用窗口
- `screenshot-preview`: 截图预览窗口，由 Rust 端动态创建

### 平台适配

截图和 OCR 模块使用 `#[cfg(target_os = "windows")]` 条件编译，非 Windows 平台提供占位实现。

## 代码规范

### 日志标签

Rust 后端使用中文方括号标签区分模块日志：
- `[截图]` / `[OCR]` / `[触发]` / `[预览]`

### Tauri 命令

前后端通信通过 `#[tauri::command]` 导出的函数，前端使用 `@tauri-apps/api` 调用。

## Git 分支

- **主分支**: `xu`
- **开发分支**: 各成员独立分支（dev-doux, Lau, fml, ts, zzk）
