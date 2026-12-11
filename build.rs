use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct DocItem {
    collection: String,
    filename: String,
    rel_path: String,
    url_path: String,
    title: String,
    summary: String,
}

fn main() {
    println!("cargo:rerun-if-changed=wiki");
    println!("cargo:rerun-if-changed=docs");
    println!("cargo:rerun-if-changed=SIAR_SYSTEM_ARCHITECTURE_DESIGN_RATIONALE.md");
    println!("cargo:rerun-if-changed=SIAR_SYSTEM_CAPABILITIES_AND_COMPARISON.md");
    println!("cargo:rerun-if-changed=spec-order.md");

    let mut items = Vec::new();

    collect_dir(Path::new("wiki"), "wiki", "/docs/wiki", &mut items, false);
    collect_dir(Path::new("docs"), "docs", "/docs/articles", &mut items, true);

    for root_md in [
        "SIAR_SYSTEM_ARCHITECTURE_DESIGN_RATIONALE.md",
        "SIAR_SYSTEM_CAPABILITIES_AND_COMPARISON.md",
        "spec-order.md",
    ] {
        let p = Path::new(root_md);
        if p.is_file() {
            if let Some(item) = build_item(p, "root", root_md, &format!("/docs/articles/{root_md}")) {
                items.push(item);
            }
        }
    }

    fn doc_rank(filename: &str) -> u8 {
        if filename.eq_ignore_ascii_case("Home.md")
            || filename.eq_ignore_ascii_case("plan.md")
            || filename.eq_ignore_ascii_case("README.md")
        {
            0
        } else if filename.eq_ignore_ascii_case("SUMMARY.md") || filename.starts_with('_') {
            2
        } else {
            1
        }
    }

    items.sort_by(|a, b| {
        a.collection
            .cmp(&b.collection)
            .then_with(|| doc_rank(&a.filename).cmp(&doc_rank(&b.filename)))
            .then_with(|| natural_cmp(&a.filename, &b.filename))
    });

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest = Path::new(&out_dir).join("doc_index.rs");
    let mut f = fs::File::create(&dest).expect("Failed to create doc_index.rs");

    writeln!(f, "pub struct DocEntry {{").unwrap();
    writeln!(f, "    pub collection: &'static str,").unwrap();
    writeln!(f, "    pub filename: &'static str,").unwrap();
    writeln!(f, "    pub rel_path: &'static str,").unwrap();
    writeln!(f, "    pub url_path: &'static str,").unwrap();
    writeln!(f, "    pub title: &'static str,").unwrap();
    writeln!(f, "    pub summary: &'static str,").unwrap();
    writeln!(f, "}}").unwrap();
    writeln!(f).unwrap();
    writeln!(f, "pub static DOCS: &[DocEntry] = &[").unwrap();
    for item in &items {
        writeln!(
            f,
            "    DocEntry {{ collection: {:?}, filename: {:?}, rel_path: {:?}, url_path: {:?}, title: {:?}, summary: {:?} }},",
            item.collection, item.filename, item.rel_path, item.url_path, item.title, item.summary
        )
        .unwrap();
    }
    writeln!(f, "];").unwrap();
}

fn collect_dir(dir: &Path, collection: &str, url_prefix: &str, out: &mut Vec<DocItem>, recursive: bool) {
    if !dir.is_dir() {
        return;
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();

    for path in entries {
        if path.is_dir() {
            if recursive && path.file_name().and_then(|n| n.to_str()) != Some("book") {
                collect_dir(&path, collection, url_prefix, out, true);
            }
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let rel_path = path.to_string_lossy().replace('\\', "/");
        let sub_rel = if collection == "docs" {
            rel_path.strip_prefix("docs/").unwrap_or(&rel_path).to_string()
        } else {
            path.file_name().unwrap().to_string_lossy().to_string()
        };
        let url_path = format!("{url_prefix}/{sub_rel}");
        if let Some(item) = build_item(&path, collection, &rel_path, &url_path) {
            out.push(item);
        }
    }
}

fn build_item(path: &Path, collection: &str, rel_path: &str, url_path: &str) -> Option<DocItem> {
    let content = fs::read_to_string(path).ok()?;
    let filename = path.file_name()?.to_string_lossy().to_string();

    let mut title = String::new();
    let mut summary = String::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if title.is_empty() && trimmed.starts_with('#') {
            title = trimmed.trim_start_matches('#').trim().to_string();
            continue;
        }
        if summary.is_empty()
            && !trimmed.starts_with('#')
            && !trimmed.starts_with("```")
            && !trimmed.starts_with("---")
            && !trimmed.starts_with('|')
            && !trimmed.starts_with('>')
        {
            let clean = trimmed.replace(['*', '`'], "");
            summary = clean.chars().take(160).collect();
            if clean.chars().count() > 160 {
                summary.push_str("...");
            }
        }
        if !title.is_empty() && !summary.is_empty() {
            break;
        }
    }

    if title.is_empty() {
        title = filename.trim_end_matches(".md").replace(['-', '_'], " ");
    }

    Some(DocItem {
        collection: collection.to_string(),
        filename,
        rel_path: rel_path.to_string(),
        url_path: url_path.to_string(),
        title,
        summary,
    })
}

fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let a_num: Option<u32> = a.split('-').next().and_then(|s| s.parse().ok());
    let b_num: Option<u32> = b.split('-').next().and_then(|s| s.parse().ok());
    match (a_num, b_num) {
        (Some(x), Some(y)) => x.cmp(&y).then_with(|| a.cmp(b)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.cmp(b),
    }
}
