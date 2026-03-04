use anyhow::{Context, Result};

#[cfg(target_os = "windows")]
use windows::{
    core::PWSTR,
    Win32::Foundation::ERROR_NOT_FOUND,
    Win32::Security::Credentials::*,
};

/// 存储凭证到 Windows Credential Manager
#[cfg(target_os = "windows")]
pub fn store_credential(service: &str, username: &str, password: &str) -> Result<()> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    let target_name = format!("HoverTranslate:{}:{}", service, username);
    let target_name_wide: Vec<u16> = OsStr::new(&target_name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let password_wide: Vec<u16> = OsStr::new(password)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let credential = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_name_wide.as_ptr() as *mut u16),
        Comment: PWSTR::null(),
        LastWritten: Default::default(),
        CredentialBlobSize: (password_wide.len() * 2) as u32,
        CredentialBlob: password_wide.as_ptr() as *mut u8,
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        AttributeCount: 0,
        Attributes: std::ptr::null_mut(),
        TargetAlias: PWSTR::null(),
        UserName: PWSTR::null(),
    };

    unsafe {
        CredWriteW(&credential, 0)
            .context("写入凭证失败")?;
    }

    log::info!("[凭证] 凭证存储成功: {}", target_name);
    Ok(())
}

/// 从 Windows Credential Manager 读取凭证
#[cfg(target_os = "windows")]
pub fn retrieve_credential(service: &str, username: &str) -> Result<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::slice;

    let target_name = format!("HoverTranslate:{}:{}", service, username);
    let target_name_wide: Vec<u16> = OsStr::new(&target_name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut credential_ptr: *mut CREDENTIALW = std::ptr::null_mut();

    unsafe {
        let result = CredReadW(
            PWSTR(target_name_wide.as_ptr() as *mut u16),
            CRED_TYPE_GENERIC,
            0,
            &mut credential_ptr,
        );

        if result.is_err() {
            let error = windows::core::Error::from_win32();
            if error.code() == ERROR_NOT_FOUND.to_hresult() {
                anyhow::bail!("凭证不存在: {}", target_name);
            }
            return Err(error.into());
        }

        let credential = &*credential_ptr;
        let password_bytes = slice::from_raw_parts(
            credential.CredentialBlob,
            credential.CredentialBlobSize as usize,
        );

        let password_wide: Vec<u16> = password_bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_ne_bytes([chunk[0], chunk[1]]))
            .collect();

        let password = String::from_utf16_lossy(&password_wide)
            .trim_end_matches('\0')
            .to_string();

        CredFree(credential_ptr as *const _);

        log::info!("[凭证] 凭证读取成功: {}", target_name);
        Ok(password)
    }
}

/// 删除凭证
#[cfg(target_os = "windows")]
pub fn delete_credential(service: &str, username: &str) -> Result<()> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    let target_name = format!("HoverTranslate:{}:{}", service, username);
    let target_name_wide: Vec<u16> = OsStr::new(&target_name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        CredDeleteW(
            PWSTR(target_name_wide.as_ptr() as *mut u16),
            CRED_TYPE_GENERIC,
            0,
        )
        .context("删除凭证失败")?;
    }

    log::info!("[凭证] 凭证删除成功: {}", target_name);
    Ok(())
}

// 非 Windows 平台的占位实现
#[cfg(not(target_os = "windows"))]
pub fn store_credential(_service: &str, _username: &str, _password: &str) -> Result<()> {
    anyhow::bail!("凭证管理仅支持 Windows 平台")
}

#[cfg(not(target_os = "windows"))]
pub fn retrieve_credential(_service: &str, _username: &str) -> Result<String> {
    anyhow::bail!("凭证管理仅支持 Windows 平台")
}

#[cfg(not(target_os = "windows"))]
pub fn delete_credential(_service: &str, _username: &str) -> Result<()> {
    anyhow::bail!("凭证管理仅支持 Windows 平台")
}

