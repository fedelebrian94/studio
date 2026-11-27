use std::{io::{self, Read, Write}, net::TcpListener, path::Path, process::{Command, Stdio}, time::{Duration, Instant}};

pub fn verify(edge: &Path, profile: &Path) -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let url = format!("http://{}/", listener.local_addr()?);
    let mut child = Command::new(edge)
        .args(["--headless", "--disable-gpu", "--mute-audio", "--autoplay-policy=no-user-gesture-required"])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(url).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    let deadline = Instant::now() + Duration::from_secs(12);
    let result = (|| {
        while Instant::now() < deadline {
            let (mut stream, _) = match listener.accept() {
                Ok(connection) => connection,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(20)); continue;
                }
                Err(e) => return Err(e)
            };
            stream.set_read_timeout(Some(Duration::from_millis(300)))?;
            let mut bytes = [0; 4096];
            let Ok(size) = stream.read(&mut bytes) else { continue };
            let request = String::from_utf8_lossy(&bytes[..size]);
            if request.starts_with("GET /passed ") { return Ok(()); }
            if request.starts_with("GET /failed ") { return Err(io::Error::other("Half-speed playback measurement failed")); }
            if request.starts_with("GET / ") {
                let page = include_str!("../index.html").replace("</html>", concat!("<script>", include_str!("playback_check.js"), "</script></html>"));
                write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", page.len(), page)?;
            }
        }
        Err(io::Error::other("Playback check timed out"))
    })();
    let _ = child.kill();
    let _ = child.wait();
    result
}
