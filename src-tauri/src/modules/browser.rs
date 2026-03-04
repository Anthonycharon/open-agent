use anyhow::{Context, Result};
use headless_chrome::{Browser, LaunchOptions, Tab};
use std::collections::HashMap;
use std::sync::Arc;

/// 浏览器模块
pub struct BrowserModule {
    browser: Option<Browser>,
}

impl BrowserModule {
    /// 创建新的浏览器模块
    pub fn new() -> Self {
        Self { browser: None }
    }

    /// 获取或创建浏览器实例
    fn get_browser(&mut self) -> Result<&Browser> {
        if self.browser.is_none() {
            log::info!("[浏览器] 启动浏览器实例");
            let options = LaunchOptions::default_builder()
                .headless(false) // 显示浏览器窗口，方便调试
                .build()
                .context("构建启动选项失败")?;

            let browser = Browser::new(options)
                .context("启动浏览器失败")?;

            self.browser = Some(browser);
        }

        Ok(self.browser.as_ref().unwrap())
    }

    /// 获取当前活动标签页
    fn get_active_tab(&mut self) -> Result<Arc<Tab>> {
        let browser = self.get_browser()?;
        let tabs = browser.get_tabs();
        let tabs_lock = tabs.lock().unwrap();

        if tabs_lock.is_empty() {
            drop(tabs_lock); // 释放锁
            log::info!("[浏览器] 创建新标签页");
            browser.new_tab().context("创建新标签页失败")
        } else {
            Ok(tabs_lock[0].clone())
        }
    }

    /// 导航到指定 URL
    pub fn navigate(&mut self, url: &str) -> Result<()> {
        log::info!("[浏览器] 导航到: {}", url);
        let tab = self.get_active_tab()?;

        tab.navigate_to(url)
            .context("导航失败")?;

        tab.wait_until_navigated()
            .context("等待页面加载失败")?;

        log::info!("[浏览器] 页面加载完成");
        Ok(())
    }

    /// 填写表单
    pub fn fill_form(&mut self, selectors: HashMap<String, String>) -> Result<()> {
        log::info!("[浏览器] 填写表单，字段数: {}", selectors.len());
        let tab = self.get_active_tab()?;

        for (selector, value) in selectors {
            log::debug!("[浏览器] 填写字段: {} = {}", selector, value);

            // 等待元素出现
            let element = tab
                .wait_for_element(&selector)
                .context(format!("等待元素失败: {}", selector))?;

            // 输入值
            element
                .type_into(&value)
                .context(format!("输入值失败: {}", selector))?;
        }

        log::info!("[浏览器] 表单填写完成");
        Ok(())
    }

    /// 点击元素
    pub fn click(&mut self, selector: &str) -> Result<()> {
        log::info!("[浏览器] 点击元素: {}", selector);
        let tab = self.get_active_tab()?;

        let element = tab
            .wait_for_element(selector)
            .context(format!("等待元素失败: {}", selector))?;

        element
            .click()
            .context(format!("点击元素失败: {}", selector))?;

        log::info!("[浏览器] 点击完成");
        Ok(())
    }

    /// 截图
    pub fn screenshot(&mut self) -> Result<Vec<u8>> {
        log::info!("[浏览器] 截取页面截图");
        let tab = self.get_active_tab()?;

        let screenshot_data = tab
            .capture_screenshot(
                headless_chrome::protocol::cdp::Page::CaptureScreenshotFormatOption::Png,
                None,
                None,
                true,
            )
            .context("截图失败")?;

        log::info!("[浏览器] 截图完成，大小: {} bytes", screenshot_data.len());
        Ok(screenshot_data)
    }

    /// 获取页面内容
    pub fn get_page_content(&mut self) -> Result<String> {
        log::info!("[浏览器] 获取页面内容");
        let tab = self.get_active_tab()?;

        let content = tab
            .get_content()
            .context("获取页面内容失败")?;

        log::info!("[浏览器] 页面内容获取完成，长度: {} 字符", content.len());
        Ok(content)
    }

    /// 关闭浏览器
    pub fn close(&mut self) -> Result<()> {
        if let Some(browser) = self.browser.take() {
            log::info!("[浏览器] 关闭浏览器实例");
            drop(browser);
        }
        Ok(())
    }
}

impl Drop for BrowserModule {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

// ============================================================================
// 登录场景实现
// ============================================================================

/// 登录凭证
#[derive(Debug, Clone)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

impl BrowserModule {
    /// 自动登录（预定义网站）
    pub fn auto_login(&mut self, site: &str, credentials: &Credentials) -> Result<()> {
        log::info!("[浏览器] 开始自动登录: {}", site);

        match site.to_lowercase().as_str() {
            "zhihu" | "知乎" => self.login_zhihu(credentials),
            "xiaohongshu" | "小红书" => self.login_xiaohongshu(credentials),
            "baidu" | "百度" => self.login_baidu(credentials),
            _ => anyhow::bail!("不支持的网站: {}", site),
        }
    }

    /// 知乎登录
    fn login_zhihu(&mut self, credentials: &Credentials) -> Result<()> {
        log::info!("[浏览器] 知乎登录流程");

        // 1. 打开登录页
        self.navigate("https://www.zhihu.com/signin")?;

        // 等待页面加载
        std::thread::sleep(std::time::Duration::from_secs(2));

        // 2. 填写表单
        let mut form = HashMap::new();
        form.insert("input[name='username']".to_string(), credentials.username.clone());
        form.insert("input[name='password']".to_string(), credentials.password.clone());

        self.fill_form(form)?;

        // 3. 点击登录按钮
        self.click("button[type='submit']")?;

        // 等待登录完成
        std::thread::sleep(std::time::Duration::from_secs(3));

        log::info!("[浏览器] 知乎登录完成");
        Ok(())
    }

    /// 小红书登录
    fn login_xiaohongshu(&mut self, credentials: &Credentials) -> Result<()> {
        log::info!("[浏览器] 小红书登录流程");

        // 1. 打开登录页
        self.navigate("https://www.xiaohongshu.com/login")?;

        // 等待页面加载
        std::thread::sleep(std::time::Duration::from_secs(2));

        // 2. 填写表单
        let mut form = HashMap::new();
        form.insert("input[type='text']".to_string(), credentials.username.clone());
        form.insert("input[type='password']".to_string(), credentials.password.clone());

        self.fill_form(form)?;

        // 3. 点击登录按钮
        self.click("button.login-btn")?;

        // 等待登录完成
        std::thread::sleep(std::time::Duration::from_secs(3));

        log::info!("[浏览器] 小红书登录完成");
        Ok(())
    }

    /// 百度登录
    fn login_baidu(&mut self, credentials: &Credentials) -> Result<()> {
        log::info!("[浏览器] 百度登录流程");

        // 1. 打开登录页
        self.navigate("https://passport.baidu.com/v2/?login")?;

        // 等待页面加载
        std::thread::sleep(std::time::Duration::from_secs(2));

        // 2. 切换到用户名登录
        let _ = self.click("#TANGRAM__PSP_11__footerULoginBtn");

        std::thread::sleep(std::time::Duration::from_secs(1));

        // 3. 填写表单
        let mut form = HashMap::new();
        form.insert("#TANGRAM__PSP_11__userName".to_string(), credentials.username.clone());
        form.insert("#TANGRAM__PSP_11__password".to_string(), credentials.password.clone());

        self.fill_form(form)?;

        // 4. 点击登录按钮
        self.click("#TANGRAM__PSP_11__submit")?;

        // 等待登录完成
        std::thread::sleep(std::time::Duration::from_secs(3));

        log::info!("[浏览器] 百度登录完成");
        Ok(())
    }
}

