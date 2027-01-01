//! Downloads with Windows' own part for it, WinHTTP: with the proxy and the certificates that the computer is set to.

use crate::wide;
use kolmus_core::download::Piece;
use std::ffi::c_void;
use windows::Win32::Networking::WinHttp::*;
use windows::core::{Error, PCWSTR, Result, w};

struct Handle(*mut c_void);

impl Handle {
    fn new(h: *mut c_void) -> Result<Handle> {
        if h.is_null() { Err(Error::from_thread()) } else { Ok(Handle(h)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// kolmus_core::download::Fetch
pub fn fetch(address: &str, from: u64, take: &mut dyn FnMut(Piece) -> bool) -> std::result::Result<(), String> {
    get(address, from, take).map_err(|e| e.to_string())
}

fn get(address: &str, from: u64, take: &mut dyn FnMut(Piece) -> bool) -> Result<()> {
    unsafe {
        let address = wide(address);
        let mut parts = URL_COMPONENTS { dwStructSize: size_of::<URL_COMPONENTS>() as u32, dwHostNameLength: u32::MAX, dwUrlPathLength: u32::MAX, ..Default::default() };
        WinHttpCrackUrl(&address[..address.len() - 1], 0, &mut parts)?;
        let mut host = std::slice::from_raw_parts(parts.lpszHostName.0, parts.dwHostNameLength as usize).to_vec();
        host.push(0);

        // each closes before the one above it
        let agent = Handle::new(WinHttpOpen(w!("kolmus"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(agent.0, 15000, 15000, 15000, 15000)?;
        let server = Handle::new(WinHttpConnect(agent.0, PCWSTR(host.as_ptr()), parts.nPort, 0))?;
        let secure = if parts.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let request = Handle::new(WinHttpOpenRequest(server.0, w!("GET"), PCWSTR(parts.lpszUrlPath.0), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), secure))?;
        let range = wide(&format!("Range: bytes={from}-"));
        WinHttpSendRequest(request.0, (from > 0).then_some(&range[..range.len() - 1]), None, 0, 0, 0)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;

        let header = |which: u32| {
            let mut b = [0u16; 200];
            let mut n = size_of_val(&b) as u32;
            WinHttpQueryHeaders(request.0, which, PCWSTR::null(), Some(b.as_mut_ptr().cast()), &mut n, std::ptr::null_mut()).ok()?;
            Some(String::from_utf16_lossy(&b[..n as usize / 2]))
        };
        let number = |which| header(which).and_then(|s| s.trim().parse::<u64>().ok());
        let status = number(WINHTTP_QUERY_STATUS_CODE).unwrap_or(0) as u32;
        if !take(Piece::Answer { status, length: number(WINHTTP_QUERY_CONTENT_LENGTH), range: header(WINHTTP_QUERY_CONTENT_RANGE) }) {
            return Ok(());
        }
        let mut b = vec![0u8; 1 << 16];
        loop {
            let mut n = 0;
            WinHttpReadData(request.0, b.as_mut_ptr().cast(), b.len() as u32, &mut n)?;
            if n == 0 || !take(Piece::Bytes(&b[..n as usize])) {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};

    /// What came from a server that gives this answer, and what was asked of it.
    fn ask(from: u64, answers: &'static [&'static str], limit: usize) -> (Option<(u32, Option<u64>, Option<String>)>, Vec<u8>, bool, String) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/a/b.tzf.gz", l.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let mut asked = String::new();
            for a in answers {
                let mut s = l.accept().unwrap().0;
                for line in BufReader::new(s.try_clone().unwrap()).lines().map_while(std::io::Result::ok).take_while(|l| !l.is_empty()) {
                    if line.starts_with("GET") || line.to_lowercase().starts_with("range") {
                        asked += &format!("{line}|");
                    }
                }
                s.write_all(a.as_bytes()).unwrap();
            }
            asked
        });
        let (mut answer, mut body) = (None, Vec::new());
        let end = fetch(&address, from, &mut |p| {
            match p {
                Piece::Answer { status, length, range } => answer = Some((status, length, range)),
                Piece::Bytes(b) => body.extend(b),
            }
            body.len() < limit
        });
        (answer, body, end.is_ok(), server.join().unwrap())
    }

    #[test]
    fn answers() {
        let (a, b, ok, asked) = ask(0, &["HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello"], 99);
        assert_eq!((a, &b[..], ok), (Some((200, Some(5), None)), &b"hello"[..], true));
        assert_eq!(asked, "GET /a/b.tzf.gz HTTP/1.1|");
        let (a, b, _, asked) = ask(3, &["HTTP/1.1 302 Found\r\nLocation: /c?d=e\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 3-4/5\r\nContent-Length: 2\r\nConnection: close\r\n\r\nlo"], 99);
        assert_eq!((a, &b[..]), (Some((206, Some(2), Some("bytes 3-4/5".into()))), &b"lo"[..]));
        assert!(asked.contains("/c?d=e") && asked.matches("bytes=3-").count() == 2, "{asked}");
        assert_eq!(ask(0, &["HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"], 99).0.unwrap().0, 404);
        // cut in the middle: an error or a short file, and what came is given
        assert_eq!(ask(0, &["HTTP/1.1 200 OK\r\nContent-Length: 50\r\nConnection: close\r\n\r\nhel"], 99).1, b"hel");
        assert!(fetch("http://127.0.0.1:9/", 0, &mut |_| true).is_err());
    }
}
