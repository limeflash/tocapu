use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub fn seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn log(home: &Path, file: &str, message: &str) {
    let _ = fs::create_dir_all(home.join("logs"));
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("logs").join(file))
    {
        let _ = writeln!(f, "{} {message}", seconds());
    }
}
fn lock(home: &Path) -> io::Result<Option<File>> {
    fs::create_dir_all(home)?;
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(home.join("daemon.lock"))?;
    match f.try_lock() {
        Ok(()) => Ok(Some(f)),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}
pub fn run(home: &Path, started: &str, life: u64) -> Result<(), String> {
    let Some(_lock) = lock(home).map_err(|e| e.to_string())? else {
        return Ok(());
    };
    fs::write(
        home.join("daemon.pid"),
        format!(
            "pid = {}\nbuild = {}\nstarted_by = {started}\nstarted = {}\n",
            std::process::id(),
            env!("CARGO_PKG_VERSION"),
            seconds()
        ),
    )
    .map_err(|e| e.to_string())?;
    log(
        home,
        "daemon.log",
        &format!(
            "daemon started pid={} started_by={started}",
            std::process::id()
        ),
    );
    let start = Instant::now();
    loop {
        if home.join("daemon.stop").exists() {
            let _ = fs::remove_file(home.join("daemon.stop"));
            log(home, "daemon.log", "stopped");
            break;
        }
        if start.elapsed() >= Duration::from_secs(life) {
            log(home, "daemon.log", "stub daemon life ended");
            break;
        }
        let tmp = home.join("daemon.heartbeat.tmp");
        fs::write(&tmp, seconds().to_string())
            .and_then(|_| fs::rename(&tmp, home.join("daemon.heartbeat")))
            .map_err(|e| e.to_string())?;
        thread::sleep(Duration::from_secs(2));
    }
    Ok(())
}
pub fn status(home: &Path) -> Result<(), String> {
    let running = lock(home).map_err(|e| e.to_string())?.is_none();
    println!(
        "{}",
        if running {
            "daemon running"
        } else {
            "no daemon"
        }
    );
    if let Ok(pid) = fs::read_to_string(home.join("daemon.pid")) {
        print!("{pid}");
    }
    if let Ok(s) = fs::read_to_string(home.join("daemon.heartbeat"))
        && let Ok(t) = s.trim().parse::<u64>()
    {
        println!("heartbeat age = {} seconds", seconds().saturating_sub(t));
    }
    if running { Ok(()) } else { Err(String::new()) }
}
pub fn stop(home: &Path) -> Result<(), String> {
    if lock(home).map_err(|e| e.to_string())?.is_some() {
        println!("no daemon");
        return Ok(());
    }
    fs::write(home.join("daemon.stop"), "").map_err(|e| e.to_string())?;
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        if lock(home).map_err(|e| e.to_string())?.is_some() {
            println!("daemon stopped");
            return Ok(());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err("daemon did not stop within 5 seconds".into())
}
fn spawn(home: &Path, args: &[&str]) -> io::Result<()> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.args(args)
        .arg("--home")
        .arg(home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x00000008 | 0x00000200 | 0x08000000);
    }
    cmd.spawn()?;
    Ok(())
}
pub fn intermediate(home: &Path) -> Result<(), String> {
    spawn(home, &["daemon", "--started-by", "intermediate"]).map_err(|e| e.to_string())
}
#[cfg(unix)]
pub fn detach(home: &Path) -> Result<(), String> {
    // not tested: no Mac in this step
    unsafe extern "C" {
        fn setsid() -> i32;
    }
    if unsafe { setsid() } == -1 {
        return Err(io::Error::last_os_error().to_string());
    }
    spawn(home, &["daemon", "--started-by", "detach"]).map_err(|e| e.to_string())
}
#[cfg(not(unix))]
pub fn detach(_: &Path) -> Result<(), String> {
    Err("detach is only available on Unix".into())
}
#[cfg(windows)]
fn start(home: &Path) -> Result<&'static str, String> {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let command = format!(
        "\"{}\" daemon --home \"{}\" --started-by wmi",
        exe.display(),
        home.display()
    )
    .replace('\'', "''");
    let script = format!(
        "$ErrorActionPreference = 'Stop'; $s = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{{ShowWindow=[uint16]0}}; $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{{CommandLine='{command}'; ProcessStartupInformation=$s}}; exit [int]$r.ReturnValue"
    );
    let ps = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "C:\\Windows".into())
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let ok = Command::new(ps)
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok {
        return Ok("wmi");
    }
    log(
        home,
        "front.log",
        "WMI failed; intermediate daemon will not outlive a session of an agent that uses a Job Object",
    );
    spawn(home, &["daemon-spawn"]).map_err(|e| e.to_string())?;
    Ok("intermediate")
}
#[cfg(unix)]
fn start(home: &Path) -> Result<&'static str, String> {
    spawn(home, &["daemon", "--detach"]).map_err(|e| e.to_string())?;
    Ok("detach")
}
#[cfg(not(any(unix, windows)))]
fn start(_: &Path) -> Result<&'static str, String> {
    Err("unsupported platform".into())
}
pub fn ensure(home: &Path) {
    let result = (|| -> Result<(), String> {
        if lock(home).map_err(|e| e.to_string())?.is_none() {
            return Ok(());
        }
        let start_time = Instant::now();
        let way = start(home)?;
        while start_time.elapsed() < Duration::from_secs(5) {
            if lock(home).map_err(|e| e.to_string())?.is_none() {
                log(
                    home,
                    "front.log",
                    &format!(
                        "daemon started via {way}, lock held after {} ms",
                        start_time.elapsed().as_millis()
                    ),
                );
                return Ok(());
            }
            thread::sleep(Duration::from_millis(20));
        }
        Err(format!(
            "daemon via {way} did not acquire lock within 5 seconds"
        ))
    })();
    if let Err(e) = result {
        log(home, "front.log", &format!("daemon start failed: {e}"));
    }
}
