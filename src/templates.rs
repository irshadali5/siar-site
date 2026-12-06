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

pub struct PageCard {
    pub kicker: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub code: &'static str,
    pub badge: &'static str,
    pub badge_class: &'static str,
    pub cta_href: &'static str,
    pub cta_label: &'static str,
    pub cta_class: &'static str,
}

impl PageCard {
    pub const fn new(kicker: &'static str, title: &'static str, text: &'static str) -> Self {
        Self {
            kicker,
            title,
            text,
            code: "",
            badge: "",
            badge_class: "",
            cta_href: "",
            cta_label: "",
            cta_class: "btn-secondary",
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
#[template(path = "pages/section_page.html")]
pub struct SectionPageTemplate {
    pub page_title: &'static str,
    pub page_description: &'static str,
    pub narrow: bool,
    pub kicker: &'static str,
    pub heading: &'static str,
    pub heading_accent: &'static str,
    pub subtitle: &'static str,
    pub columns: u8,
    pub cards: Vec<PageCard>,
    pub footer_href: &'static str,
    pub footer_label: &'static str,
}

#[derive(Template)]
#[template(path = "pages/packages.html")]
pub struct PackagesTemplate {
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
