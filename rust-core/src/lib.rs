pub mod data;

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use qrcode::render::svg;
use qrcode::QrCode;
use std::fs::File;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

static SERVER_RUNNING: AtomicBool = AtomicBool::new(false);

struct ShareConfig {
    apk_path: String,
    brand_name: String,
    brand_subtitle: String,
    accent: String,
}

fn parse_brand(brand_json: &str) -> (String, String, String) {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(brand_json) {
        let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("STI Exam Reviewer").to_string();
        let subtitle = v.get("subtitle").and_then(|x| x.as_str()).unwrap_or("STI College Kalibo · BSCPE 3-1").to_string();
        let accent = v.get("accent").and_then(|x| x.as_str()).unwrap_or("#2563eb").to_string();
        return (name, subtitle, accent);
    }
    ("STI Exam Reviewer".to_string(), "STI College Kalibo · BSCPE 3-1".to_string(), "#2563eb".to_string())
}

fn html_escape(input: &str) -> String {
    input.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn build_share_html(cfg: &ShareConfig) -> String {
    let name = html_escape(&cfg.brand_name);
    let subtitle = html_escape(&cfg.brand_subtitle);
    let accent = html_escape(&cfg.accent);
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{name} — Wi-Fi Share</title>
<style>
  :root {{ --accent: {accent}; }}
  * {{ box-sizing: border-box; }}
  body {{ margin: 0; font-family: system-ui, -apple-system, sans-serif; background: #0b1120; color: #f8fafc; }}
  header {{ background: linear-gradient(135deg, var(--accent), #0f172a); padding: 24px 18px; }}
  h1 {{ margin: 0 0 6px; font-size: 1.45rem; }}
  .sub {{ opacity: 0.9; font-size: 0.92rem; }}
  .wrap {{ max-width: 720px; margin: 0 auto; padding: 16px; }}
  .cta {{ display: block; text-align: center; background: var(--accent); color: #fff; text-decoration: none; padding: 14px 18px; border-radius: 12px; font-weight: 700; margin-bottom: 18px; }}
  .tabs {{ display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 14px; }}
  .tab {{ border: 1px solid #334155; background: #1e293b; color: #e2e8f0; padding: 7px 12px; border-radius: 999px; font-size: 0.85rem; cursor: pointer; }}
  .tab.active {{ background: var(--accent); border-color: var(--accent); color: #fff; font-weight: 700; }}
  .card {{ background: #111827; border: 1px solid #1f2937; border-radius: 14px; padding: 14px; margin-bottom: 12px; }}
  .badge {{ display: inline-block; font-size: 0.72rem; font-weight: 700; padding: 2px 8px; border-radius: 999px; background: #1e293b; color: #93c5fd; margin-right: 6px; }}
  .formula {{ background: #0f172a; border-left: 3px solid var(--accent); padding: 8px 10px; border-radius: 6px; font-family: ui-monospace, monospace; font-size: 0.84rem; margin: 6px 0; white-space: pre-wrap; }}
  ul {{ padding-left: 18px; margin: 8px 0; }}
  li {{ margin-bottom: 5px; line-height: 1.45; font-size: 0.92rem; color: #cbd5e1; }}
</style>
</head>
<body>
<header>
  <div class="wrap" style="padding:0">
    <h1>{name}</h1>
    <div class="sub">{subtitle} · Shared over Local Wi-Fi (Rust Server)</div>
  </div>
</header>
<div class="wrap">
  <a class="cta" href="/app.apk">Download Android App (.apk)</a>
  <div class="tabs" id="qTabs"></div>
  <div id="list">Loading handouts...</div>
</div>
<script>
let all = [];
let activeQ = "Final";
const quarters = ["Final", "Pre-final", "Midterm", "Prelim", "All"];
function renderTabs() {{
  document.getElementById("qTabs").innerHTML = quarters.map(q =>
    `<button class="tab ${{q===activeQ?'active':''}}" onclick="setQ('${{q}}')">${{q}}</button>`
  ).join("");
}}
function setQ(q) {{ activeQ = q; renderTabs(); renderList(); }}
function renderList() {{
  const items = activeQ === "All" ? all : all.filter(x => x.quarter === activeQ);
  document.getElementById("list").innerHTML = items.map(h => `
    <div class="card">
      <div><span class="badge">${{h.quarter}}</span><span class="badge">${{h.subject}}</span></div>
      <h3 style="margin:8px 0 6px">${{h.module}}</h3>
      ${{(h.formulas||[]).map(f => `<div class="formula">${{f}}</div>`).join("")}}
      <ul>${{(h.points||[]).map(p => `<li>${{p}}</li>`).join("")}}</ul>
    </div>
  `).join("");
}}
fetch("/api/handouts").then(r => r.json()).then(d => {{ all = d; renderTabs(); renderList(); }});
</script>
</body>
</html>"#
    )
}

fn handle_client(mut stream: TcpStream, cfg: Arc<Mutex<ShareConfig>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut buf = [0u8; 2048];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let path = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
    if path == "/api/handouts" {
        let body = data::handouts_json();
        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    if path == "/api/schedule" {
        let body = data::schedule_json();
        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    if path == "/app.apk" {
        let apk_path = cfg.lock().unwrap().apk_path.clone();
        if let Ok(mut file) = File::open(&apk_path) {
            let len = file.metadata().map(|m| m.len()).unwrap_or(0);
            let header = format!("HTTP/1.1 200 OK\r\nContent-Type: application/vnd.android.package-archive\r\nContent-Disposition: attachment; filename=\"sti-exam-reviewer.apk\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", len);
            if stream.write_all(header.as_bytes()).is_ok() {
                let mut chunk = [0u8; 32768];
                while let Ok(read_n) = file.read(&mut chunk) {
                    if read_n == 0 || stream.write_all(&chunk[..read_n]).is_err() {
                        break;
                    }
                }
            }
            return;
        }
        let body = "APK not available.";
        let resp = format!("HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    let body = build_share_html(&cfg.lock().unwrap());
    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
    let _ = stream.write_all(resp.as_bytes());
}

#[no_mangle]
pub extern "system" fn Java_edu_sti_kalibo_reviewer_RustBridge_getHandoutsJson<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    env.new_string(data::handouts_json()).expect("JNI string").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_edu_sti_kalibo_reviewer_RustBridge_getScheduleJson<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    env.new_string(data::schedule_json()).expect("JNI string").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_edu_sti_kalibo_reviewer_RustBridge_getUpdaterConfigJson<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    env.new_string(data::updater_config_json()).expect("JNI string").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_edu_sti_kalibo_reviewer_RustBridge_generateQrSvg<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    text: JString<'local>,
) -> jstring {
    let input: String = env.get_string(&text).map(|s| s.into()).unwrap_or_default();
    let svg_str = match QrCode::new(input.as_bytes()) {
        Ok(code) => code
            .render::<svg::Color>()
            .min_dimensions(240, 240)
            .dark_color(svg::Color("#0f172a"))
            .light_color(svg::Color("#ffffff"))
            .build(),
        Err(_) => "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>".to_string(),
    };
    env.new_string(svg_str).expect("QR SVG").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_edu_sti_kalibo_reviewer_RustBridge_startWifiServer<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    port: jint,
    apk_path: JString<'local>,
    brand_json: JString<'local>,
) -> jboolean {
    let apk: String = env.get_string(&apk_path).map(|s| s.into()).unwrap_or_default();
    let brand: String = env.get_string(&brand_json).map(|s| s.into()).unwrap_or_default();
    let (brand_name, brand_subtitle, accent) = parse_brand(&brand);
    if SERVER_RUNNING.swap(true, Ordering::SeqCst) {
        return JNI_TRUE;
    }
    let listener = match TcpListener::bind(("0.0.0.0", port as u16)) {
        Ok(l) => l,
        Err(_) => {
            SERVER_RUNNING.store(false, Ordering::SeqCst);
            return JNI_FALSE;
        }
    };
    let _ = listener.set_nonblocking(true);
    let cfg = Arc::new(Mutex::new(ShareConfig { apk_path: apk, brand_name, brand_subtitle, accent }));
    thread::spawn(move || {
        while SERVER_RUNNING.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let cfg_clone = Arc::clone(&cfg);
                    thread::spawn(move || handle_client(stream, cfg_clone));
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        SERVER_RUNNING.store(false, Ordering::SeqCst);
    });
    JNI_TRUE
}

#[no_mangle]
pub extern "system" fn Java_edu_sti_kalibo_reviewer_RustBridge_stopWifiServer<'local>(
    _env: JNIEnv<'local>,
    _class: JClass<'local>,
) {
    SERVER_RUNNING.store(false, Ordering::SeqCst);
}
