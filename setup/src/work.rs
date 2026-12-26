//! The installer's real work: files, shortcuts, and the Windows application list. Everything is per user.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use windows::core::{w, Interface, Result as Win, HSTRING, PCWSTR};
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::{FindResourceW, LoadResource, LockResource, SizeofResource};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::*;

const KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ozil");

/// Madify.exe, stored as an ordinary resource (see build.rs) so that antivirus programs and curious users can
/// find and inspect it.
fn app() -> &'static [u8] {
    unsafe {
        let r = FindResourceW(None, PCWSTR(1 as _), PCWSTR(10 as _)); // RT_RCDATA
        let n = SizeofResource(None, r) as usize;
        match LoadResource(None, r) {
            Ok(g) if n > 0 => std::slice::from_raw_parts(LockResource(g) as *const u8, n),
            _ => &[],
        }
    }
}

/// The application is open, so its files cannot be replaced.
pub const BUSY: &str = "Tutup Özil dulu, lalu coba lagi";

fn env(name: &str) -> PathBuf {
    std::env::var_os(name).unwrap_or_default().into()
}
pub fn home() -> PathBuf {
    env("LOCALAPPDATA").join("Programs").join("Ozil")
}
pub fn data() -> PathBuf {
    // Deliberately the Madify folder: Özil is a personal build of the same program and must open the profile the
    // user already has, not start an empty one next to it.
    env("LOCALAPPDATA").join("Madify")
}
/// The original Madify is installed beside Özil and reads and writes the very same profile folder. Its data is not
/// Özil's to throw away, so the uninstaller leaves the folder alone as long as that program is on this computer.
fn other_install() -> bool {
    env("LOCALAPPDATA").join("Programs").join("Madify").join("Madify.exe").exists()
}
fn link_dirs() -> [PathBuf; 2] {
    let desk = unsafe { SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None) }
        .ok()
        .map(|p| unsafe {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as _));
            PathBuf::from(s)
        })
        .unwrap_or_default();
    [desk, env("APPDATA").join("Microsoft\\Windows\\Start Menu\\Programs")]
}
fn links() -> [PathBuf; 2] {
    let [desk, menu] = link_dirs();
    [desk.join("Özil.lnk"), menu.join("Özil.lnk")]
}
/// Shortcut names from before the umlaut became part of the visible brand.
fn old_links() -> [PathBuf; 2] {
    let [desk, menu] = link_dirs();
    [desk.join("Ozil.lnk"), menu.join("Ozil.lnk")]
}

/// WebView2 Runtime is installed for all users or for this user.
pub fn has_webview() -> bool {
    let id = "Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    [(HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\"), (HKEY_LOCAL_MACHINE, "SOFTWARE\\"), (HKEY_CURRENT_USER, "Software\\")].iter().any(|(root, pre)| {
        let (mut b, mut n) = ([0u16; 64], 128u32);
        let k = HSTRING::from(format!("{pre}{id}"));
        let r = unsafe { RegGetValueW(*root, &k, w!("pv"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
        let v = String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1).min(64)]);
        r.is_ok() && !v.is_empty() && v != "0.0.0.0"
    })
}

/// An installed Madify: its exe and version. The exe must really exist, not just its registration.
pub fn installed() -> Option<(PathBuf, String)> {
    let exe = home().join("Ozil.exe");
    if !exe.exists() {
        return None;
    }
    let (mut b, mut n) = ([0u16; 64], 128u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, w!("DisplayVersion"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    let v = if r.is_ok() { String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1).min(64)]) } else { String::new() };
    Some((exe, v))
}

/// Version order for comparison. An unreadable version counts as the oldest.
pub fn order(v: &str) -> [u32; 3] {
    let mut n = [0; 3];
    for (o, p) in n.iter_mut().zip(v.split('.')) {
        *o = p.parse().unwrap_or(0);
    }
    n
}

fn link(at: &Path, exe: &Path) -> Win<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe)))?;
        l.SetDescription(w!("Özil Browser"))?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(at), true)
    }
}

fn set(name: PCWSTR, v: &str) {
    let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2) };
}
fn set_num(name: PCWSTR, v: u32) {
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, KEY, name, REG_DWORD.0, Some(&v as *const u32 as _), 4) };
}
fn put_value(key: &str, name: PCWSTR, v: &str) {
    let v: Vec<u16> = v.encode_utf16().chain([0]).collect();
    let _ = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), name, REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2) };
}
fn read_value(root: HKEY, key: &str) -> Option<String> {
    let (key, def) = (HSTRING::from(key), HSTRING::from(""));
    let (mut b, mut n) = ([0u16; 2048], 4096u32);
    let r = unsafe { RegGetValueW(root, &key, &def, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    r.is_ok().then(|| String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1).min(b.len())]))
}
fn protocol_entries(scheme: &str, icon: &str, open: &str) {
    let key = format!("Software\\Classes\\{scheme}");
    put_value(&key, w!(""), "URL:Özil Protocol");
    put_value(&key, w!("URL Protocol"), "");
    put_value(&format!("{key}\\DefaultIcon"), w!(""), icon);
    put_value(&format!("{key}\\shell\\open\\command"), w!(""), open);
}
/// Registers ozil:// for this user, and madify:// only when no other program (such as upstream Madify) owns it.
fn register_protocol(exe: &Path) {
    let exe = exe.display().to_string();
    let icon = format!("\"{exe}\",0");
    let open = format!("\"{exe}\" \"%1\"");
    protocol_entries("ozil", &icon, &open);
    let legacy_cmd = "Software\\Classes\\madify\\shell\\open\\command";
    let free = match read_value(HKEY_CURRENT_USER, legacy_cmd) {
        Some(v) => v == open,
        None => read_value(HKEY_LOCAL_MACHINE, legacy_cmd).is_none(),
    };
    if free {
        protocol_entries("madify", &icon, &open);
    }
    let _ = unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
}

/// Wait until the exe is no longer in use. A file that does not exist counts as free.
fn free(exe: &Path, wait: Duration) -> bool {
    let end = Instant::now() + wait;
    loop {
        if !exe.exists() || std::fs::OpenOptions::new().write(true).open(exe).is_ok() {
            return true;
        }
        if Instant::now() > end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Write next to it first and then swap, so that the old exe stays intact when the disk is full.
fn put(exe: &Path) -> Result<(), String> {
    let app = app();
    if app.is_empty() {
        return Err("Ozil.exe".into());
    }
    let new = exe.with_extension("new");
    let r = std::fs::write(&new, app).and_then(|_| std::fs::rename(&new, exe));
    if r.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    r.map_err(|e| e.to_string())
}

pub fn install(desktop: bool, start: bool, lang: usize, step: impl Fn(f32)) -> Result<PathBuf, String> {
    let dir = home();
    let exe = dir.join("Ozil.exe");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if !free(&exe, Duration::from_millis(1500)) {
        return Err(BUSY.into());
    }
    step(0.2);
    put(&exe)?;
    step(0.6);
    let un = dir.join("Uninstall.exe");
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    if me != un {
        std::fs::copy(&me, &un).map_err(|e| e.to_string())?;
    }
    register_protocol(&exe);
    step(0.75);
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let old = old_links();
    for ((at, old), on) in links().iter().zip(old.iter()).zip([desktop, start]) {
        let _ = std::fs::remove_file(old);
        if on {
            link(at, &exe).map_err(|e| e.to_string())?;
        }
    }
    step(0.9);
    let q = |p: &Path| format!("\"{}\"", p.display());
    set(w!("DisplayName"), "Özil");
    set(w!("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    set(w!("Publisher"), "11Dowski");
    set(w!("DisplayIcon"), &q(&exe));
    set(w!("InstallLocation"), &dir.display().to_string());
    set(w!("UninstallString"), &format!("{} --uninstall", q(&un)));
    set(w!("QuietUninstallString"), &format!("{} --uninstall --silent", q(&un)));
    set_num(w!("NoModify"), 1);
    set_num(w!("NoRepair"), 1);
    set_num(w!("EstimatedSize"), ((app().len() + std::fs::metadata(&un).map_or(0, |m| m.len() as usize)) / 1024) as u32);
    // The language chosen in the installer is used by Madify when it first opens.
    let cfg = data().join("pengaturan.json");
    if !cfg.exists() {
        let _ = std::fs::create_dir_all(data()).and_then(|_| std::fs::write(&cfg, format!("{{\"lang\":{lang}}}")));
    }
    step(1.0);
    Ok(exe)
}

/// Replace the exe that called for the update after it has closed. Shortcuts and data are not touched.
pub fn update(exe: &Path, step: impl Fn(f32)) -> Result<PathBuf, String> {
    if !exe.file_name().is_some_and(|n| n.eq_ignore_ascii_case("ozil.exe")) || !exe.exists() {
        return Err(exe.display().to_string());
    }
    if !free(exe, Duration::from_secs(20)) {
        return Err(BUSY.into());
    }
    step(0.4);
    put(exe)?;
    step(0.8);
    if exe == home().join("Ozil.exe") {
        register_protocol(exe);
        let _ = std::env::current_exe().and_then(|me| std::fs::copy(me, home().join("Uninstall.exe")));
        set(w!("DisplayVersion"), env!("CARGO_PKG_VERSION"));
    }
    step(1.0);
    Ok(exe.into())
}

/// Only Madify's own files are deleted; the installation folder is removed when it is empty.
pub fn uninstall(with_data: bool, step: impl Fn(f32)) -> Result<PathBuf, String> {
    let dir = home();
    let exe = dir.join("Ozil.exe");
    if !free(&exe, Duration::from_millis(1500)) {
        return Err(BUSY.into());
    }
    let gone = |p: &Path| match std::fs::remove_file(p) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    };
    gone(&exe)?;
    step(0.3);
    let un = dir.join("Uninstall.exe");
    if std::env::current_exe().is_ok_and(|me| me == un) {
        // Silent mode runs directly from here. A running exe cannot be deleted, but it can be moved.
        // The temporary folder may be on another drive, where moving is impossible: then it goes next door.
        let name = format!("{ASIDE}{}.exe", std::process::id());
        std::fs::rename(&un, std::env::temp_dir().join(&name)).or_else(|_| std::fs::rename(&un, dir.with_file_name(&name))).map_err(|e| e.to_string())?;
    } else {
        // The original Uninstall.exe has just closed itself; give it a moment.
        free(&un, Duration::from_secs(5));
        gone(&un)?;
    }
    let _ = std::fs::remove_dir(&dir);
    step(0.5);
    for l in links().into_iter().chain(old_links()) {
        gone(&l)?;
    }
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, KEY) };
    // The browser and protocol registrations Özil creates. Madify keeps its own, untouched.
    let open = format!("\"{}\" \"%1\"", exe.display());
    let legacy_ours = read_value(HKEY_CURRENT_USER, "Software\\Classes\\madify\\shell\\open\\command").as_deref() == Some(open.as_str());
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Classes\\ozil"));
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Classes\\OzilHTML"));
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Clients\\StartMenuInternet\\Ozil"));
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, w!("Software\\RegisteredApplications"), w!("Ozil"));
        if legacy_ours {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Classes\\madify"));
        }
        let _ = SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
    step(0.7);
    // The profile belongs to whichever of the two programs is still on this machine, so it only goes when Özil
    // was the last one using it.
    if with_data && !other_install() && data().exists() {
        std::fs::remove_dir_all(data()).map_err(|e| e.to_string())?;
    }
    step(1.0);
    Ok(dir)
}

/// An exe cannot delete itself, so uninstalling runs from a copy in the temporary folder.
pub fn move_to_temp() -> bool {
    let Ok(me) = std::env::current_exe() else { return false };
    if me.parent() != Some(home().as_path()) {
        return false;
    }
    let copy = std::env::temp_dir().join(format!("{ASIDE}{}.exe", std::process::id()));
    std::fs::copy(&me, &copy).is_ok() && Command::new(&copy).arg("--uninstall").spawn().is_ok()
}

/// Name of an uninstaller that was moved or copied out of the installation folder.
const ASIDE: &str = "ozil-uninstall-";

/// Delete uninstallers left behind by an earlier run. A running program cannot delete itself, and starting a
/// hidden command prompt to do it afterwards is what malware does, so the file simply waits in the temporary
/// folder. The one that is running is still in use and stays.
pub fn tidy() {
    for dir in [Some(std::env::temp_dir()), home().parent().map(PathBuf::from)].into_iter().flatten() {
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            let id = name.strip_prefix(ASIDE).and_then(|n| n.strip_suffix(".exe"));
            if id.is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())) {
                let _ = std::fs::remove_file(f.path());
            }
        }
    }
}
