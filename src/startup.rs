//! "Start with Windows": a copy of the exe in %LOCALAPPDATA%\TrayMouse, registered under the user's Run key.
//! The registration never points at the exe that was launched, which may be in npx's cache or in Downloads.
//! Any later launch of a newer version replaces the copy.

use std::{
    fs, io,
    path::{Path, PathBuf},
    ptr::null_mut,
};
use windows_sys::Win32::{Foundation::ERROR_SUCCESS, System::Registry::*};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Task Manager and Settings record that the user switched a Run entry off.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "TrayMouse";
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Local, not roaming AppData: a program shouldn't travel with the profile.
fn install_dir() -> io::Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("LOCALAPPDATA is not set"))?;
    Ok(PathBuf::from(base).join("TrayMouse"))
}

fn exe_in(dir: &Path) -> PathBuf {
    dir.join("traymouse.exe")
}

fn command(exe: &Path) -> String {
    format!("\"{}\"", exe.display())
}

// ---------- the stable copy ----------

fn version(s: &str) -> Vec<u32> {
    s.trim().split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// Puts `source` (the exe of version `ver`) into `dir`. Keeps a copy that is newer, so running an old
/// download never downgrades it. Works while the copy is running.
fn install(source: &Path, ver: &str, dir: &Path) -> io::Result<()> {
    let (exe, ver_file) = (exe_in(dir), dir.join("version.txt"));
    fs::create_dir_all(dir)?;
    remove_leftovers(dir);
    let same_file = matches!((fs::canonicalize(source), fs::canonicalize(&exe)), (Ok(a), Ok(b)) if a == b);
    let newer = exe.exists() && fs::read_to_string(&ver_file).is_ok_and(|v| version(&v) > version(ver));
    if same_file || newer {
        return Ok(());
    }
    // read + write, not fs::copy: that would also copy the download's "from the internet" mark
    let bytes = fs::read(source)?;
    if fs::read(&exe).is_ok_and(|old| old == bytes) {
        return fs::write(ver_file, ver);
    }
    // written in full beside it first, so a failure never leaves a half-written exe registered
    let new = dir.join(format!("traymouse.{}.new", std::process::id()));
    fs::write(&new, bytes)?;
    let swapped = replace(&new, &exe);
    if swapped.is_err() {
        let _ = fs::remove_file(&new);
    }
    swapped?;
    fs::write(ver_file, ver)
}

/// Moves `new` to `exe`. Windows won't overwrite a running exe but does let it be renamed, so a busy one
/// is moved aside (and deleted by a later launch).
fn replace(new: &Path, exe: &Path) -> io::Result<()> {
    if fs::rename(new, exe).is_ok() {
        return Ok(());
    }
    let time = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos());
    let old = exe.with_file_name(format!("traymouse.{time}.old"));
    fs::rename(exe, &old)?;
    let moved = fs::rename(new, exe);
    if moved.is_err() {
        let _ = fs::rename(&old, exe); // put the previous version back
    }
    moved
}

/// Moved-aside exes and interrupted writes. One that is still running can't be deleted yet.
fn remove_leftovers(dir: &Path) {
    for f in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = f.path();
        if p.extension().is_some_and(|e| e == "old" || e == "new") {
            let _ = fs::remove_file(p);
        }
    }
}

// ---------- registry (HKEY_CURRENT_USER) ----------

/// First `N` bytes' worth of a value, and its length in bytes; None if missing or longer.
fn read<const N: usize>(key: &str, name: &str, kind: u32) -> Option<([u16; N], usize)> {
    let mut buf = [0u16; N];
    let mut len = (N * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            kind,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    (status == ERROR_SUCCESS).then_some((buf, len as usize))
}

fn read_run(name: &str) -> Option<String> {
    let (buf, len) = read::<1024>(RUN, name, RRF_RT_REG_SZ)?;
    Some(String::from_utf16_lossy(&buf[..len / 2]).trim_end_matches('\0').to_owned())
}

/// Switched off in Task Manager: the first byte is odd (3), even (2, 6) means on.
fn switched_off(name: &str) -> bool {
    read::<16>(APPROVED, name, RRF_RT_REG_BINARY).is_some_and(|(buf, len)| len > 0 && buf[0] & 1 == 1)
}

fn write_run(name: &str, value: &str) -> io::Result<()> {
    let value = wide(value);
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            wide(RUN).as_ptr(),
            wide(name).as_ptr(),
            REG_SZ,
            value.as_ptr().cast(),
            (value.len() * 2) as u32,
        )
    };
    if status == ERROR_SUCCESS { Ok(()) } else { Err(io::Error::from_raw_os_error(status as i32)) }
}

fn delete(key: &str, name: &str) {
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(name).as_ptr()) };
}

// ---------- what the widget uses ----------

fn registered(name: &str, dir: &Path) -> bool {
    read_run(name).is_some_and(|v| v.eq_ignore_ascii_case(&command(&exe_in(dir))))
}

fn enabled_as(name: &str, dir: &Path) -> bool {
    registered(name, dir) && exe_in(dir).exists() && !switched_off(name)
}

fn enable_as(name: &str, source: &Path, ver: &str, dir: &Path) -> io::Result<()> {
    install(source, ver, dir)?;
    write_run(name, &command(&exe_in(dir)))?;
    delete(APPROVED, name); // ticking the menu item also undoes "disabled" in Task Manager
    Ok(())
}

fn disable_as(name: &str, dir: &Path) {
    delete(RUN, name);
    delete(APPROVED, name);
    remove_leftovers(dir);
    // fails while we are that copy; it then just stays until the option is turned on again
    if fs::remove_file(exe_in(dir)).is_ok() {
        let _ = fs::remove_file(dir.join("version.txt"));
        let _ = fs::remove_dir(dir);
    }
}

/// Whether the menu item is ticked: asked from Windows each time, so Task Manager's switch shows too.
pub fn enabled() -> bool {
    install_dir().is_ok_and(|dir| enabled_as(NAME, &dir))
}

pub fn set_enabled(on: bool) -> io::Result<()> {
    let dir = install_dir()?;
    if !on {
        disable_as(NAME, &dir);
        return Ok(());
    }
    enable_as(NAME, &std::env::current_exe()?, VERSION, &dir)
}

/// Called on every launch: if the option is on, bring the stable copy up to this version.
pub fn refresh() {
    let (Ok(dir), Ok(me)) = (install_dir(), std::env::current_exe()) else { return };
    if registered(NAME, &dir) {
        let _ = install(&me, VERSION, &dir); // on failure the previous copy stays registered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder with a space in its name, like many user profiles.
    fn temp(test: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("traymouse test {test} {}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn source(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, bytes).unwrap();
        p
    }

    #[test]
    fn copies_upgrades_but_never_downgrades() {
        let t = temp("versions");
        let dir = t.join("installed");
        let (v9, v10) = (source(&t, "v9", b"nine"), source(&t, "v10", b"ten"));
        let installed = || fs::read(exe_in(&dir)).unwrap();

        install(&v9, "1.0.9", &dir).unwrap();
        assert_eq!(installed(), b"nine");
        install(&v10, "1.0.10", &dir).unwrap(); // 10 > 9, not compared as text
        assert_eq!(installed(), b"ten");
        install(&v9, "1.0.9", &dir).unwrap();
        assert_eq!(installed(), b"ten");
        install(&exe_in(&dir), "1.0.10", &dir).unwrap(); // launched from the copy itself
        assert_eq!(installed(), b"ten");
        fs::remove_file(exe_in(&dir)).unwrap(); // a deleted copy comes back, whatever version.txt says
        install(&v9, "1.0.9", &dir).unwrap();
        assert_eq!(installed(), b"nine");
        assert!(install(&t.join("missing"), "2.0.0", &dir).is_err());
        assert_eq!(installed(), b"nine", "a failed update keeps the old copy");
        fs::remove_dir_all(t).unwrap();
    }

    #[test]
    #[ignore = "helper: stays running so replaces_a_running_copy has something to replace"]
    fn stays_running() {
        std::thread::sleep(std::time::Duration::from_secs(30));
    }

    #[test]
    fn replaces_a_running_copy() {
        let t = temp("running");
        let dir = t.join("installed");
        install(&std::env::current_exe().unwrap(), "1.0.0", &dir).unwrap();
        let mut child = std::process::Command::new(exe_in(&dir))
            .args(["--ignored", "--exact", "startup::tests::stays_running"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));

        for (v, bytes) in [("1.0.1", &b"one"[..]), ("1.0.2", b"two")] {
            install(&source(&t, v, bytes), v, &dir).unwrap();
            assert_eq!(fs::read(exe_in(&dir)).unwrap(), bytes);
        }
        assert!(child.try_wait().unwrap().is_none(), "the old copy should still be running");
        child.kill().unwrap();
        child.wait().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        remove_leftovers(&dir);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2, "only the exe and version.txt remain");
        fs::remove_dir_all(t).unwrap();
    }

    #[test]
    fn registers_and_unregisters() {
        let t = temp("registry");
        let dir = t.join("installed");
        let name = format!("TrayMouseTest{}", std::process::id()); // never the real entry
        let src = source(&t, "src", b"exe");
        delete(RUN, &name);
        assert!(!enabled_as(&name, &dir), "off by default");

        enable_as(&name, &src, "1.0.0", &dir).unwrap();
        assert_eq!(read_run(&name), Some(format!("\"{}\"", exe_in(&dir).display())));
        assert!(enabled_as(&name, &dir));

        write_run(&name, r#""C:\gone\traymouse.exe""#).unwrap(); // a stale entry doesn't count
        assert!(!enabled_as(&name, &dir));

        disable_as(&name, &dir);
        assert_eq!(read_run(&name), None);
        assert!(!dir.exists(), "the copy is removed too");
        fs::remove_dir_all(t).unwrap();
    }
}
