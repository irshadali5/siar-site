pub mod docs;
pub mod router;
pub mod templates;

use axum::http::StatusCode;

#[cfg(target_arch = "wasm32")]
mod wasm_runtime {
    use std::cell::RefCell;
    use axum::http::StatusCode;
    use tower_service::Service;
    use worker::*;

    thread_local! {
        static CF_ENV: RefCell<Option<Env>> = const { RefCell::new(None) };
    }

    #[worker::send]
    pub async fn fetch_asset_text(rel_path: &str) -> std::result::Result<String, (StatusCode, String)> {
        let env = CF_ENV.with(|cell| cell.borrow().clone()).ok_or_else(|| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Cloudflare Worker Env unavailable".to_string(),
            )
        })?;

        let fetcher = env.assets("ASSETS").map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("ASSETS binding error: {e}"),
            )
        })?;

        let url = format!("https://assets.local/content/{}", rel_path.trim_start_matches('/'));
        let resp = fetcher.fetch(&url, None).await.map_err(|e| {
            (
                StatusCode::BAD_GATEWAY,
                format!("Failed to fetch asset {rel_path}: {e}"),
            )
        })?;

        if resp.status() == StatusCode::NOT_FOUND {
            return Err((StatusCode::NOT_FOUND, format!("Markdown not found: {rel_path}")));
        }

        let bytes = axum::body::to_bytes(axum::body::Body::new(resp.into_body()), 10 * 1024 * 1024)
            .await
            .map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to read asset body: {e}"),
                )
            })?;

        String::from_utf8(bytes.to_vec()).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Invalid UTF-8 in markdown asset {rel_path}: {e}"),
            )
        })
    }

    #[event(fetch)]
    pub async fn main(
        req: HttpRequest,
        env: Env,
        _ctx: Context,
    ) -> Result<axum::http::Response<axum::body::Body>> {
        console_error_panic_hook::set_once();

        CF_ENV.with(|cell| {
            *cell.borrow_mut() = Some(env);
        });

        let mut app = crate::router::build_router();
        let response = app.call(req).await.map_err(|err| Error::RustError(err.to_string()))?;

        CF_ENV.with(|cell| {
            *cell.borrow_mut() = None;
        });

        Ok(response)
    }
}

pub async fn load_markdown_file(rel_path: &str) -> Result<String, (StatusCode, String)> {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_runtime::fetch_asset_text(rel_path).await
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::fs::read_to_string(rel_path).await.map_err(|e| {
            (
                StatusCode::NOT_FOUND,
                format!("Could not read markdown file {rel_path}: {e}"),
            )
        })
    }
}
