use axum::{
    extract::{Path, Query},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::docs::{
    count_collection, find_in_collection, render_markdown, search_docs, DOCS,
};
use crate::templates::{
    DocArticlePartial, DocSearchResultsPartial, DocViewTemplate, DocsHubTemplate,
    GuideTemplate, HtmlTemplate, IndexTemplate, InfraTemplate, OfflineTemplate,
    PackagesTemplate, PipelineTemplate, PluginsTemplate, PortalTemplate,
    RoadmapTemplate, SimulatorTemplate, VerifyTemplate,
};

pub fn build_router() -> Router {
    Router::new()
        .route("/", get(index_page))
        .route("/guide", get(guide_page))
        .route("/packages", get(packages_page))
        .route("/plugins", get(plugins_page))
        .route("/simulator", get(simulator_page))
        .route("/verify", get(verify_page))
        .route("/infra", get(infra_page))
        .route("/offline", get(offline_page))
        .route("/pipeline", get(pipeline_page))
        .route("/roadmap", get(roadmap_page))
        .route("/portal", get(portal_page))
        .route("/docs", get(docs_hub_page))
        .route("/docs/sys-arch", get(sys_arch_index))
        .route("/docs/sys-arch/{*file}", get(sys_arch_file))
        .route("/docs/wiki", get(wiki_index))
        .route("/docs/wiki/{*file}", get(wiki_file))
        .route("/docs/articles", get(articles_index))
        .route("/docs/articles/{*file}", get(articles_file))
        .route("/htmx/docs/search", get(htmx_docs_search))
        .route("/healthz", get(healthz))
        // Legacy .html redirects
        .route("/index.html", get(|| async { Redirect::permanent("/") }))
        .route("/guide.html", get(|| async { Redirect::permanent("/guide") }))
        .route("/packages.html", get(|| async { Redirect::permanent("/packages") }))
        .route("/docs.html", get(|| async { Redirect::permanent("/docs") }))
        .route("/plugins.html", get(|| async { Redirect::permanent("/plugins") }))
        .route("/simulator.html", get(|| async { Redirect::permanent("/simulator") }))
        .route("/verify.html", get(|| async { Redirect::permanent("/verify") }))
        .route("/infra.html", get(|| async { Redirect::permanent("/infra") }))
        .route("/offline.html", get(|| async { Redirect::permanent("/offline") }))
        .route("/pipeline.html", get(|| async { Redirect::permanent("/pipeline") }))
        .route("/roadmap.html", get(|| async { Redirect::permanent("/roadmap") }))
        .route("/portal.html", get(|| async { Redirect::permanent("/portal") }))
}

async fn index_page() -> impl IntoResponse {
    HtmlTemplate(IndexTemplate {
        page_title: "SIAR — Survivable Identity & Autonomous Routing Platform",
        page_description: "Official SIAR Product Showcase & Universal Package Distribution System. Zero-infrastructure, multi-transport, pure-Rust decentralized mesh & delay-tolerant networking.",
    })
}

async fn guide_page() -> impl IntoResponse {
    HtmlTemplate(GuideTemplate {
        page_title: "User & Operator Manual — SIAR",
        page_description: "SIAR Complete User & Operations Manual: Step-by-step instructions for downloading, sovereign identity setup, QR/NFC pairing, encrypted backups, and anti-forensics panic data purge.",
    })
}

async fn packages_page() -> impl IntoResponse {
    HtmlTemplate(PackagesTemplate {
        page_title: "SIAR Package Distribution Center & Repository Mirror",
        page_description: "Official SIAR Universal Package Center. Download verified native packages for Debian, Fedora, Arch, Android, macOS, Windows, OpenWrt, and Docker.",
    })
}

async fn plugins_page() -> impl IntoResponse {
    HtmlTemplate(PluginsTemplate {
        page_title: "SIAR Plugin Marketplace & Extension Registry",
        page_description: "Discover sandboxed WASM plugins, custom transports, and protocol extensions for the SIAR mesh engine.",
    })
}

async fn simulator_page() -> impl IntoResponse {
    HtmlTemplate(SimulatorTemplate {
        page_title: "SIAR WASM Interactive Mesh Lab & Simulator",
        page_description: "Live interactive delay-tolerant networking and multi-transport mesh topology simulator running in WebAssembly.",
    })
}

async fn verify_page() -> impl IntoResponse {
    HtmlTemplate(VerifyTemplate {
        page_title: "SIAR Cryptographic Supply Chain Verifier",
        page_description: "Verify SLSA Level 3 provenance, Ed25519 signatures, and reproducible build hashes for SIAR releases.",
    })
}

async fn infra_page() -> impl IntoResponse {
    HtmlTemplate(InfraTemplate {
        page_title: "SIAR Global Edge CDN & Storage Topology",
        page_description: "Multi-tier sovereign storage topology across Cloudflare Edge, EU Hetzner, and cold archives.",
    })
}

async fn offline_page() -> impl IntoResponse {
    HtmlTemplate(OfflineTemplate {
        page_title: "SIAR Offline-First Mirroring & Emergency Portal",
        page_description: "Survivable offline archives, sneakernet bundles, and emergency solar-repeater distribution.",
    })
}

async fn pipeline_page() -> impl IntoResponse {
    HtmlTemplate(PipelineTemplate {
        page_title: "SIAR CI/CD Release Pipeline & Automation",
        page_description: "Automated cross-platform musl/Android/WASM build matrix and supply chain attestation pipeline.",
    })
}

async fn roadmap_page() -> impl IntoResponse {
    HtmlTemplate(RoadmapTemplate {
        page_title: "SIAR Requirements & Implementation Roadmap",
        page_description: "Milestone tracking for SIAR core protocol, OpenMLS ratchet, multi-transport routing, and native clients.",
    })
}

async fn portal_page() -> impl IntoResponse {
    HtmlTemplate(PortalTemplate {
        page_title: "SIAR Emergency Local Wi-Fi Captive Portal",
        page_description: "Local emergency captive portal broadcasted by SIAR solar repeaters and emergency nodes.",
    })
}

async fn docs_hub_page() -> impl IntoResponse {
    let sys_arch_count = count_collection("sys-arch");
    let wiki_count = count_collection("wiki");
    let articles_count = count_collection("articles");
    HtmlTemplate(DocsHubTemplate {
        page_title: "SIAR Developer Portal & Markdown Documentation Hub",
        page_description: "Browse and search all SIAR architecture specifications, technical wiki guides, and design documents.",
        sys_arch_count,
        wiki_count,
        articles_count,
        total_count: DOCS.len(),
        query: String::new(),
        results: search_docs("", 18),
    })
}

#[derive(Deserialize)]
struct SearchQuery {
    #[serde(default)]
    q: String,
}

async fn htmx_docs_search(Query(params): Query<SearchQuery>) -> impl IntoResponse {
    let results = search_docs(&params.q, 24);
    HtmlTemplate(DocSearchResultsPartial {
        query: params.q,
        results,
    })
}

async fn sys_arch_index(headers: HeaderMap) -> Response {
    render_doc_collection("sys-arch", "System Architecture", "", headers).await
}

async fn sys_arch_file(Path(file): Path<String>, headers: HeaderMap) -> Response {
    render_doc_collection("sys-arch", "System Architecture", &file, headers).await
}

async fn wiki_index(headers: HeaderMap) -> Response {
    render_doc_collection("wiki", "Technical Wiki", "", headers).await
}

async fn wiki_file(Path(file): Path<String>, headers: HeaderMap) -> Response {
    render_doc_collection("wiki", "Technical Wiki", &file, headers).await
}

async fn articles_index(headers: HeaderMap) -> Response {
    render_doc_collection("articles", "Design Docs & Articles", "", headers).await
}

async fn articles_file(Path(file): Path<String>, headers: HeaderMap) -> Response {
    render_doc_collection("articles", "Design Docs & Articles", &file, headers).await
}

async fn render_doc_collection(
    collection: &'static str,
    collection_label: &'static str,
    file: &str,
    headers: HeaderMap,
) -> Response {
    let Some((idx, sidebar_docs)) = find_in_collection(collection, file) else {
        return (StatusCode::NOT_FOUND, format!("Document not found: {file}")).into_response();
    };

    let doc = sidebar_docs[idx];
    let prev_doc = if idx > 0 { Some(sidebar_docs[idx - 1]) } else { None };
    let next_doc = if idx + 1 < sidebar_docs.len() {
        Some(sidebar_docs[idx + 1])
    } else {
        None
    };

    let md_raw = match crate::load_markdown_file(doc.rel_path).await {
        Ok(content) => content,
        Err((status, msg)) => return (status, msg).into_response(),
    };

    let rendered_html = render_markdown(&md_raw);

    let hx_target = headers
        .get("hx-target")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if hx_target == "doc-article-container" {
        return HtmlTemplate(DocArticlePartial {
            doc,
            rendered_html,
            prev_doc,
            next_doc,
        })
        .into_response();
    }

    HtmlTemplate(DocViewTemplate {
        page_title: format!("{} — SIAR Docs", doc.title),
        page_description: doc.summary.to_string(),
        active_collection: collection,
        collection_label,
        sidebar_docs,
        doc,
        rendered_html,
        prev_doc,
        next_doc,
    })
    .into_response()
}

async fn healthz() -> impl IntoResponse {
    Json(json!({
        "status": "HEALTHY",
        "engine": "axum-askama-htmx",
        "runtime": if cfg!(target_arch = "wasm32") { "cloudflare-workers-wasm" } else { "native-tokio" },
        "markdown_docs_indexed": DOCS.len(),
        "privacy": "IP_ANONYMIZED_STRICT"
    }))
}
