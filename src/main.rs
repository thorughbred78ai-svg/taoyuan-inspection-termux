//! 桃園市工程主辦機關工程督導紀錄 —— Termux 本機伺服器版
//!
//! 設計重點（Security / Privacy by Design）：
//! - 僅綁定 127.0.0.1，不對區域網路開放
//! - 檢查 Host / Origin 標頭（防 DNS rebinding 與跨站請求）
//! - 每次啟動產生隨機 Token，所有 /api/* 皆需帶 X-Token
//! - 檔名白名單（僅 .pdf/.csv/.json）並過濾路徑字元（防 path traversal）
//! - 自動存檔檔案權限 0600，僅限本人讀寫
//! - 不使用任何第三方 crate，無外部網路連線

use std::collections::HashMap;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const INDEX_HTML: &str = include_str!("../assets/index.html");
const BRIDGE_SHIM: &str = include_str!("../assets/bridge_shim.js");

/// 單一請求本文上限（含 Base64 照片的 PDF/JSON）
const MAX_BODY: usize = 96 * 1024 * 1024;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const DEFAULT_PORT: u16 = 8787;

const CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; \
style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; \
object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

struct AppState {
    page: String,
    token: String,
    port: u16,
    data_dir: PathBuf,
    export_dir: PathBuf,
    use_csp: bool,
}

struct Request {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return;
    }
    let mut port: u16 = env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_PORT);
    let mut open_browser = true;
    let mut use_csp = true;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                i += 1;
                match args.get(i).and_then(|v| v.parse::<u16>().ok()) {
                    Some(p) if p >= 1024 => port = p,
                    _ => {
                        eprintln!("--port 需為 1024 以上的整數");
                        process::exit(2);
                    }
                }
            }
            "--no-open" => open_browser = false,
            "--no-csp" => use_csp = false,
            other => {
                eprintln!("未知參數：{other}（使用 --help 查看說明）");
                process::exit(2);
            }
        }
        i += 1;
    }

    // 預設僅綁定本機回送位址；埠被占用時往後嘗試 10 個埠。
    // BIND_ADDR（host:port）指定時精確綁定該位址，失敗即優雅退出（不往後試埠）。
    let (listener, port) = if let Ok(bind_addr) = env::var("BIND_ADDR") {
        match TcpListener::bind(&bind_addr) {
            Ok(l) => {
                let p = l.local_addr().map(|a| a.port()).unwrap_or(port);
                (l, p)
            }
            Err(e) => {
                eprintln!("無法綁定 {bind_addr}：{e}（位址已被占用或無效；請改用其他 PORT 或 BIND_ADDR）");
                process::exit(1);
            }
        }
    } else {
        let mut bound: Option<(TcpListener, u16)> = None;
        for p in port..=port.saturating_add(10) {
            if let Ok(l) = TcpListener::bind(("127.0.0.1", p)) {
                bound = Some((l, p));
                break;
            }
        }
        match bound {
            Some(v) => v,
            None => {
                eprintln!("無法綁定 127.0.0.1:{port}～{}，請以 --port 或 PORT 指定其他埠", port + 10);
                process::exit(1);
            }
        }
    };

    let home = PathBuf::from(env::var("HOME").unwrap_or_else(|_| ".".to_string()));
    let data_dir = home.join(".taoyuan_inspection");
    if let Err(e) = fs::create_dir_all(&data_dir) {
        eprintln!("無法建立資料目錄 {}：{e}", data_dir.display());
        process::exit(1);
    }
    let export_dir = pick_export_dir(&home);

    let token = random_token();
    let shim = BRIDGE_SHIM.replace("__TOKEN__", &token);
    let page = INDEX_HTML.replacen("<head>", &format!("<head>\n<script>{shim}</script>"), 1);

    let state = Arc::new(AppState {
        page,
        token,
        port,
        data_dir,
        export_dir,
        use_csp,
    });

    let url = format!("http://127.0.0.1:{port}/");
    println!("====================================================");
    println!(" 桃園市工程主辦機關工程督導紀錄（Termux 本機版）");
    println!("====================================================");
    println!(" 網址      ：{url}");
    println!(" 匯出資料夾：{}", state.export_dir.display());
    println!(" 自動存檔  ：{}", state.data_dir.join("autosave.json").display());
    println!(" 結束方式  ：按 App 內「退出」，或在此視窗按 Ctrl+C");
    println!("----------------------------------------------------");

    if open_browser {
        // 需安裝 termux-api；失敗時忽略，使用者可手動開啟網址
        if let Ok(mut c) = Command::new("termux-open-url")
            .arg(&url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            thread::spawn(move || {
                let _ = c.wait();
            });
        }
    }

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                let st = Arc::clone(&state);
                thread::spawn(move || {
                    let _ = s.set_read_timeout(Some(Duration::from_secs(60)));
                    let _ = s.set_write_timeout(Some(Duration::from_secs(60)));
                    handle(s, &st);
                });
            }
            Err(e) => eprintln!("連線錯誤：{e}"),
        }
    }
}

fn print_help() {
    println!(
        "taoyuan-inspection {}\n\n用法：taoyuan-inspection [選項]\n\n選項：\n  --port <N>   指定埠（預設 {DEFAULT_PORT}，需 >= 1024）\n  --no-open    不自動以瀏覽器開啟（預設會呼叫 termux-open-url）\n  --no-csp     停用 Content-Security-Policy（僅在頁面異常時除錯用）\n  -h, --help   顯示說明",
        env!("CARGO_PKG_VERSION")
    );
}

/// 選擇匯出資料夾：優先使用 Termux 連結的公用「下載」資料夾
fn pick_export_dir(home: &Path) -> PathBuf {
    let candidates = [
        home.join("storage/downloads"),
        home.join("storage/shared/Download"),
        PathBuf::from("/sdcard/Download"),
    ];
    for c in candidates.iter() {
        if c.is_dir() {
            return c.clone();
        }
    }
    let fallback = home.join("inspection_exports");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

fn random_token() -> String {
    let mut buf = [0u8; 16];
    let ok = fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut buf))
        .is_ok();
    if !ok {
        // 後備方案（極少用到）：以時間與行程資訊混合
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mix = n ^ ((process::id() as u128) << 64);
        buf.copy_from_slice(&mix.to_le_bytes());
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

// ---------------------------------------------------------------- HTTP 處理

fn handle(mut stream: TcpStream, st: &AppState) {
    let req = match read_request(&stream) {
        Ok(r) => r,
        Err((code, msg)) => {
            let _ = respond(&mut stream, st, code, "text/plain; charset=utf-8", msg.as_bytes());
            return;
        }
    };

    // 防 DNS rebinding：Host 必須為本機位址＋本服務埠
    let host_ok = req
        .headers
        .get("host")
        .map(|h| h == &format!("127.0.0.1:{}", st.port) || h == &format!("localhost:{}", st.port))
        .unwrap_or(false);
    if !host_ok {
        let _ = respond(&mut stream, st, 403, "text/plain; charset=utf-8", b"forbidden host");
        return;
    }
    // 若帶 Origin（跨來源/POST 請求），必須與自身相同
    if let Some(origin) = req.headers.get("origin") {
        let host = req.headers.get("host").cloned().unwrap_or_default();
        if origin != &format!("http://{host}") {
            let _ = respond(&mut stream, st, 403, "text/plain; charset=utf-8", b"forbidden origin");
            return;
        }
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            let _ = respond(&mut stream, st, 200, "text/html; charset=utf-8", st.page.as_bytes());
        }
        ("GET", "/favicon.ico") => {
            let _ = respond(&mut stream, st, 204, "image/x-icon", b"");
        }
        ("GET", "/healthz") => {
            let _ = respond(&mut stream, st, 200, "text/plain; charset=utf-8", b"ok");
        }
        (_, p) if p.starts_with("/api/") => api(&mut stream, st, &req),
        ("GET", _) | ("POST", _) => {
            let _ = respond(&mut stream, st, 404, "text/plain; charset=utf-8", b"not found");
        }
        _ => {
            let _ = respond(&mut stream, st, 405, "text/plain; charset=utf-8", b"method not allowed");
        }
    }
}

fn api(stream: &mut TcpStream, st: &AppState, req: &Request) {
    let token_ok = req
        .headers
        .get("x-token")
        .map(|t| ct_eq(t.as_bytes(), st.token.as_bytes()))
        .unwrap_or(false);
    if !token_ok {
        let _ = respond(stream, st, 401, "application/json; charset=utf-8", br#"{"ok":false,"error":"unauthorized"}"#);
        return;
    }

    let autosave_path = st.data_dir.join("autosave.json");
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/api/autosave") => match fs::read(&autosave_path) {
            Ok(bytes) if !bytes.is_empty() => {
                let _ = respond(stream, st, 200, "application/json; charset=utf-8", &bytes);
            }
            _ => {
                let _ = respond(stream, st, 204, "application/json; charset=utf-8", b"");
            }
        },
        ("POST", "/api/autosave") => {
            if std::str::from_utf8(&req.body).is_err() {
                let _ = respond(stream, st, 400, "application/json; charset=utf-8", br#"{"ok":false,"error":"invalid utf-8"}"#);
                return;
            }
            match write_private_atomic(&autosave_path, &req.body) {
                Ok(()) => {
                    let _ = respond(stream, st, 200, "application/json; charset=utf-8", br#"{"ok":true}"#);
                }
                Err(e) => {
                    let body = format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&e.to_string()));
                    let _ = respond(stream, st, 500, "application/json; charset=utf-8", body.as_bytes());
                }
            }
        }
        ("POST", "/api/save") => {
            let name = req.query.get("name").cloned().unwrap_or_default();
            let share = req.query.get("share").map(|s| s == "1").unwrap_or(false);
            let b64 = match std::str::from_utf8(&req.body) {
                Ok(s) => s,
                Err(_) => {
                    let _ = respond(stream, st, 400, "application/json; charset=utf-8", br#"{"ok":false,"error":"invalid body"}"#);
                    return;
                }
            };
            match save_export(&st.export_dir, &name, b64) {
                Ok(path) => {
                    if share {
                        try_share(&path);
                    }
                    let body = format!(r#"{{"ok":true,"path":"{}"}}"#, json_escape(&path.to_string_lossy()));
                    let _ = respond(stream, st, 200, "application/json; charset=utf-8", body.as_bytes());
                }
                Err(msg) => {
                    let body = format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&msg));
                    let _ = respond(stream, st, 400, "application/json; charset=utf-8", body.as_bytes());
                }
            }
        }
        ("POST", "/api/exit") => {
            let _ = respond(stream, st, 200, "application/json; charset=utf-8", br#"{"ok":true}"#);
            let _ = stream.flush();
            println!("收到退出指令，服務已停止。");
            process::exit(0);
        }
        _ => {
            let _ = respond(stream, st, 404, "application/json; charset=utf-8", br#"{"ok":false,"error":"not found"}"#);
        }
    }
}

fn read_request(stream: &TcpStream) -> Result<Request, (u16, String)> {
    let mut reader = BufReader::new(stream);

    let mut line = String::new();
    let n = reader.read_line(&mut line).map_err(|_| (400, "bad request".to_string()))?;
    if n == 0 {
        return Err((400, "empty request".to_string()));
    }
    let mut parts = line.trim_end().split_whitespace();
    let method = parts.next().ok_or((400, "bad request line".to_string()))?.to_string();
    let target = parts.next().ok_or((400, "bad request line".to_string()))?.to_string();

    let mut headers: HashMap<String, String> = HashMap::new();
    let mut total = line.len();
    loop {
        let mut h = String::new();
        let n = reader.read_line(&mut h).map_err(|_| (400, "bad header".to_string()))?;
        if n == 0 {
            break;
        }
        total += n;
        if total > MAX_HEADER_BYTES {
            return Err((431, "headers too large".to_string()));
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if len > MAX_BODY {
        return Err((413, "payload too large".to_string()));
    }
    let mut body = vec![0u8; len];
    if len > 0 {
        reader.read_exact(&mut body).map_err(|_| (400, "incomplete body".to_string()))?;
    }

    let (path, query_str) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };
    let mut query = HashMap::new();
    for pair in query_str.split('&').filter(|s| !s.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        query.insert(percent_decode(k), percent_decode(v));
    }

    Ok(Request { method, path, query, headers, body })
}

fn respond(stream: &mut TcpStream, st: &AppState, code: u16, ctype: &str, body: &[u8]) -> std::io::Result<()> {
    let reason = match code {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        _ => "Internal Server Error",
    };
    let mut head = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n",
        body.len()
    );
    if st.use_csp && ctype.starts_with("text/html") {
        head.push_str(&format!("Content-Security-Policy: {CSP}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

// ---------------------------------------------------------------- 檔案處理

/// 以 0600 權限原子寫入（先寫暫存檔再 rename）
fn write_private_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

fn save_export(dir: &Path, raw_name: &str, b64: &str) -> Result<PathBuf, String> {
    let name = sanitize_filename(raw_name).ok_or_else(|| "檔名無效，或副檔名不在允許清單（pdf/csv/json）".to_string())?;
    let bytes = base64_decode(b64).ok_or_else(|| "Base64 內容無效".to_string())?;
    fs::create_dir_all(dir).map_err(|e| format!("無法建立資料夾：{e}"))?;

    let mut target = dir.join(&name);
    let mut n = 1;
    while target.exists() && n < 1000 {
        let (stem, ext) = split_ext(&name);
        target = dir.join(format!("{stem}_{n}.{ext}"));
        n += 1;
    }
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&target)
        .map_err(|e| format!("無法寫入檔案：{e}"))?;
    f.write_all(&bytes).map_err(|e| format!("寫入失敗：{e}"))?;
    Ok(target)
}

fn split_ext(name: &str) -> (&str, &str) {
    match name.rsplit_once('.') {
        Some((s, e)) => (s, e),
        None => (name, ""),
    }
}

/// 過濾檔名：移除路徑與危險字元，僅允許 pdf/csv/json 副檔名
fn sanitize_filename(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let cleaned = cleaned.trim().trim_start_matches('.').to_string();
    let cleaned: String = cleaned.chars().take(120).collect();
    if cleaned.is_empty() {
        return None;
    }
    let ext = cleaned.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
    if matches!(ext.as_str(), "pdf" | "csv" | "json") {
        Some(cleaned)
    } else {
        None
    }
}

/// 呼叫 termux-share 開啟 Android 分享選單（需安裝 termux-api 套件與 Termux:API App）
fn try_share(path: &Path) {
    let ctype = match path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("pdf") => "application/pdf",
        Some("csv") => "text/csv",
        _ => "application/json",
    };
    if let Ok(mut c) = Command::new("termux-share")
        .args(["-a", "send", "-c", ctype])
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        thread::spawn(move || {
            let _ = c.wait();
        });
    }
}

// ---------------------------------------------------------------- 工具函式

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hi = (b[i + 1] as char).to_digit(16);
            let lo = (b[i + 2] as char).to_digit(16);
            if let (Some(h), Some(l)) = (hi, lo) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a') as u32 + 26),
            b'0'..=b'9' => Some((c - b'0') as u32 + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    let mut buf: u32 = 0;
    let mut bits = 0;
    let mut padding = 0;
    for &c in input.as_bytes() {
        if c.is_ascii_whitespace() {
            continue;
        }
        if c == b'=' {
            padding += 1;
            continue;
        }
        if padding > 0 {
            return None; // 填充字元之後不應再有資料
        }
        buf = (buf << 6) | val(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    if padding > 2 {
        return None;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_basic() {
        assert_eq!(base64_decode("SGVsbG8=").unwrap(), b"Hello");
        assert_eq!(base64_decode("SGVsbG8h").unwrap(), b"Hello!");
        assert_eq!(base64_decode("SGk=").unwrap(), b"Hi");
        assert_eq!(base64_decode("").unwrap(), b"");
        assert_eq!(base64_decode("SGVs\nbG8=").unwrap(), b"Hello");
    }

    #[test]
    fn base64_rejects_garbage() {
        assert!(base64_decode("SGVs*bG8=").is_none());
        assert!(base64_decode("SG=Vs").is_none());
    }

    #[test]
    fn percent_decoding_utf8() {
        assert_eq!(percent_decode("%E5%B7%A5%E7%A8%8B.pdf"), "工程.pdf");
        assert_eq!(percent_decode("a%20b"), "a b");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz"), "%zz");
        assert_eq!(percent_decode("%4"), "%4");
    }

    #[test]
    fn filename_sanitize() {
        assert_eq!(sanitize_filename("工程督導紀錄_測試.pdf").unwrap(), "工程督導紀錄_測試.pdf");
        assert_eq!(sanitize_filename("../../etc/passwd.csv").unwrap(), "_.._etc_passwd.csv");
        assert!(sanitize_filename("evil.sh").is_none());
        assert!(sanitize_filename("noext").is_none());
        assert!(sanitize_filename("").is_none());
        assert!(sanitize_filename(".pdf").is_none());
        assert_eq!(sanitize_filename("a/b\\c.JSON").unwrap(), "a_b_c.JSON");
    }

    #[test]
    fn constant_time_eq() {
        assert!(ct_eq(b"abc", b"abc"));
        assert!(!ct_eq(b"abc", b"abd"));
        assert!(!ct_eq(b"abc", b"ab"));
    }

    #[test]
    fn json_escaping() {
        assert_eq!(json_escape("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }
}
