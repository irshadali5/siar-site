#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() {
    use tower_http::services::{ServeDir, ServeFile};

    let app = siar_site::router::build_router()
        .nest_service("/css", ServeDir::new("css"))
        .nest_service("/js", ServeDir::new("js"))
        .nest_service("/pkg", ServeDir::new("pkg"))
        .nest_service("/vectors", ServeDir::new("vectors"))
        .nest_service("/include", ServeDir::new("include"))
        .nest_service("/content", ServeDir::new("."))
        .route_service("/install.sh", ServeFile::new("install.sh"))
        .route_service("/install.ps1", ServeFile::new("install.ps1"));

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".to_string());
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind local server address");

    println!("SIAR Axum + Askama + HTMX listening on http://{addr}");
    axum::serve(listener, app).await.expect("Server error");
}

#[cfg(target_arch = "wasm32")]
fn main() {}
