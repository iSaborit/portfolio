use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use crate::error::{Result, SiteError};

#[derive(Debug, Clone)]
pub struct AssetManifest {
    pub css_path: String,
    pub js_path: String,
    pub has_wasm: bool,
}

fn short_hash(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())[..8].to_string()
}

/// Minimal safe CSS minifier (strips comments and collapses blank lines without breaking calc/strings).
fn minify_css(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut in_comment = false;

    while i < bytes.len() {
        if !in_comment && i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            in_comment = true;
            i += 2;
            continue;
        }
        if in_comment {
            if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                in_comment = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn build_assets(assets_dir: &Path, out_dir: &Path) -> Result<AssetManifest> {
    let css_src = assets_dir.join("css/style.css");
    let css_raw = fs::read_to_string(&css_src).map_err(|source| SiteError::Io {
        path: css_src.clone(),
        source,
    })?;
    let css_min = minify_css(&css_raw);
    let css_hash = short_hash(css_min.as_bytes());
    let css_rel = format!("assets/style.{css_hash}.css");
    let css_dst = out_dir.join(&css_rel);
    if let Some(parent) = css_dst.parent() {
        fs::create_dir_all(parent).map_err(|source| SiteError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(&css_dst, css_min).map_err(|source| SiteError::Io {
        path: css_dst,
        source,
    })?;

    let js_src = assets_dir.join("js/app.js");
    let js_raw = fs::read(&js_src).map_err(|source| SiteError::Io {
        path: js_src.clone(),
        source,
    })?;
    let js_hash = short_hash(&js_raw);
    let js_rel = format!("assets/app.{js_hash}.js");
    let js_dst = out_dir.join(&js_rel);
    fs::write(&js_dst, js_raw).map_err(|source| SiteError::Io {
        path: js_dst,
        source,
    })?;

    // Copy static images (e.g. profile.png) and fonts if present.
    for sub in ["img", "fonts"] {
        let src_sub = assets_dir.join(sub);
        if src_sub.exists() {
            copy_dir_recursive(&src_sub, &out_dir.join(sub))?;
        }
    }

    // Copy compiled WASM bundle if present.
    let wasm_src = assets_dir.join("wasm");
    let mut has_wasm = false;
    if wasm_src.exists() && wasm_src.join("search_wasm.js").exists() {
        copy_dir_recursive(&wasm_src, &out_dir.join("wasm"))?;
        has_wasm = true;
    }

    Ok(AssetManifest {
        css_path: css_rel,
        js_path: js_rel,
        has_wasm,
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    for entry in WalkDir::new(src) {
        let entry = entry.map_err(|e| SiteError::Validation(format!("Walk error: {e}")))?;
        let rel = entry.path().strip_prefix(src).expect("entry is inside src");
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).map_err(|source| SiteError::Io {
                path: target,
                source,
            })?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|source| SiteError::Io {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
            fs::copy(entry.path(), &target).map_err(|source| SiteError::Io {
                path: target,
                source,
            })?;
        }
    }
    Ok(())
}
