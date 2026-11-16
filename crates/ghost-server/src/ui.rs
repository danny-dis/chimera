//! Optional same-origin, read-only browser boundary. No worker execution endpoints.
//!
//! Axum middleware contract: https://docs.rs/axum/0.7.9/axum/middleware/fn.from_fn_with_state.html
//! Assets are bounded and captured at startup, not resolved from browser paths.
use anyhow::{bail, Context, Result};
use axum::{
    body::{Body, Bytes},
    extract::{Request, State},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    Router,
};
use std::{collections::BTreeMap, fs::File, io::Read, path::Path, sync::Arc};

const MAX_ASSET_BYTES: usize = 4 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 16 * 1024 * 1024;
const MAX_ASSETS: usize = 128;
const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self' data:; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'";

struct Asset {
    body: Bytes,
    mime: &'static str,
}

pub struct UiAssets {
    authority: String,
    origin: String,
    files: BTreeMap<String, Asset>,
}

fn reject_reparse_ancestry(path: &Path) -> Result<()> {
    for ancestor in path.ancestors().filter(|entry| entry.parent().is_some()) {
        let meta = std::fs::symlink_metadata(ancestor)?;
        if meta.file_type().is_symlink() {
            bail!("UI assets may not traverse symbolic links");
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                bail!("UI assets may not traverse reparse points");
            }
        }
    }
    Ok(())
}

fn capture(path: &Path, mime: &'static str) -> Result<Asset> {
    reject_reparse_ancestry(path)?;
    if !path.is_file() {
        bail!("UI asset is not an ordinary file");
    }
    let mut body = Vec::new();
    File::open(path)?
        .take((MAX_ASSET_BYTES + 1) as u64)
        .read_to_end(&mut body)?;
    if body.len() > MAX_ASSET_BYTES {
        bail!("UI asset exceeds 4 MiB");
    }
    Ok(Asset {
        body: Bytes::from(body),
        mime,
    })
}

impl UiAssets {
    pub fn load(root: &Path, authority: String) -> Result<Self> {
        if !root.is_absolute() {
            bail!("GHOST_UI_DIR must be absolute");
        }
        reject_reparse_ancestry(root)?;
        let index = capture(&root.join("index.html"), "text/html; charset=utf-8")
            .context("reading UI index.html")?;
        let mut total = index.body.len();
        let mut files = BTreeMap::from([("/".into(), index)]);
        let assets = root.join("assets");
        reject_reparse_ancestry(&assets)?;
        for entry in std::fs::read_dir(&assets)? {
            let entry = entry?;
            if files.len() >= MAX_ASSETS {
                bail!("UI build contains too many assets");
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("non-UTF8 UI asset name"))?;
            if name.starts_with('.')
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
            {
                bail!("unsupported UI asset name");
            }
            let mime = match entry.path().extension().and_then(|s| s.to_str()) {
                Some("js") => "text/javascript; charset=utf-8",
                Some("css") => "text/css; charset=utf-8",
                Some("svg") => "image/svg+xml",
                Some("png") => "image/png",
                Some("webp") => "image/webp",
                Some("woff2") => "font/woff2",
                _ => bail!("unsupported UI build asset type"),
            };
            let asset = capture(&entry.path(), mime)?;
            total = total
                .checked_add(asset.body.len())
                .context("UI asset size overflow")?;
            if total > MAX_TOTAL_BYTES {
                bail!("UI build exceeds 16 MiB");
            }
            files.insert(format!("/assets/{name}"), asset);
        }
        Ok(Self {
            origin: format!("http://{authority}"),
            authority,
            files,
        })
    }

    fn serve(&self, request: Request) -> Response {
        let path = request.uri().path();
        let is_app_route = matches!(path, "/" | "/jobs" | "/system")
            || path
                .strip_prefix("/jobs/")
                .is_some_and(|id| id.parse::<ghost_core::ids::JobId>().is_ok());
        let asset = self.files.get(if is_app_route { "/" } else { path });
        match asset {
            Some(asset) => {
                let mut response = Response::new(if request.method() == Method::HEAD {
                    Body::empty()
                } else {
                    Body::from(asset.body.clone())
                });
                response
                    .headers_mut()
                    .insert(header::CONTENT_TYPE, HeaderValue::from_static(asset.mime));
                response.headers_mut().insert(
                    header::CONTENT_LENGTH,
                    HeaderValue::from_str(&asset.body.len().to_string())
                        .expect("usize is a valid header"),
                );
                response
            }
            None if path == "/api" || path.starts_with("/api/") => (
                StatusCode::NOT_FOUND,
                [(header::CONTENT_TYPE, "application/json")],
                r#"{"error":"not found"}"#,
            )
                .into_response(),
            None => (StatusCode::NOT_FOUND, "not found").into_response(),
        }
    }
}

async fn browser_boundary(
    State(ui): State<Arc<UiAssets>>,
    request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    let same_host =
        headers.get(header::HOST).and_then(|h| h.to_str().ok()) == Some(ui.authority.as_str());
    let same_origin = headers
        .get(header::ORIGIN)
        .is_none_or(|value| value.to_str().ok() == Some(ui.origin.as_str()));
    let safe_site = headers
        .get("sec-fetch-site")
        .is_none_or(|value| matches!(value.to_str().ok(), Some("same-origin" | "none")));
    let mut response = if !same_host || !same_origin || !safe_site {
        (StatusCode::FORBIDDEN, "browser origin refused").into_response()
    } else if request.method() != Method::GET && request.method() != Method::HEAD {
        (
            StatusCode::METHOD_NOT_ALLOWED,
            "read-only console: mutations disabled",
        )
            .into_response()
    } else {
        next.run(request).await
    };
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CSP),
    );
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response
}

pub fn attach(app: Router, captured: UiAssets) -> Router {
    let ui = Arc::new(captured);
    let assets = ui.clone();
    app.fallback(move |request: Request| {
        let assets = assets.clone();
        async move { assets.serve(request) }
    })
    .layer(middleware::from_fn_with_state(ui, browser_boundary))
}
