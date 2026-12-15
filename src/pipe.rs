use std::io::{self, BufRead, Read, Write};
use std::path::Path;
use std::time::Duration;

const MAX_LINE: usize = 64 * 1024 * 1024;

pub fn send_line(w: &mut impl Write, line: &str) -> io::Result<()> {
    if line.len() > MAX_LINE || line.contains('\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid line"));
    }
    w.write_all(line.as_bytes())?;
    w.write_all(b"\n")?;
    w.flush()
}

#[cfg(unix)]
mod platform {
    use super::*;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;
    unsafe extern "C" {
        fn getuid() -> u32;
    }
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd"
    ))]
    unsafe extern "C" {
        fn getpeereid(fd: i32, uid: *mut u32, gid: *mut u32) -> i32;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    unsafe extern "C" {
        fn getsockopt(
            fd: i32,
            level: i32,
            option: i32,
            value: *mut std::ffi::c_void,
            len: *mut u32,
        ) -> i32;
    }
    fn uid() -> u32 {
        unsafe { getuid() }
    }
    fn socket_path(home: &Path) -> PathBuf {
        use std::os::unix::ffi::OsStrExt;
        let path = home.join("daemon.sock");
        if path.as_os_str().as_bytes().len() > 100 {
            PathBuf::from(format!("/tmp/tocapu-{}/daemon.sock", uid()))
        } else {
            path
        }
    }
    pub fn name(home: &Path) -> String {
        socket_path(home).to_string_lossy().into_owned()
    }
    fn secure_dir(path: &Path) -> io::Result<()> {
        match std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)
        {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e),
        }
        let metadata = std::fs::symlink_metadata(path)?;
        if !metadata.is_dir() || metadata.uid() != uid() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "socket directory is not a directory owned by current user",
            ));
        }
        // The mode above applies only to a directory made here; one that `install` or
        // the log writer made first has the umask's 0755. Ours, so narrow it.
        if metadata.permissions().mode() & 0o077 != 0 {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
    pub struct Listener {
        listener: UnixListener,
        path: PathBuf,
    }
    impl Listener {
        pub fn bind(home: &Path) -> io::Result<Self> {
            secure_dir(home)?;
            let path = socket_path(home);
            secure_dir(path.parent().unwrap())?;
            match std::fs::remove_file(&path) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
            Ok(Self {
                listener: UnixListener::bind(&path)?,
                path,
            })
        }
        pub fn accept(&self) -> io::Result<Conn> {
            use std::os::fd::AsRawFd;
            let (stream, _) = self.listener.accept()?;
            let mut peer = 0;
            #[cfg(any(
                target_os = "macos",
                target_os = "freebsd",
                target_os = "openbsd",
                target_os = "netbsd"
            ))]
            let result = unsafe {
                let mut group = 0;
                getpeereid(stream.as_raw_fd(), &mut peer, &mut group)
            };
            #[cfg(any(target_os = "linux", target_os = "android"))]
            let result = unsafe {
                #[repr(C)]
                struct Cred {
                    pid: i32,
                    uid: u32,
                    gid: u32,
                }
                let mut cred = Cred {
                    pid: 0,
                    uid: 0,
                    gid: 0,
                };
                let mut len = std::mem::size_of::<Cred>() as u32;
                let result = getsockopt(
                    stream.as_raw_fd(),
                    1,
                    17,
                    (&mut cred as *mut Cred).cast(),
                    &mut len,
                );
                peer = cred.uid;
                result
            };
            if result != 0 {
                return Err(io::Error::last_os_error());
            }
            if peer != uid() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "peer belongs to another user",
                ));
            }
            Ok(Conn(stream))
        }
    }
    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }
    pub struct Conn(UnixStream);
    impl Conn {
        pub fn try_clone(&self) -> io::Result<Self> {
            self.0.try_clone().map(Self)
        }
    }
    impl Read for Conn {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Write for Conn {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.write(b)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }
    pub fn connect(home: &Path, _timeout: Duration) -> io::Result<Conn> {
        UnixStream::connect(socket_path(home)).map(Conn)
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn a_home_made_with_the_umask_is_narrowed_not_refused() {
            let home = std::env::temp_dir().join(format!("tocapu-umask-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&home);
            std::fs::create_dir_all(home.join("logs")).unwrap();
            std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o755)).unwrap();
            let listener = Listener::bind(&home);
            let mode = std::fs::metadata(&home).unwrap().permissions().mode() & 0o777;
            drop(listener);
            std::fs::remove_dir_all(&home).unwrap();
            assert_eq!(mode, 0o700);
        }
        #[test]
        fn names_use_home_or_fallback() {
            assert_eq!(name(Path::new("/tmp/example")), "/tmp/example/daemon.sock");
            assert_eq!(
                name(&PathBuf::from(format!("/{}", "x".repeat(110)))),
                format!("/tmp/tocapu-{}/daemon.sock", uid())
            );
        }
    }
}

#[allow(unused_imports)]
pub use platform::{Conn, Listener, connect, name};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_two_clients() {
        let home = std::env::temp_dir().join(format!(
            "tocapu-pipe-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&home).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let listener = Listener::bind(&home).unwrap();
        let thread = std::thread::spawn(move || {
            for _ in 0..2 {
                let mut conn = listener.accept().unwrap();
                let mut reader = std::io::BufReader::new(conn.try_clone().unwrap());
                let line = read_line(&mut reader).unwrap().unwrap();
                send_line(&mut conn, &format!("reply {line}")).unwrap();
            }
        });
        for line in ["one", "two"] {
            let mut conn = connect(&home, Duration::from_secs(5)).unwrap();
            let mut reader = std::io::BufReader::new(conn.try_clone().unwrap());
            send_line(&mut conn, line).unwrap();
            assert_eq!(
                read_line(&mut reader).unwrap().unwrap(),
                format!("reply {line}")
            );
        }
        thread.join().unwrap();
        std::fs::remove_dir_all(home).unwrap();
    }
}

pub fn read_line(r: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    let n = r
        .take((MAX_LINE + 2) as u64)
        .read_until(b'\n', &mut bytes)?;
    if n == 0 {
        return Ok(None);
    }
    if bytes.last() != Some(&b'\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unterminated or oversized line",
        ));
    }
    bytes.pop();
    if bytes.len() > MAX_LINE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "oversized line"));
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::c_void;
    use std::fs::File;
    use std::os::windows::io::{AsRawHandle, FromRawHandle};
    use std::ptr::null_mut;
    use std::sync::Mutex;
    use std::time::Instant;

    type Handle = *mut c_void;
    const INVALID: Handle = -1isize as Handle;
    #[repr(C)]
    struct SecurityAttributes {
        length: u32,
        descriptor: *mut c_void,
        inherit: i32,
    }
    #[repr(C)]
    struct SidAndAttributes {
        sid: *mut c_void,
        attributes: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateNamedPipeW(
            name: *const u16,
            open: u32,
            mode: u32,
            instances: u32,
            out_size: u32,
            in_size: u32,
            timeout: u32,
            security: *const SecurityAttributes,
        ) -> Handle;
        fn ConnectNamedPipe(pipe: Handle, overlapped: *mut c_void) -> i32;
        fn CreateFileW(
            name: *const u16,
            access: u32,
            share: u32,
            security: *mut c_void,
            creation: u32,
            flags: u32,
            template: Handle,
        ) -> Handle;
        fn WaitNamedPipeW(name: *const u16, timeout: u32) -> i32;
        fn GetCurrentProcess() -> Handle;
        fn CloseHandle(handle: Handle) -> i32;
        fn LocalFree(p: *mut c_void) -> *mut c_void;
    }
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn OpenProcessToken(process: Handle, access: u32, token: *mut Handle) -> i32;
        fn GetTokenInformation(
            token: Handle,
            class: u32,
            info: *mut c_void,
            length: u32,
            needed: *mut u32,
        ) -> i32;
        fn ConvertSidToStringSidW(sid: *mut c_void, string: *mut *mut u16) -> i32;
        fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
            s: *const u16,
            revision: u32,
            descriptor: *mut *mut c_void,
            size: *mut u32,
        ) -> i32;
        fn GetSecurityInfo(
            handle: Handle,
            object_type: u32,
            info: u32,
            owner: *mut *mut c_void,
            group: *mut *mut c_void,
            dacl: *mut *mut c_void,
            sacl: *mut *mut c_void,
            descriptor: *mut *mut c_void,
        ) -> u32;
        fn EqualSid(a: *mut c_void, b: *mut c_void) -> i32;
    }
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }
    struct Token {
        handle: Handle,
        data: Vec<usize>,
    }
    impl Drop for Token {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
    impl Token {
        fn current() -> io::Result<Self> {
            unsafe {
                let mut handle = null_mut();
                if OpenProcessToken(GetCurrentProcess(), 8, &mut handle) == 0 {
                    return Err(io::Error::last_os_error());
                }
                let mut token = Token {
                    handle,
                    data: Vec::new(),
                };
                let mut needed = 0;
                GetTokenInformation(handle, 1, null_mut(), 0, &mut needed);
                token
                    .data
                    .resize((needed as usize).div_ceil(std::mem::size_of::<usize>()), 0);
                if GetTokenInformation(
                    handle,
                    1,
                    token.data.as_mut_ptr().cast(),
                    needed,
                    &mut needed,
                ) == 0
                {
                    return Err(io::Error::last_os_error());
                }
                Ok(token)
            }
        }
        fn sid(&self) -> *mut c_void {
            unsafe { (*(self.data.as_ptr().cast::<SidAndAttributes>())).sid }
        }
        fn string(&self) -> io::Result<String> {
            unsafe {
                let mut p = null_mut();
                if ConvertSidToStringSidW(self.sid(), &mut p) == 0 {
                    return Err(io::Error::last_os_error());
                }
                let mut len = 0;
                while *p.add(len) != 0 {
                    len += 1;
                }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                LocalFree(p.cast());
                Ok(s)
            }
        }
    }
    fn pipe_name(home: &Path, sid: &str) -> String {
        let path = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
        // FNV-1a over the lower-cased path: the name must be the same for every build of the program,
        // which the standard hasher does not promise.
        let hash = path
            .to_string_lossy()
            .to_lowercase()
            .bytes()
            .fold(0x811c_9dc5u32, |h, b| {
                (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
            });
        format!(r"\\.\pipe\tocapu-{sid}-{hash:08x}")
    }
    pub fn name(home: &Path) -> String {
        pipe_name(
            home,
            &Token::current()
                .and_then(|t| t.string())
                .expect("current user SID"),
        )
    }
    fn create(name: &str, sid: &str, first: bool) -> io::Result<File> {
        unsafe {
            let sddl = wide(&format!("O:{sid}D:P(A;;GA;;;{sid})"));
            let mut descriptor = null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                1,
                &mut descriptor,
                null_mut(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let attrs = SecurityAttributes {
                length: std::mem::size_of::<SecurityAttributes>() as u32,
                descriptor,
                inherit: 0,
            };
            let h = CreateNamedPipeW(
                wide(name).as_ptr(),
                3 | if first { 0x80000 } else { 0 },
                8,
                255,
                65536,
                65536,
                0,
                &attrs,
            );
            let error = if h == INVALID {
                Some(io::Error::last_os_error())
            } else {
                None
            };
            LocalFree(descriptor);
            if let Some(e) = error {
                Err(e)
            } else {
                Ok(File::from_raw_handle(h))
            }
        }
    }
    pub struct Listener {
        name: String,
        sid: String,
        pending: Mutex<File>,
    }
    impl Listener {
        pub fn bind(home: &Path) -> io::Result<Self> {
            let sid = Token::current()?.string()?;
            let name = pipe_name(home, &sid);
            let pending = Mutex::new(create(&name, &sid, true)?);
            Ok(Self { name, sid, pending })
        }
        pub fn accept(&self) -> io::Result<Conn> {
            let mut pending = self
                .pending
                .lock()
                .map_err(|_| io::Error::other("listener lock poisoned"))?;
            unsafe {
                if ConnectNamedPipe(pending.as_raw_handle(), null_mut()) == 0 {
                    let e = io::Error::last_os_error();
                    if e.raw_os_error() != Some(535) {
                        return Err(e);
                    }
                }
            }
            let next = create(&self.name, &self.sid, false)?;
            Ok(Conn(std::mem::replace(&mut *pending, next)))
        }
    }
    pub struct Conn(File);
    impl Conn {
        pub fn try_clone(&self) -> io::Result<Self> {
            self.0.try_clone().map(Self)
        }
    }
    impl Read for Conn {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.0.read(b)
        }
    }
    impl Write for Conn {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.write(b)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }
    pub fn connect(home: &Path, timeout: Duration) -> io::Result<Conn> {
        let token = Token::current()?;
        let path = wide(&pipe_name(home, &token.string()?));
        let start = Instant::now();
        loop {
            unsafe {
                let h = CreateFileW(
                    path.as_ptr(),
                    0xc0000000,
                    0,
                    null_mut(),
                    3,
                    0x00110000,
                    null_mut(),
                );
                if h != INVALID {
                    let file = File::from_raw_handle(h);
                    let mut owner = null_mut();
                    let mut descriptor = null_mut();
                    let status = GetSecurityInfo(
                        h,
                        6,
                        1,
                        &mut owner,
                        null_mut(),
                        null_mut(),
                        null_mut(),
                        &mut descriptor,
                    );
                    if status != 0 {
                        return Err(io::Error::from_raw_os_error(status as i32));
                    }
                    let same = !owner.is_null() && EqualSid(owner, token.sid()) != 0;
                    LocalFree(descriptor);
                    if !same {
                        return Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            "pipe owner differs from current user",
                        ));
                    }
                    return Ok(Conn(file));
                }
                let e = io::Error::last_os_error();
                if e.raw_os_error() != Some(231) {
                    return Err(e);
                }
                let left = timeout.saturating_sub(start.elapsed());
                if left.is_zero() {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "pipe busy"));
                }
                if WaitNamedPipeW(
                    path.as_ptr(),
                    left.as_millis().clamp(1, u32::MAX as u128) as u32,
                ) == 0
                {
                    return Err(io::Error::last_os_error());
                }
            }
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn names_include_sid_and_home_hash() {
            let a = pipe_name(Path::new("first"), "S-1-5-21-42");
            assert!(a.starts_with(r"\\.\pipe\tocapu-S-1-5-21-42-"));
            assert_eq!(a.rsplit('-').next().unwrap().len(), 8);
            assert_eq!(a, pipe_name(Path::new("first"), "S-1-5-21-42"));
            assert_ne!(a, pipe_name(Path::new("second"), "S-1-5-21-42"));
        }
    }
}
