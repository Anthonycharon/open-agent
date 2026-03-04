use anyhow::{Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use walkdir::WalkDir;

/// 搜索模块
pub struct SearchModule;

/// 文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified: i64,
    pub is_dir: bool,
}

/// 搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub file_path: String,
    pub line_number: Option<usize>,
    pub content: Option<String>,
    pub match_text: String,
}

impl SearchModule {
    /// 创建新的搜索模块
    pub fn new() -> Self {
        Self
    }

    /// 搜索文件（按文件名）
    pub fn search_files(&self, query: &str, path: &str) -> Result<Vec<FileInfo>> {
        log::info!("[搜索] 搜索文件: query='{}', path='{}'", query, path);

        // 编译正则表达式
        let regex = Regex::new(query)
            .context(format!("无效的正则表达式: {}", query))?;

        let mut results = Vec::new();
        let search_path = if path.is_empty() || path == "." {
            std::env::current_dir()?
        } else {
            PathBuf::from(path)
        };

        // 遍历目录
        for entry in WalkDir::new(&search_path)
            .max_depth(10) // 限制深度避免过深
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let file_name = entry.file_name().to_string_lossy();

            // 匹配文件名
            if regex.is_match(&file_name) {
                let metadata = entry.metadata()?;

                results.push(FileInfo {
                    path: entry.path().to_string_lossy().to_string(),
                    name: file_name.to_string(),
                    size: metadata.len(),
                    modified: metadata
                        .modified()?
                        .duration_since(std::time::UNIX_EPOCH)?
                        .as_secs() as i64,
                    is_dir: metadata.is_dir(),
                });
            }
        }

        log::info!("[搜索] 找到 {} 个匹配文件", results.len());
        Ok(results)
    }

    /// 搜索文件内容
    pub fn search_content(&self, query: &str, path: &str) -> Result<Vec<SearchResult>> {
        log::info!("[搜索] 搜索内容: query='{}', path='{}'", query, path);

        // 编译正则表达式
        let regex = Regex::new(query)
            .context(format!("无效的正则表达式: {}", query))?;

        let mut results = Vec::new();
        let search_path = if path.is_empty() || path == "." {
            std::env::current_dir()?
        } else {
            PathBuf::from(path)
        };

        // 遍历目录
        for entry in WalkDir::new(&search_path)
            .max_depth(10)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            // 只处理文件
            if !entry.file_type().is_file() {
                continue;
            }

            // 跳过二进制文件和大文件
            if let Ok(metadata) = entry.metadata() {
                if metadata.len() > 10 * 1024 * 1024 {
                    // 跳过大于 10MB 的文件
                    continue;
                }
            }

            let file_path = entry.path();

            // 尝试读取文件内容
            if let Ok(content) = std::fs::read_to_string(file_path) {
                // 逐行搜索
                for (line_num, line) in content.lines().enumerate() {
                    if let Some(mat) = regex.find(line) {
                        results.push(SearchResult {
                            file_path: file_path.to_string_lossy().to_string(),
                            line_number: Some(line_num + 1),
                            content: Some(line.to_string()),
                            match_text: mat.as_str().to_string(),
                        });

                        // 限制每个文件最多返回 10 个匹配
                        if results.iter().filter(|r| r.file_path == file_path.to_string_lossy()).count() >= 10 {
                            break;
                        }
                    }
                }
            }

            // 限制总结果数量
            if results.len() >= 100 {
                log::warn!("[搜索] 结果数量达到上限 100，停止搜索");
                break;
            }
        }

        log::info!("[搜索] 找到 {} 个匹配内容", results.len());
        Ok(results)
    }
}

// ============================================================================
// 网络搜索
// ============================================================================

/// 搜索引擎类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchEngine {
    Google,
    Bing,
    Baidu,
}

/// 网络搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

impl SearchModule {
    /// 网络搜索
    pub async fn web_search(
        &self,
        query: &str,
        engine: SearchEngine,
    ) -> Result<Vec<WebSearchResult>> {
        log::info!("[搜索] 网络搜索: query='{}', engine={:?}", query, engine);

        let search_url = match engine {
            SearchEngine::Google => {
                format!("https://www.google.com/search?q={}", urlencoding::encode(query))
            }
            SearchEngine::Bing => {
                format!("https://www.bing.com/search?q={}", urlencoding::encode(query))
            }
            SearchEngine::Baidu => {
                format!("https://www.baidu.com/s?wd={}", urlencoding::encode(query))
            }
        };

        log::info!("[搜索] 搜索 URL: {}", search_url);

        // 使用 reqwest 获取搜索结果页面
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .timeout(std::time::Duration::from_secs(10))
            .build()?;

        let response = client
            .get(&search_url)
            .send()
            .await
            .context("请求搜索引擎失败")?;

        let html = response.text().await.context("读取响应失败")?;

        // 解析搜索结果
        let results = self.parse_search_results(&html, &engine)?;

        log::info!("[搜索] 找到 {} 个网络搜索结果", results.len());
        Ok(results)
    }

    /// 解析搜索结果（简单的正则匹配）
    fn parse_search_results(
        &self,
        html: &str,
        engine: &SearchEngine,
    ) -> Result<Vec<WebSearchResult>> {
        let mut results = Vec::new();

        match engine {
            SearchEngine::Google => {
                // Google 搜索结果的简单解析
                // 注意：这是一个简化版本，实际使用建议使用 HTML 解析库如 scraper
                let title_regex = Regex::new(r#"<h3[^>]*>(.*?)</h3>"#)?;
                let url_regex = Regex::new(r#"<a[^>]*href="(/url\?q=|)(https?://[^"&]+)"#)?;

                for (i, title_cap) in title_regex.captures_iter(html).enumerate() {
                    if i >= 10 {
                        break; // 限制结果数量
                    }

                    let title = title_cap
                        .get(1)
                        .map(|m| strip_html_tags(m.as_str()))
                        .unwrap_or_default();

                    if let Some(url_cap) = url_regex.captures_iter(html).nth(i) {
                        let url = url_cap.get(2).map(|m| m.as_str()).unwrap_or_default();

                        results.push(WebSearchResult {
                            title,
                            url: url.to_string(),
                            snippet: String::new(),
                        });
                    }
                }
            }
            SearchEngine::Bing => {
                // Bing 搜索结果解析
                let result_regex = Regex::new(r#"<h2><a[^>]*href="([^"]+)"[^>]*>(.*?)</a>"#)?;

                for cap in result_regex.captures_iter(html).take(10) {
                    let url = cap.get(1).map(|m| m.as_str()).unwrap_or_default();
                    let title = cap
                        .get(2)
                        .map(|m| strip_html_tags(m.as_str()))
                        .unwrap_or_default();

                    results.push(WebSearchResult {
                        title,
                        url: url.to_string(),
                        snippet: String::new(),
                    });
                }
            }
            SearchEngine::Baidu => {
                // 百度搜索结果解析
                let result_regex = Regex::new(r#"<h3[^>]*><a[^>]*href="([^"]+)"[^>]*>(.*?)</a>"#)?;

                for cap in result_regex.captures_iter(html).take(10) {
                    let url = cap.get(1).map(|m| m.as_str()).unwrap_or_default();
                    let title = cap
                        .get(2)
                        .map(|m| strip_html_tags(m.as_str()))
                        .unwrap_or_default();

                    results.push(WebSearchResult {
                        title,
                        url: url.to_string(),
                        snippet: String::new(),
                    });
                }
            }
        }

        Ok(results)
    }
}

/// 移除 HTML 标签
fn strip_html_tags(html: &str) -> String {
    let tag_regex = Regex::new(r"<[^>]+>").unwrap();
    tag_regex.replace_all(html, "").to_string()
}

