use pulldown_cmark::{html, Options, Parser};

include!(concat!(env!("OUT_DIR"), "/doc_index.rs"));

/// Render Markdown text to HTML using pulldown-cmark with GFM tables,
/// footnotes, strikethrough, tasklists, and heading attributes enabled.
pub fn render_markdown(md: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = Parser::new_ext(md, options);
    let mut html_output = String::with_capacity(md.len() + md.len() / 2);
    html::push_html(&mut html_output, parser);
    html_output
}

/// Return all docs belonging to a logical UI collection:
/// - "sys-arch" -> collection == "sys-arch"
/// - "wiki" -> collection == "wiki"
/// - "articles" -> collection == "docs" || collection == "root"
pub fn collection_docs(collection: &str) -> Vec<&'static DocEntry> {
    DOCS.iter()
        .filter(|d| match collection {
            "articles" => d.collection == "docs" || d.collection == "root",
            other => d.collection == other,
        })
        .collect()
}

/// Find a document within a collection by filename or relative suffix,
/// returning its index in the collection slice and the entry itself.
pub fn find_in_collection(collection: &str, file: &str) -> Option<(usize, Vec<&'static DocEntry>)> {
    let list = collection_docs(collection);
    if list.is_empty() {
        return None;
    }

    let cleaned = file.trim_start_matches('/');
    if cleaned.is_empty() {
        // Default landing doc per collection
        let idx = list
            .iter()
            .position(|d| d.filename.eq_ignore_ascii_case("Home.md") || d.filename.eq_ignore_ascii_case("plan.md"))
            .unwrap_or(0);
        return Some((idx, list));
    }

    let idx = list.iter().position(|d| {
        d.filename == cleaned
            || d.rel_path == cleaned
            || d.rel_path.strip_prefix("docs/") == Some(cleaned)
            || d.url_path.ends_with(&format!("/{cleaned}"))
    })?;

    Some((idx, list))
}

/// Case-insensitive substring search across title, filename, and summary.
pub fn search_docs(query: &str, limit: usize) -> Vec<&'static DocEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return DOCS.iter().take(limit).collect();
    }

    DOCS.iter()
        .filter(|d| {
            d.title.to_lowercase().contains(&q)
                || d.filename.to_lowercase().contains(&q)
                || d.summary.to_lowercase().contains(&q)
                || d.collection.to_lowercase().contains(&q)
        })
        .take(limit)
        .collect()
}

pub fn count_collection(collection: &str) -> usize {
    collection_docs(collection).len()
}
