use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use sha2::{Sha256, Digest};
use chrono::{DateTime, Local};

/// 文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub extension: String,
    pub modified: String,
    pub created: String,
}

/// 文件分类结果
#[derive(Debug, Serialize, Deserialize)]
pub struct ClassificationResult {
    pub category: String,
    pub files: Vec<FileItem>,
    pub total_size: u64,
}

/// 重复文件组
#[derive(Debug, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub hash: String,
    pub files: Vec<FileItem>,
    pub total_size: u64,
    pub duplicate_count: usize,
}

/// 桌面整理模块
pub struct OrganizerModule;

impl OrganizerModule {
    pub fn new() -> Self {
        Self
    }

    /// 按文件类型分类
    ///
    /// # 参数
    /// - `path`: 要整理的目录路径
    /// - `recursive`: 是否递归子目录
    pub fn organize_by_type(&self, path: &str, recursive: bool) -> Result<Vec<ClassificationResult>> {
        let path = Path::new(path);
        if !path.exists() {
            anyhow::bail!("路径不存在: {}", path.display());
        }

        let mut categories: HashMap<String, Vec<FileItem>> = HashMap::new();

        let walker = if recursive {
            WalkDir::new(path).min_depth(1)
        } else {
            WalkDir::new(path).min_depth(1).max_depth(1)
        };

        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }

            let file_path = entry.path();
            let metadata = fs::metadata(file_path)?;

            let extension = file_path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("无扩展名")
                .to_lowercase();

            let category = self.get_category_by_extension(&extension);

            let file_item = FileItem {
                path: file_path.to_string_lossy().to_string(),
                name: file_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string(),
                size: metadata.len(),
                extension: extension.clone(),
                modified: format_system_time(metadata.modified()?),
                created: format_system_time(metadata.created()?),
            };

            categories.entry(category).or_insert_with(Vec::new).push(file_item);
        }

        let mut results: Vec<ClassificationResult> = categories
            .into_iter()
            .map(|(category, files)| {
                let total_size = files.iter().map(|f| f.size).sum();
                ClassificationResult {
                    category,
                    files,
                    total_size,
                }
            })
            .collect();

        results.sort_by(|a, b| b.total_size.cmp(&a.total_size));
        Ok(results)
    }

    /// 按日期整理文件
    ///
    /// # 参数
    /// - `path`: 要整理的目录路径
    /// - `by_created`: true=按创建日期，false=按修改日期
    pub fn organize_by_date(&self, path: &str, by_created: bool) -> Result<Vec<ClassificationResult>> {
        let path = Path::new(path);
        if !path.exists() {
            anyhow::bail!("路径不存在: {}", path.display());
        }

        let mut date_groups: HashMap<String, Vec<FileItem>> = HashMap::new();

        for entry in WalkDir::new(path)
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }

            let file_path = entry.path();
            let metadata = fs::metadata(file_path)?;

            let date_key = if by_created {
                let created = metadata.created()?;
                format_date_key(created)
            } else {
                let modified = metadata.modified()?;
                format_date_key(modified)
            };

            let extension = file_path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("无扩展名")
                .to_lowercase();

            let file_item = FileItem {
                path: file_path.to_string_lossy().to_string(),
                name: file_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string(),
                size: metadata.len(),
                extension,
                modified: format_system_time(metadata.modified()?),
                created: format_system_time(metadata.created()?),
            };

            date_groups.entry(date_key).or_insert_with(Vec::new).push(file_item);
        }

        let mut results: Vec<ClassificationResult> = date_groups
            .into_iter()
            .map(|(date, files)| {
                let total_size = files.iter().map(|f| f.size).sum();
                ClassificationResult {
                    category: date,
                    files,
                    total_size,
                }
            })
            .collect();

        results.sort_by(|a, b| b.category.cmp(&a.category));
        Ok(results)
    }

    /// 查找重复文件
    ///
    /// # 参数
    /// - `path`: 要扫描的目录路径
    /// - `recursive`: 是否递归子目录
    /// - `min_size`: 最小文件大小（字节），小于此大小的文件不参与比较
    pub fn find_duplicates(&self, path: &str, recursive: bool, min_size: u64) -> Result<Vec<DuplicateGroup>> {
        let path = Path::new(path);
        if !path.exists() {
            anyhow::bail!("路径不存在: {}", path.display());
        }

        let mut hash_map: HashMap<String, Vec<FileItem>> = HashMap::new();

        let walker = if recursive {
            WalkDir::new(path).min_depth(1)
        } else {
            WalkDir::new(path).min_depth(1).max_depth(1)
        };

        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }

            let file_path = entry.path();
            let metadata = fs::metadata(file_path)?;

            // 跳过小文件
            if metadata.len() < min_size {
                continue;
            }

            // 计算文件哈希
            let hash = match calculate_file_hash(file_path) {
                Ok(h) => h,
                Err(e) => {
                    log::warn!("[整理] 无法计算文件哈希 {}: {}", file_path.display(), e);
                    continue;
                }
            };

            let extension = file_path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("无扩展名")
                .to_lowercase();

            let file_item = FileItem {
                path: file_path.to_string_lossy().to_string(),
                name: file_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string(),
                size: metadata.len(),
                extension,
                modified: format_system_time(metadata.modified()?),
                created: format_system_time(metadata.created()?),
            };

            hash_map.entry(hash).or_insert_with(Vec::new).push(file_item);
        }

        // 只保留有重复的文件组
        let duplicates: Vec<DuplicateGroup> = hash_map
            .into_iter()
            .filter(|(_, files)| files.len() > 1)
            .map(|(hash, files)| {
                let total_size = files.iter().map(|f| f.size).sum();
                let duplicate_count = files.len() - 1;
                DuplicateGroup {
                    hash,
                    files,
                    total_size,
                    duplicate_count,
                }
            })
            .collect();

        Ok(duplicates)
    }

    /// 根据扩展名获取文件分类
    fn get_category_by_extension(&self, ext: &str) -> String {
        match ext {
            // 文档
            "doc" | "docx" | "pdf" | "txt" | "rtf" | "odt" | "md" => "文档".to_string(),
            // 表格
            "xls" | "xlsx" | "csv" | "ods" => "表格".to_string(),
            // 演示文稿
            "ppt" | "pptx" | "odp" => "演示文稿".to_string(),
            // 图片
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "svg" | "webp" | "ico" => "图片".to_string(),
            // 视频
            "mp4" | "avi" | "mkv" | "mov" | "wmv" | "flv" | "webm" => "视频".to_string(),
            // 音频
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "wma" | "m4a" => "音频".to_string(),
            // 压缩包
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" => "压缩包".to_string(),
            // 代码
            "rs" | "py" | "js" | "ts" | "java" | "c" | "cpp" | "h" | "hpp" | "go" | "rb" | "php" | "swift" | "kt" => "代码".to_string(),
            // 网页
            "html" | "htm" | "css" | "scss" | "sass" | "less" => "网页".to_string(),
            // 可执行文件
            "exe" | "msi" | "dmg" | "app" | "deb" | "rpm" => "可执行文件".to_string(),
            // 数据库
            "db" | "sqlite" | "sql" | "mdb" => "数据库".to_string(),
            // 配置文件
            "json" | "xml" | "yaml" | "yml" | "toml" | "ini" | "conf" | "config" => "配置文件".to_string(),
            // 其他
            _ => "其他".to_string(),
        }
    }
}

/// 计算文件的 SHA-256 哈希值
fn calculate_file_hash(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path)
        .with_context(|| format!("无法打开文件: {}", path.display()))?;

    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher)
        .with_context(|| format!("无法读取文件: {}", path.display()))?;

    let hash = hasher.finalize();
    Ok(format!("{:x}", hash))
}

/// 格式化系统时间为字符串
fn format_system_time(time: std::time::SystemTime) -> String {
    let datetime: DateTime<Local> = time.into();
    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// 格式化日期键（用于分组）
fn format_date_key(time: std::time::SystemTime) -> String {
    let datetime: DateTime<Local> = time.into();
    datetime.format("%Y-%m").to_string()
}

