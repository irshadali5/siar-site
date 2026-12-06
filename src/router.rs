use axum::{
    extract::{Path, Query},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::docs::{count_collection, find_in_collection, render_markdown, search_docs, DOCS};
use crate::templates::{
    DocArticlePartial, DocSearchResultsPartial, DocViewTemplate, DocsHubTemplate, HtmlTemplate,
    IndexTemplate, PackagesTemplate, PageCard, SectionPageTemplate, SimulatorTemplate,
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
        page_description: "Zero-infrastructure, multi-transport, pure-Rust decentralized mesh & delay-tolerant networking.",
    })
}

async fn guide_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "User & Operator Manual — SIAR",
        page_description: "Step-by-step instructions for sovereign identity setup, QR/NFC pairing, off-grid DTN messaging, and panic data purge.",
        narrow: false,
        kicker: "Operator & Field Manual",
        heading: "SIAR",
        heading_accent: "User & Operations Guide",
        subtitle: "Step-by-step instructions for sovereign identity setup, QR/NFC pairing, off-grid DTN messaging, and panic data purge.",
        columns: 2,
        cards: vec![
            PageCard {
                code: "siar-cli identity init --profile sovereign",
                ..PageCard::new("Step 01 • Bootstrap", "Install & Initialize Identity", "Generate an offline Ed25519 root keypair and OpenMLS device leaf without any phone number or cloud account.")
            },
            PageCard {
                cta_href: "/docs/wiki/15-Nearby-Discovery-and-Out-of-Band-Pairing.md",
                cta_label: "Read Pairing Spec",
                ..PageCard::new("Step 02 • Pair", "QR / NFC Out-of-Band Pairing", "Verify peer safety numbers face-to-face via animated QR codes or NFC tap for mutual authentication.")
            },
            PageCard {
                cta_href: "/docs/wiki/23-Off-Grid-Survival-and-Field-Operations-Guide.md",
                cta_label: "Field Operations Guide",
                ..PageCard::new("Step 03 • Off-Grid Mesh", "Enable Multi-Transport DTN", "Route encrypted bundles over BLE 5.4, Wi-Fi Direct, and LoRa 915MHz when internet backhaul is unavailable.")
            },
            PageCard {
                cta_href: "/docs/sys-arch/ui-ux-16-backup-restore-export-migration-architecture.md",
                cta_label: "Backup Architecture",
                ..PageCard::new("Step 04 • Anti-Forensics", "Encrypted Backup & Panic Purge", "Split recovery keys with Shamir Secret Sharing and configure duress PINs to zeroize SQLCipher state.")
            },
        ],
        footer_href: "",
        footer_label: "",
    })
}

async fn packages_page() -> impl IntoResponse {
    HtmlTemplate(PackagesTemplate {
        page_title: "SIAR Package Distribution Center",
        page_description: "Download verified native packages for Linux, Android, macOS, Windows, and OpenWrt.",
    })
}

async fn plugins_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "SIAR Plugin Marketplace & Extension Registry",
        page_description: "Discover sandboxed WASM plugins, custom transports, and protocol extensions for SIAR.",
        narrow: false,
        kicker: "Sandboxed WASM Extensions",
        heading: "SIAR",
        heading_accent: "Plugin Marketplace",
        subtitle: "Capability-gated WebAssembly plugins for custom transports, emergency telemetry, and protocol extensions.",
        columns: 3,
        cards: vec![
            PageCard {
                badge: "WASM32 • Radio",
                badge_class: "badge-teal",
                ..PageCard::new("Transport Plugin", "LoRa Meshtastic Bridge", "Bridges SIAR DTN bundles over 915MHz / 868MHz LoRa transceivers with adaptive duty-cycle scheduling.")
            },
            PageCard {
                badge: "WASM32 • Audio",
                badge_class: "badge-indigo",
                ..PageCard::new("Discovery Plugin", "Acoustic Ultrasonic Pair", "Near-field audio handshake for air-gapped device verification without camera or NFC hardware.")
            },
            PageCard {
                badge: "WASM32 • BlobIO",
                badge_class: "badge-emerald",
                ..PageCard::new("Storage Plugin", "IPFS / Sneakernet Exporter", "Packages encrypted DTN bundles into deterministic CAR archives for USB drive or SD-card ferrying.")
            },
        ],
        footer_href: "/docs/sys-arch/24-plugin-module-ecosystem-architecture.md",
        footer_label: "Read Plugin Architecture Spec",
    })
}

async fn simulator_page() -> impl IntoResponse {
    HtmlTemplate(SimulatorTemplate {
        page_title: "SIAR Interactive Mesh Lab",
        page_description: "Live interactive delay-tolerant networking and multi-transport mesh topology simulator.",
    })
}

async fn verify_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "SIAR Cryptographic Supply Chain Verifier",
        page_description: "Verify SLSA Level 3 provenance, Ed25519 signatures, and reproducible build hashes.",
        narrow: false,
        kicker: "Zero-Trust Supply Chain",
        heading: "Cryptographic",
        heading_accent: "Release Verifier",
        subtitle: "Every SIAR artifact is signed with Ed25519 and accompanied by SLSA Level 3 provenance attestations.",
        columns: 2,
        cards: vec![
            PageCard {
                code: "minisign -Vm siar-linux-x86_64.tar.zst -P RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3",
                ..PageCard::new("CLI Verification", "Verify Release Signature", "")
            },
            PageCard {
                cta_href: "/docs/sys-arch/03-cryptographic-supply-chain-signing-and-verification.md",
                cta_label: "Read Signing Spec",
                ..PageCard::new("Architecture", "SLSA Level 3 Provenance", "Inspect how SIAR builds deterministic musl binaries and verifies artifacts in the browser and CLI.")
            },
        ],
        footer_href: "",
        footer_label: "",
    })
}

async fn infra_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "SIAR Global Edge CDN & Storage Topology",
        page_description: "Multi-tier sovereign storage topology across Cloudflare Edge, EU Hetzner, and cold archives.",
        narrow: false,
        kicker: "Global Edge & Sovereign Mirrors",
        heading: "Edge",
        heading_accent: "Infrastructure Topology",
        subtitle: "Multi-tier distribution across Cloudflare Workers Free Edge, EU Hetzner sovereign mirrors, and cold archives.",
        columns: 3,
        cards: vec![
            PageCard::new("Tier 1 • Edge", "Cloudflare Workers + Assets", "Axum + Askama WASM worker serving dynamic routes and markdown docs with zero-egress static caching."),
            PageCard::new("Tier 2 • Sovereign EU", "Hetzner MinIO Mirror", "Automatic circuit-breaker failover and GDPR-compliant European release distribution."),
            PageCard::new("Tier 3 • Cold Archive", "Immutable Object Archive", "Long-term verifiable storage for historical releases, test vectors, and reproducible build manifests."),
        ],
        footer_href: "",
        footer_label: "",
    })
}

async fn offline_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "SIAR Offline-First Mirroring & Emergency Portal",
        page_description: "Survivable offline archives, sneakernet bundles, and emergency solar-repeater distribution.",
        narrow: false,
        kicker: "Survivable Offline Distribution",
        heading: "Offline Mirroring &",
        heading_accent: "Emergency Portal",
        subtitle: "Deploy self-contained SIAR mirrors on solar Raspberry Pi repeaters and local Wi-Fi captive portals.",
        columns: 2,
        cards: vec![
            PageCard {
                cta_href: "/portal",
                cta_label: "Open Captive Portal View",
                cta_class: "btn-primary",
                ..PageCard::new("Sneakernet Bundle", "Air-Gapped Mirror Kit", "Contains static binaries, F-Droid APK repo, and full markdown documentation for offline communities.")
            },
            PageCard {
                cta_href: "/docs/sys-arch/08-offline-first-mirroring-survivable-archives-and-emergency-portal.md",
                cta_label: "Read Offline Spec",
                ..PageCard::new("Specification", "Emergency Portal Architecture", "Learn how local solar repeaters broadcast SIAR installers over ad-hoc Wi-Fi.")
            },
        ],
        footer_href: "",
        footer_label: "",
    })
}

async fn pipeline_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "SIAR CI/CD Release Pipeline & Automation",
        page_description: "Automated cross-platform musl/Android/WASM build matrix and supply chain attestation pipeline.",
        narrow: false,
        kicker: "Automated Release Matrix",
        heading: "CI/CD",
        heading_accent: "Release Pipeline",
        subtitle: "Cross-compiling static musl, Android NDK, and Cloudflare WASM targets with automated attestation.",
        columns: 3,
        cards: vec![
            PageCard::new("Stage 01", "Test & Fuzzing Gate", "Protocol fuzzing, OpenMLS vector verification, and deterministic cargo test suites."),
            PageCard::new("Stage 02", "Cross-Target Build", "Reproducible builds for x86_64-musl, aarch64-android, and wasm32-unknown-unknown."),
            PageCard::new("Stage 03", "Edge Deploy & Sign", "Automated Cloudflare Workers deployment via Wrangler and Ed25519 manifest signing."),
        ],
        footer_href: "",
        footer_label: "",
    })
}

async fn roadmap_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "SIAR Requirements & Implementation Roadmap",
        page_description: "Milestone tracking for SIAR core protocol, OpenMLS ratchet, and multi-transport routing.",
        narrow: false,
        kicker: "Implementation Milestones",
        heading: "SIAR",
        heading_accent: "Engineering Roadmap",
        subtitle: "Phased rollout of the pure-Rust mesh core, mobile/desktop clients, and global edge distribution.",
        columns: 2,
        cards: vec![
            PageCard::new("Phase 1 • Complete", "Identity, OpenMLS & Event Log", "Ed25519 multi-device identity, RFC 9420 group ratcheting, and crash-safe SQLCipher outbox."),
            PageCard::new("Phase 2 • Active", "Multi-Transport & DTN Routing", "Autonomous switching across QUIC, BLE 5.4, Wi-Fi Direct, and LoRa store-carry-forward bundles."),
            PageCard::new("Phase 3 • Upcoming", "Native Clients & Hardware DSP", "Dioxus desktop shell, Jetpack Compose Android client, and Rust-first real-time audio/video DSP."),
            PageCard::new("Phase 4 • Planned", "WASM Plugin Ecosystem", "Capability-sandboxed third-party protocol extensions and field-ready solar repeater kits."),
        ],
        footer_href: "",
        footer_label: "",
    })
}

async fn portal_page() -> impl IntoResponse {
    HtmlTemplate(SectionPageTemplate {
        page_title: "SIAR Emergency Local Wi-Fi Captive Portal",
        page_description: "Local emergency captive portal broadcasted by SIAR solar repeaters and emergency nodes.",
        narrow: true,
        kicker: "Local Solar Repeater Node",
        heading: "Emergency",
        heading_accent: "Mesh Access Portal",
        subtitle: "Connected to local repeater node. Install the SIAR Android APK or POSIX binary directly without internet access.",
        columns: 2,
        cards: vec![
            PageCard {
                cta_href: "/packages",
                cta_label: "Get Package",
                cta_class: "btn-primary",
                ..PageCard::new("Android Direct", "Install SIAR APK", "Universal arm64/armv7 package verified with local Ed25519 manifest.")
            },
            PageCard {
                cta_href: "/docs/wiki/23-Off-Grid-Survival-and-Field-Operations-Guide.md",
                cta_label: "Read Guide",
                ..PageCard::new("Field Guide", "Off-Grid Operations", "Quick-reference guide for LoRa pairing and emergency SOS beacon routing.")
            },
        ],
        footer_href: "",
        footer_label: "",
    })
}

async fn docs_hub_page() -> impl IntoResponse {
    HtmlTemplate(DocsHubTemplate {
        page_title: "SIAR Developer Portal & Markdown Documentation Hub",
        page_description: "Browse and search all SIAR architecture specifications, technical wiki guides, and design documents.",
        sys_arch_count: count_collection("sys-arch"),
        wiki_count: count_collection("wiki"),
        articles_count: count_collection("articles"),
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
    let hx_target = headers.get("hx-target").and_then(|v| v.to_str().ok()).unwrap_or("");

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
