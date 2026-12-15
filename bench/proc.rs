use std::collections::HashSet;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Process {
    pub pid: u32,
    pub parent: u32,
    pub private: u64,
    pub working: u64,
    pub name: String,
}

pub fn snapshot() -> Result<Vec<Process>, String> {
    #[cfg(windows)]
    let output = Command::new("powershell").args(["-NoProfile", "-Command", "Get-CimInstance Win32_Process | ForEach-Object { '{0} {1} {2} {3} {4}' -f $_.ProcessId,$_.ParentProcessId,$_.PrivatePageCount,$_.WorkingSetSize,$_.Name }"]).output();
    // Untested on macOS. ps reports RSS in KiB and has no private-byte field.
    #[cfg(unix)]
    let output = Command::new("ps")
        .args(["-axo", "pid=,ppid=,rss=,comm="])
        .output();
    let output = output.map_err(|e| format!("process snapshot: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "process snapshot: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut result = Vec::new();
    for line in text.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        #[cfg(windows)]
        if fields.len() >= 5
            && let (Ok(pid), Ok(parent), Ok(private), Ok(working)) = (
                fields[0].parse(),
                fields[1].parse(),
                fields[2].parse(),
                fields[3].parse(),
            )
        {
            result.push(Process {
                pid,
                parent,
                private,
                working,
                name: fields[4..].join(" "),
            });
        }
        #[cfg(unix)]
        #[allow(clippy::collapsible_if)]
        if fields.len() >= 4 {
            if let (Ok(pid), Ok(parent), Ok(rss)) = (
                fields[0].parse(),
                fields[1].parse(),
                fields[2].parse::<u64>(),
            ) {
                result.push(Process {
                    pid,
                    parent,
                    private: 0,
                    working: rss * 1024,
                    name: fields[3..].join(" "),
                });
            }
        }
    }
    Ok(result)
}

pub fn tree(all: &[Process], root: u32) -> Vec<Process> {
    let mut ids = HashSet::from([root]);
    loop {
        let before = ids.len();
        for p in all {
            if ids.contains(&p.parent) {
                ids.insert(p.pid);
            }
        }
        if ids.len() == before {
            break;
        }
    }
    all.iter()
        .filter(|p| ids.contains(&p.pid))
        .cloned()
        .collect()
}

pub fn kill(pid: u32) {
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .output();
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-KILL", &pid.to_string()])
        .output();
}

pub fn report(label: &str, list: &[Process]) {
    println!(
        "\n{label}: {} processes; private {} bytes; working set {} bytes",
        list.len(),
        list.iter().map(|p| p.private).sum::<u64>(),
        list.iter().map(|p| p.working).sum::<u64>()
    );
    println!("\n| PID | Name | Private bytes | Working set bytes |\n|---:|---|---:|---:|");
    for p in list {
        println!("| {} | {} | {} | {} |", p.pid, p.name, p.private, p.working);
    }
}
