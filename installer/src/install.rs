use crate::language::{INSTALLED_FILE, Language};
use crate::shortcut::create_shortcut;
use flate2::read::GzDecoder;
use std::fs;
use std::io::{ErrorKind, Read};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE,
    REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Programs, KF_FLAG_DEFAULT,
    SHGetKnownFolderPath, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{GUID, HSTRING, PCWSTR, w};

pub const APP_NAME: &str = "Puw Player";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_PUBLISHER: &str = "erikpuw";
pub const APP_URL: &str = "https://github.com/erikpuw/puw-player";
pub const EXE_NAME: &str = "puw-player.exe";
pub const UNINSTALLER_NAME: &str = "puw-player-uninstall.exe";
const LICENSE_NAME: &str = "LICENSE.txt";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const PAYLOAD_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.gz"));
const LICENSE_TXT: &str = include_str!("../../LICENSE");
const UNINSTALL_REG_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\PuwPlayer";
const SHORTCUT_NAME: &str = "Puw Player.lnk";
const SHORTCUT_DESC: &str = "Puw Player";

#[derive(Clone, Debug)]
pub struct InstallOptions {
    pub install_dir: PathBuf,
    pub create_start_menu: bool,
    pub create_desktop: bool,
    pub language: Language,
    pub launch_after: bool,
}

pub fn default_install_dir() -> PathBuf {
    if let Ok(pf) = std::env::var("ProgramFiles") {
        PathBuf::from(pf).join(APP_NAME)
    } else {
        PathBuf::from(r"C:\Program Files\Puw Player")
    }
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elev = TOKEN_ELEVATION::default();
        let mut len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elev as *mut TOKEN_ELEVATION).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elev.TokenIsElevated != 0
    }
}

pub fn path_needs_admin(dir: &Path) -> bool {
    let lower = dir.display().to_string().to_ascii_lowercase();
    for env_key in [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "SystemRoot",
        "ProgramData",
    ] {
        if let Ok(root) = std::env::var(env_key) {
            let root_l = root.to_ascii_lowercase();
            if !root_l.is_empty() && (lower == root_l || lower.starts_with(&(root_l + "\\"))) {
                return true;
            }
        }
    }
    false
}

pub fn needs_elevation(opts: &InstallOptions) -> bool {
    path_needs_admin(&opts.install_dir)
}

pub fn relaunch_elevated(args: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot locate installer exe: {e}"))?;
    let exe_h = HSTRING::from(exe.as_os_str());
    let args_h = HSTRING::from(args);
    let r = unsafe {
        ShellExecuteW(
            None,
            w!("runas"),
            &exe_h,
            &args_h,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if (r.0 as isize) <= 32 {
        return Err("UAC elevation was cancelled or denied.".into());
    }
    Ok(())
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0.cast()));
        text.map(PathBuf::from)
    }
}

fn start_menu_shortcut_path(all_users: bool) -> Option<PathBuf> {
    let id = if all_users {
        &FOLDERID_CommonPrograms
    } else {
        &FOLDERID_Programs
    };
    known_folder(id).map(|dir| dir.join(SHORTCUT_NAME))
}

fn desktop_shortcut_path() -> Option<PathBuf> {
    known_folder(&FOLDERID_Desktop).map(|dir| dir.join(SHORTCUT_NAME))
}

fn decompress_payload() -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    GzDecoder::new(PAYLOAD_GZ)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Decompress payload failed: {e}"))?;
    if bytes.is_empty() {
        return Err("Installer payload is missing. Build it with scripts/package.ps1.".into());
    }
    Ok(bytes)
}

fn write_app(install_dir: &Path, app: &[u8], language: Language) -> Result<PathBuf, String> {
    fs::create_dir_all(install_dir)
        .map_err(|e| format!("Cannot create folder {}: {e}", install_dir.display()))?;
    let target_exe = install_dir.join(EXE_NAME);
    let files: [(&str, &[u8]); 3] = [
        (EXE_NAME, app),
        (INSTALLED_FILE, language.code().as_bytes()),
        (LICENSE_NAME, LICENSE_TXT.as_bytes()),
    ];
    for (name, data) in files {
        fs::write(install_dir.join(name), data).map_err(|e| format!("Cannot write {name}: {e}"))?;
    }
    Ok(target_exe)
}

fn remove_app(install_dir: &Path) -> Result<(), String> {
    for name in [EXE_NAME, INSTALLED_FILE, LICENSE_NAME] {
        match fs::remove_file(install_dir.join(name)) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                return Err(format!("Cannot delete {name}: {e}"));
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn stop_running_app() {
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snap, &mut entry).is_ok();
        while more {
            let len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if name.eq_ignore_ascii_case(EXE_NAME)
                && let Ok(h) = OpenProcess(
                    PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
                    false,
                    entry.th32ProcessID,
                )
            {
                let _ = TerminateProcess(h, 0);
                let _ = WaitForSingleObject(h, 3_000);
                let _ = CloseHandle(h);
            }
            more = Process32NextW(snap, &mut entry).is_ok();
        }
        let _ = CloseHandle(snap);
    }
}

pub fn perform_install(opts: &InstallOptions) -> Result<PathBuf, String> {
    let app = decompress_payload()?;
    stop_running_app();
    let target_exe = write_app(&opts.install_dir, &app, opts.language)?;
    let uninstaller_exe = opts.install_dir.join(UNINSTALLER_NAME);
    let self_exe =
        std::env::current_exe().map_err(|e| format!("Cannot locate installer exe: {e}"))?;
    if self_exe != uninstaller_exe {
        fs::copy(&self_exe, &uninstaller_exe)
            .map_err(|e| format!("Cannot write {UNINSTALLER_NAME}: {e}"))?;
    }

    let system_wide = is_elevated() && path_needs_admin(&opts.install_dir);
    let shortcuts = [
        (
            opts.create_start_menu,
            start_menu_shortcut_path(system_wide),
        ),
        (opts.create_desktop, desktop_shortcut_path()),
    ];
    for (wanted, lnk) in shortcuts {
        if let (true, Some(lnk)) = (wanted, lnk) {
            create_shortcut(&lnk, &target_exe, &opts.install_dir, SHORTCUT_DESC)?;
        }
    }

    let estimated_kb = (app.len() / 1024).max(1) as u32;
    let reg_root = if system_wide {
        HKEY_LOCAL_MACHINE
    } else {
        HKEY_CURRENT_USER
    };
    register_uninstall_entry(
        reg_root,
        &opts.install_dir,
        &target_exe,
        &uninstaller_exe,
        estimated_kb,
    )?;

    Ok(target_exe)
}

pub fn perform_uninstall(install_dir: &Path) -> Result<(), String> {
    stop_running_app();
    remove_app(install_dir)?;

    for all_users in [false, true] {
        if let Some(lnk) = start_menu_shortcut_path(all_users) {
            let _ = fs::remove_file(lnk);
        }
    }
    if let Some(lnk) = desktop_shortcut_path() {
        let _ = fs::remove_file(lnk);
    }
    unregister_uninstall_entry();

    Ok(())
}

pub fn remove_uninstaller(install_dir: &Path) {
    let uninstaller = install_dir.join(UNINSTALLER_NAME);
    if uninstaller.exists() {
        let cmd = format!(
            "ping 127.0.0.1 -n 2 >nul & del /f /q \"{}\" >nul 2>&1 & rmdir \"{}\" >nul 2>&1",
            uninstaller.display(),
            install_dir.display()
        );
        let _ = Command::new("cmd.exe")
            .raw_arg(format!("/c {cmd}"))
            .current_dir(std::env::temp_dir())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    } else {
        let _ = fs::remove_dir(install_dir);
    }
}

pub fn launch_installed_app(exe_path: &Path) {
    let _ = Command::new("explorer.exe").arg(exe_path).spawn();
}

fn reg_set_sz(hkey: HKEY, name: &str, value: &str) -> Result<(), String> {
    let name_h = HSTRING::from(name);
    let bytes: Vec<u8> = value
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect();
    let status = unsafe { RegSetValueExW(hkey, &name_h, None, REG_SZ, Some(&bytes)) };
    if status.is_ok() {
        Ok(())
    } else {
        Err(format!("RegSetValueExW({name}) failed: {status:?}"))
    }
}

fn reg_set_dword(hkey: HKEY, name: &str, value: u32) -> Result<(), String> {
    let name_h = HSTRING::from(name);
    let status =
        unsafe { RegSetValueExW(hkey, &name_h, None, REG_DWORD, Some(&value.to_le_bytes())) };
    if status.is_ok() {
        Ok(())
    } else {
        Err(format!("RegSetValueExW({name}) failed: {status:?}"))
    }
}

fn register_uninstall_entry(
    root: HKEY,
    install_dir: &Path,
    app_exe: &Path,
    uninstaller_exe: &Path,
    estimated_kb: u32,
) -> Result<(), String> {
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            root,
            &HSTRING::from(UNINSTALL_REG_SUBKEY),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if status.is_err() {
        return Err(format!("Cannot register Uninstall entry: {status:?}"));
    }
    let uninstall_cmd = format!("\"{}\" --uninstall", uninstaller_exe.display());
    let res = (|| {
        reg_set_sz(hkey, "DisplayName", APP_NAME)?;
        reg_set_sz(hkey, "DisplayVersion", APP_VERSION)?;
        reg_set_sz(hkey, "Publisher", APP_PUBLISHER)?;
        reg_set_sz(hkey, "URLInfoAbout", APP_URL)?;
        reg_set_sz(hkey, "DisplayIcon", &app_exe.display().to_string())?;
        reg_set_sz(hkey, "InstallLocation", &install_dir.display().to_string())?;
        reg_set_sz(hkey, "UninstallString", &uninstall_cmd)?;
        reg_set_dword(hkey, "EstimatedSize", estimated_kb)?;
        reg_set_dword(hkey, "NoModify", 1)?;
        reg_set_dword(hkey, "NoRepair", 1)?;
        Ok(())
    })();
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    res
}

fn unregister_uninstall_entry() {
    let subkey = HSTRING::from(UNINSTALL_REG_SUBKEY);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &subkey);
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, &subkey);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_the_uninstaller_leaves_no_folder_behind() {
        let dir = std::env::temp_dir().join(format!("puw-player gỡ thử {}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(UNINSTALLER_NAME), b"test").unwrap();
        remove_uninstaller(&dir);
        for _ in 0..80 {
            if !dir.exists() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        fs::remove_dir_all(&dir).unwrap();
        panic!("The cleanup command did not delete the uninstaller");
    }

    #[test]
    fn uninstalling_removes_only_the_installed_files() {
        let dir = std::env::temp_dir().join(format!("puw-player-files-{}", std::process::id()));
        let exe = write_app(&dir, b"MZ", Language::Thai).unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"MZ");
        assert_eq!(fs::read_to_string(dir.join(INSTALLED_FILE)).unwrap(), "th");
        fs::write(dir.join("mine.flac"), b"mine").unwrap();
        remove_app(&dir).unwrap();
        remove_app(&dir).unwrap();
        let left: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(left, ["mine.flac"]);
    }

    #[test]
    fn path_needs_admin_detects_program_files_only() {
        assert!(path_needs_admin(Path::new(r"C:\Program Files\Puw Player")));
        assert!(!path_needs_admin(Path::new(r"D:\Apps\Puw Player")));
    }
}
