use std::collections::HashMap;

use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag, TagEnd};

include!(concat!(env!("OUT_DIR"), "/doc_index.rs"));

/// Render Markdown text to HTML using pulldown-cmark with GFM tables,
/// footnotes, strikethrough, tasklists, heading IDs, and edge link rewriting.
pub fn render_markdown(md: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = Parser::new_ext(md, options);
    let mut events: Vec<Event<'_>> = Vec::new();
    let mut heading_buf: Vec<Event<'_>> = Vec::new();
    let mut in_heading = false;
    let mut slug_counts: HashMap<String, usize> = HashMap::new();

    for event in parser {
        let event = match event {
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let rewritten = rewrite_doc_link(&dest_url);
                Event::Start(Tag::Link {
                    link_type,
                    dest_url: CowStr::from(rewritten),
                    title,
                    id,
                })
            }
            other => other,
        };

        match event {
            Event::Start(Tag::Heading { .. }) => {
                in_heading = true;
                heading_buf.clear();
                heading_buf.push(event);
            }
            Event::End(TagEnd::Heading(_)) if in_heading => {
                in_heading = false;
                let mut heading_text = String::new();
                for ev in &heading_buf {
                    match ev {
                        Event::Text(t) | Event::Code(t) => heading_text.push_str(t),
                        _ => {}
                    }
                }
                let base_slug = slugify_heading(&heading_text);
                let count = slug_counts.entry(base_slug.clone()).or_insert(0);
                let final_slug = if *count == 0 {
                    base_slug
                } else {
                    format!("{base_slug}-{}", *count)
                };
                *count += 1;

                if let Some(Event::Start(Tag::Heading { id, .. })) = heading_buf.first_mut() {
                    if id.is_none() && !final_slug.is_empty() {
                        *id = Some(CowStr::from(final_slug));
                    }
                }
                events.append(&mut heading_buf);
                events.push(event);
            }
            other => {
                if in_heading {
                    heading_buf.push(other);
                } else {
                    events.push(other);
                }
            }
        }
    }

    let mut html_output = String::with_capacity(md.len() + md.len() / 2);
    html::push_html(&mut html_output, events.into_iter());
    html_output
}

fn slugify_heading(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == ' ' || ch == '-' {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

fn rewrite_doc_link(dest: &str) -> String {
    if dest.starts_with("http://")
        || dest.starts_with("https://")
        || dest.starts_with('#')
        || dest.starts_with('/')
        || dest.starts_with("mailto:")
    {
        return dest.to_string();
    }

    let cleaned = dest
        .strip_prefix("file:///home/irshad/Projects/siar/")
        .unwrap_or(dest);
    let (path_part, anchor) = match cleaned.find('#') {
        Some(i) => (&cleaned[..i], &cleaned[i..]),
        None => (cleaned, ""),
    };
    let trimmed = path_part.trim_start_matches("../").trim_start_matches("./");

    if trimmed.ends_with(".md") {
        if let Some(entry) = DOCS.iter().find(|d| {
            d.rel_path == trimmed
                || d.filename == trimmed
                || d.rel_path.strip_prefix("docs/") == Some(trimmed)
        }) {
            return format!("{}{}", entry.url_path, anchor);
        }
    }

    if trimmed.starts_with("crates/")
        || trimmed.starts_with("apps/")
        || trimmed.starts_with("fuzz")
        || trimmed.starts_with("ui-ux/")
    {
        return format!("https://github.com/irshadlab/siar/tree/main/{trimmed}{anchor}");
    }

    dest.to_string()
}

/// Return all docs belonging to a logical UI collection:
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
