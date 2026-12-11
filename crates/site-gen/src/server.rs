use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use tiny_http::{Header, Response, Server, StatusCode};

use crate::build::build_site;
use crate::error::{Result, SiteError};

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("json") => "application/json; charset=utf-8",
        Some("xml") => "application/xml; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("woff2") => "font/woff2",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub fn serve_site(root: &Path, out_dir: &Path, port: u16) -> Result<()> {
    let local_base = format!("http://127.0.0.1:{port}");
    build_site(root, out_dir, Some(&local_base))?;

    let root_owned = root.to_path_buf();
    let out_owned = out_dir.to_path_buf();
    let local_base_clone = local_base.clone();

    // Background file watcher for auto-rebuild on save
    thread::spawn(move || {
        let (tx, rx) = mpsc::channel();
        let mut watcher: RecommendedWatcher = match notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        }) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("[watch] failed to start watcher: {e}");
                return;
            }
        };

        for dir in ["content", "data", "assets"] {
            let p = root_owned.join(dir);
            if p.exists() {
                let _ = watcher.watch(&p, RecursiveMode::Recursive);
            }
        }

        let mut last_build = Instant::now();
        while let Ok(_event) = rx.recv() {
            if last_build.elapsed() < Duration::from_millis(250) {
                continue;
            }
            thread::sleep(Duration::from_millis(80));
            while rx.try_recv().is_ok() {}
            match build_site(&root_owned, &out_owned, Some(&local_base_clone)) {
                Ok(stats) => {
                    println!("[rebuild] {} pages ready", stats.pages_written);
                }
                Err(err) => {
                    eprintln!("[rebuild error] {err}");
                }
            }
            last_build = Instant::now();
        }
    });

    let addr = format!("127.0.0.1:{port}");
    let server = Server::http(&addr)
        .map_err(|e| SiteError::Validation(format!("Failed to bind {addr}: {e}")))?;
    println!("Serving portfolio at {local_base}/ (watching content/, data/, assets/)");

    for request in server.incoming_requests() {
        let raw_url = request.url().split('?').next().unwrap_or("/");
        let clean = raw_url.trim_start_matches('/');
        let mut candidate: PathBuf = out_dir.join(clean);
        if candidate.is_dir() {
            candidate = candidate.join("index.html");
        } else if !candidate.exists() {
            let with_index = out_dir.join(clean).join("index.html");
            if with_index.exists() {
                candidate = with_index;
            }
        }

        if candidate.exists()
            && candidate.is_file()
            && let Ok(bytes) = fs::read(&candidate)
        {
            let ct = content_type_for(&candidate);
            let header = Header::from_bytes("Content-Type", ct).unwrap();
            let _ = request.respond(Response::from_data(bytes).with_header(header));
            continue;
        }

        let not_found = out_dir.join("404.html");
        let body = fs::read(&not_found).unwrap_or_else(|_| b"404 Not Found".to_vec());
        let header = Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
        let _ = request.respond(
            Response::from_data(body)
                .with_status_code(StatusCode(404))
                .with_header(header),
        );
    }

    Ok(())
}
