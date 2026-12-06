use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower_service::Service;

#[tokio::test]
async fn test_pages_and_healthz() {
    let mut app = siar_site::router::build_router();

    for path in [
        "/",
        "/guide",
        "/packages",
        "/docs",
        "/plugins",
        "/simulator",
        "/verify",
        "/infra",
        "/offline",
        "/pipeline",
        "/roadmap",
        "/portal",
        "/healthz",
    ] {
        let req = Request::builder().uri(path).body(Body::empty()).unwrap();
        let resp = app.call(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "Expected 200 OK for {path}");
    }
}

#[tokio::test]
async fn test_markdown_doc_rendering_and_htmx_partial() {
    let mut app = siar_site::router::build_router();

    // Full page render of sys-arch markdown
    let req = Request::builder()
        .uri("/docs/sys-arch/01-protocol-extension-system-architecture.md")
        .body(Body::empty())
        .unwrap();
    let resp = app.call(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let html = String::from_utf8(body.to_vec()).unwrap();
    assert!(html.contains("<html"), "Full page should include HTML shell");
    assert!(html.contains("/content/sys-arch/01-protocol-extension-system-architecture.md"));

    // HTMX partial swap targeting #doc-article-container
    let req = Request::builder()
        .uri("/docs/sys-arch/01-protocol-extension-system-architecture.md")
        .header("hx-request", "true")
        .header("hx-target", "doc-article-container")
        .body(Body::empty())
        .unwrap();
    let resp = app.call(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let html = String::from_utf8(body.to_vec()).unwrap();
    assert!(!html.contains("<html"), "HTMX partial must not include full HTML shell");
    assert!(html.contains("<article class=\"docs-main-card\">"));
}

#[tokio::test]
async fn test_htmx_search() {
    let mut app = siar_site::router::build_router();
    let req = Request::builder()
        .uri("/htmx/docs/search?q=identity")
        .body(Body::empty())
        .unwrap();
    let resp = app.call(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let html = String::from_utf8(body.to_vec()).unwrap();
    assert!(html.contains("class=\"card\""));
}
