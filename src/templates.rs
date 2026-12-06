use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

use crate::docs::DocEntry;

pub struct HtmlTemplate<T>(pub T);

impl<T: Template> IntoResponse for HtmlTemplate<T> {
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Template rendering error: {err}"),
            )
                .into_response(),
        }
    }
}

#[derive(Template)]
#[template(path = "pages/index.html")]
pub struct IndexTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/guide.html")]
pub struct GuideTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/packages.html")]
pub struct PackagesTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/plugins.html")]
pub struct PluginsTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/simulator.html")]
pub struct SimulatorTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/verify.html")]
pub struct VerifyTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/infra.html")]
pub struct InfraTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/offline.html")]
pub struct OfflineTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/pipeline.html")]
pub struct PipelineTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/roadmap.html")]
pub struct RoadmapTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/portal.html")]
pub struct PortalTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
}

#[derive(Template)]
#[template(path = "pages/docs_hub.html")]
pub struct DocsHubTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
    pub sys_arch_count: usize,
    pub wiki_count: usize,
    pub articles_count: usize,
    pub total_count: usize,
    pub query: String,
    pub results: Vec<&'static DocEntry>,
}

#[derive(Template)]
#[template(path = "partials/doc_search_results.html")]
pub struct DocSearchResultsPartial {
    pub query: String,
    pub results: Vec<&'static DocEntry>,
}

#[derive(Template)]
#[template(path = "pages/doc_view.html")]
pub struct DocViewTemplate {
    pub page_title: String,
    pub page_description: String,
    pub active_collection: &'static str,
    pub collection_label: &'static str,
    pub sidebar_docs: Vec<&'static DocEntry>,
    pub doc: &'static DocEntry,
    pub rendered_html: String,
    pub prev_doc: Option<&'static DocEntry>,
    pub next_doc: Option<&'static DocEntry>,
}

#[derive(Template)]
#[template(path = "partials/doc_article.html")]
pub struct DocArticlePartial {
    pub doc: &'static DocEntry,
    pub rendered_html: String,
    pub prev_doc: Option<&'static DocEntry>,
    pub next_doc: Option<&'static DocEntry>,
}
