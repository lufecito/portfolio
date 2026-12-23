//! Integration tests for the static site generator and the generated public site.
//!
//! The tests interact with the generator only through its command line interface
//! and inspect the generated files as a visitor or crawler would.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

const BIN: &str = env!("CARGO_BIN_EXE_site");
const USAGE: &str = "Usage: site [--help] [--root <DIR>] [--output <DIR>]";
const HELP: &str = "Usage: site [--help] [--root <DIR>] [--output <DIR>]\n\nBuilds the portfolio site from <root> into <root>/dist (or --output).\n";
const GITHUB: &str = "https://github.com/lufecito";
const LINKEDIN: &str = "https://www.linkedin.com/in/luis-felipe-fontecilla-pizarro-3aa47830a/";
const OPTIMA: &str = "https://optimatech.cl/";
const WHATSAPP: &str = "https://wa.me/56958824271";
const OPTIMA_EMAIL: &str = "lfontecilla@optimatech.cl";
const AVATAR: &str = "images/luis-fontecilla.webp";
const CANONICAL: &str = "https://luisfontecilla.cl/";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

fn dist_file(relative: &str) -> String {
    read(&repo_root().join("dist").join(relative))
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "portfolio-site-test-{}-{label}-{sequence}",
            std::process::id()
        ));
        if path.exists() {
            fs::remove_dir_all(&path).expect("remove stale test directory");
        }
        fs::create_dir_all(&path).expect("create test directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_site(args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .output()
        .expect("the site binary should be executable")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout should be UTF-8")
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr should be UTF-8")
}

fn collect_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, current: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        let mut entries: Vec<_> = fs::read_dir(current)
            .unwrap_or_else(|error| panic!("cannot list {}: {error}", current.display()))
            .map(|entry| entry.expect("readable directory entry"))
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let file_type = entry.file_type().expect("readable file type");
            if file_type.is_dir() {
                walk(root, &path, files);
            } else if file_type.is_file() {
                let relative = path
                    .strip_prefix(root)
                    .expect("path inside root")
                    .to_string_lossy()
                    .replace('\\', "/");
                files.insert(relative, fs::read(&path).expect("readable file"));
            } else {
                panic!("unexpected non-regular file in output: {}", path.display());
            }
        }
    }

    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create fixture directory");
    let mut entries: Vec<_> = fs::read_dir(source)
        .unwrap_or_else(|error| panic!("cannot list {}: {error}", source.display()))
        .map(|entry| entry.expect("readable directory entry"))
        .collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let target = destination.join(entry.file_name());
        if entry.file_type().expect("readable file type").is_dir() {
            copy_tree(&path, &target);
        } else {
            fs::copy(&path, &target).expect("copy fixture file");
        }
    }
}

fn copy_fixture_root(destination: &Path) {
    let root = repo_root();
    copy_tree(&root.join("content"), &destination.join("content"));
    copy_tree(&root.join("templates"), &destination.join("templates"));
    copy_tree(&root.join("public"), &destination.join("public"));
}

/// Approximates the text a visitor reads: drops tags and keeps word boundaries
/// where block-level elements separate content. Inline tags stay glued so that
/// `Fontecilla<span>.</span>` still reads as `Fontecilla.`.
fn visible_text(html: &str) -> String {
    const BLOCK_TAGS: &[&str] = &[
        "p",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "li",
        "ul",
        "ol",
        "div",
        "section",
        "header",
        "footer",
        "main",
        "nav",
        "title",
        "br",
        "article",
        "figure",
        "figcaption",
    ];
    let mut text = String::new();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        text.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(end) = after.find('>') else {
            break;
        };
        let name = after[..end]
            .trim_start_matches('/')
            .split(|character: char| character.is_whitespace() || character == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if BLOCK_TAGS.contains(&name.as_str()) {
            text.push(' ');
        }
        rest = &after[end + 1..];
    }
    text.push_str(rest);
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn heading_levels(html: &str) -> Vec<(u8, String)> {
    let bytes = html.as_bytes();
    let mut headings = Vec::new();
    let mut index = 0;
    while let Some(offset) = html[index..].find("<h") {
        let start = index + offset;
        let level_byte = bytes.get(start + 2).copied().unwrap_or(b' ');
        let after_level = bytes.get(start + 3).copied().unwrap_or(b' ');
        if !(b'1'..=b'6').contains(&level_byte) || !(after_level == b' ' || after_level == b'>') {
            index = start + 2;
            continue;
        }
        let level = level_byte - b'0';
        let open_end = start + html[start..].find('>').expect("closed heading tag");
        let close_marker = format!("</h{level}>");
        let close_start = open_end
            + html[open_end..]
                .find(&close_marker)
                .expect("closed heading element");
        let inner = &html[open_end + 1..close_start];
        headings.push((level, visible_text(inner)));
        index = close_start + close_marker.len();
    }
    headings
}

fn attributes_of(html: &str, selector: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut index = 0;
    while let Some(offset) = html[index..].find(selector) {
        let start = index + offset + selector.len();
        let end = start
            + html[start..]
                .find('>')
                .unwrap_or_else(|| panic!("unterminated tag with attribute {selector}"));
        found.push(html[start..end].to_string());
        index = end;
    }
    found
}

fn attribute_value(fragment: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = fragment.find(&needle)? + needle.len();
    let end = start + fragment[start..].find('"')?;
    Some(fragment[start..end].to_string())
}

fn css_rule_body(css: &str, selector: &str) -> String {
    let selector_start = css
        .find(selector)
        .unwrap_or_else(|| panic!("missing CSS rule: {selector}"));
    let open = selector_start
        + css[selector_start..]
            .find('{')
            .unwrap_or_else(|| panic!("unclosed CSS rule: {selector}"));
    let close = open
        + css[open..]
            .find('}')
            .unwrap_or_else(|| panic!("unclosed CSS rule: {selector}"));
    css[open + 1..close].to_string()
}

#[derive(Clone, Copy, Debug)]
struct SvgBounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl SvgBounds {
    fn new(x: f64, y: f64) -> Self {
        Self {
            min_x: x,
            min_y: y,
            max_x: x,
            max_y: y,
        }
    }

    fn include(&mut self, x: f64, y: f64) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn union(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    fn expand(self, amount: f64) -> Self {
        Self {
            min_x: self.min_x - amount,
            min_y: self.min_y - amount,
            max_x: self.max_x + amount,
            max_y: self.max_y + amount,
        }
    }

    fn width(self) -> f64 {
        self.max_x - self.min_x
    }

    fn height(self) -> f64 {
        self.max_y - self.min_y
    }
}

enum SvgPathToken {
    Command(char),
    Number(f64),
}

fn svg_path_tokens(path: &str) -> Vec<SvgPathToken> {
    let bytes = path.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_whitespace() || byte == b',' {
            index += 1;
            continue;
        }
        if byte.is_ascii_alphabetic() {
            tokens.push(SvgPathToken::Command(byte as char));
            index += 1;
            continue;
        }
        let start = index;
        if byte == b'-' || byte == b'+' {
            index += 1;
        }
        let mut decimal = false;
        while index < bytes.len() {
            let current = bytes[index];
            if current.is_ascii_digit() {
                index += 1;
            } else if current == b'.' && !decimal {
                decimal = true;
                index += 1;
            } else {
                break;
            }
        }
        let raw = &path[start..index];
        let normalized = if raw.starts_with('.') {
            format!("0{raw}")
        } else if raw.starts_with("-.") {
            format!("-0{}", &raw[1..])
        } else {
            raw.to_string()
        };
        let value = normalized
            .parse::<f64>()
            .unwrap_or_else(|error| panic!("invalid SVG coordinate {raw:?}: {error}"));
        tokens.push(SvgPathToken::Number(value));
    }
    tokens
}

/// Returns the control-point bounds of an absolute or relative path made of
/// M, L, H, V, C and Z commands. Bezier control points bound the rendered curve.
fn svg_path_bounds(path: &str) -> SvgBounds {
    fn take_number(tokens: &[SvgPathToken], index: &mut usize) -> f64 {
        match tokens.get(*index) {
            Some(SvgPathToken::Number(value)) => {
                *index += 1;
                *value
            }
            _ => panic!("expected numeric SVG coordinate at token {}", *index),
        }
    }

    let tokens = svg_path_tokens(path);
    let mut index = 0;
    let mut command = None;
    let mut current = (0.0, 0.0);
    let mut subpath_start = (0.0, 0.0);
    let mut bounds: Option<SvgBounds> = None;
    let mut include = |x: f64, y: f64| match bounds.as_mut() {
        Some(existing) => existing.include(x, y),
        None => bounds = Some(SvgBounds::new(x, y)),
    };

    while index < tokens.len() {
        if let SvgPathToken::Command(next) = tokens[index] {
            command = Some(next);
            index += 1;
            if next == 'Z' || next == 'z' {
                current = subpath_start;
                continue;
            }
        }
        let active = command.expect("SVG path starts with a command");
        match active {
            'M' | 'm' => {
                let x = take_number(&tokens, &mut index);
                let y = take_number(&tokens, &mut index);
                current = if active == 'm' {
                    (current.0 + x, current.1 + y)
                } else {
                    (x, y)
                };
                subpath_start = current;
                include(current.0, current.1);
                command = Some(if active == 'm' { 'l' } else { 'L' });
            }
            'L' | 'l' => {
                let x = take_number(&tokens, &mut index);
                let y = take_number(&tokens, &mut index);
                current = if active == 'l' {
                    (current.0 + x, current.1 + y)
                } else {
                    (x, y)
                };
                include(current.0, current.1);
            }
            'H' | 'h' => {
                let x = take_number(&tokens, &mut index);
                current.0 = if active == 'h' { current.0 + x } else { x };
                include(current.0, current.1);
            }
            'V' | 'v' => {
                let y = take_number(&tokens, &mut index);
                current.1 = if active == 'v' { current.1 + y } else { y };
                include(current.0, current.1);
            }
            'C' | 'c' => {
                for pair in 0..3 {
                    let x = take_number(&tokens, &mut index);
                    let y = take_number(&tokens, &mut index);
                    let point = if active == 'c' {
                        (current.0 + x, current.1 + y)
                    } else {
                        (x, y)
                    };
                    include(point.0, point.1);
                    if pair == 2 {
                        current = point;
                    }
                }
            }
            other => panic!("unsupported SVG path command: {other}"),
        }
    }
    bounds.expect("SVG path has geometry")
}

fn ids_in(html: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let mut index = 0;
    while let Some(offset) = html[index..].find(" id=\"") {
        let start = index + offset + 5;
        let end = start + html[start..].find('"').expect("closed id attribute");
        ids.insert(html[start..end].to_string());
        index = end;
    }
    ids
}

fn words(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_lowercase())
        .collect()
}

/// Returns the markup of the single top-level `<section id="...">` block.
fn section_html(html: &str, id: &str) -> String {
    let marker = format!("<section id=\"{id}\"");
    let start = html
        .find(&marker)
        .unwrap_or_else(|| panic!("missing section #{id}"));
    let rest = &html[start..];
    let end = rest[marker.len()..]
        .find("</section>")
        .map(|offset| marker.len() + offset + "</section>".len())
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

/// Returns `(summary_text, body_text)` for every `<details>` block in `html`.
fn details_blocks(html: &str) -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<details") {
        let after = &rest[start..];
        let open_end = after.find('>').expect("details open tag");
        let close = after.find("</details>").expect("closed details");
        let inner = &after[open_end + 1..close];
        let summary_start = inner.find("<summary").expect("summary open tag");
        let summary_open_end =
            summary_start + inner[summary_start..].find('>').expect("summary tag end");
        let summary_close = inner.find("</summary>").expect("summary close tag");
        let summary = visible_text(&inner[summary_open_end + 1..summary_close]);
        let body = visible_text(&inner[summary_close + "</summary>".len()..]);
        blocks.push((summary, body));
        rest = &after[close + "</details>".len()..];
    }
    blocks
}

/// Returns the `<article id="...">...</article>` blocks inside `html`, in order.
fn service_articles(html: &str) -> Vec<String> {
    let mut articles = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<article id=\"") {
        let after = &rest[start..];
        let close = after.find("</article>").expect("closed article");
        articles.push(after[..close + "</article>".len()].to_string());
        rest = &after[close + "</article>".len()..];
    }
    articles
}

/// Returns each complete `<a ...>...</a>` element markup in `html`.
fn anchor_elements(html: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<a ") {
        let after = &rest[start..];
        let close = after.find("</a>").expect("closed anchor");
        anchors.push(after[..close + "</a>".len()].to_string());
        rest = &after[close + "</a>".len()..];
    }
    anchors
}

/// Returns each complete `<summary>...</summary>` element markup in `html`.
fn summary_blocks(html: &str) -> Vec<String> {
    let mut summaries = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<summary") {
        let after = &rest[start..];
        let close = after.find("</summary>").expect("closed summary");
        summaries.push(after[..close + "</summary>".len()].to_string());
        rest = &after[close + "</summary>".len()..];
    }
    summaries
}

// ---------------------------------------------------------------------------
// Public output: structure, metadata and assets
// ---------------------------------------------------------------------------

#[test]
fn dist_contains_only_the_expected_public_files() {
    let root = repo_root();
    let dist = root.join("dist");
    let files: BTreeSet<String> = collect_tree(&dist).into_keys().collect();
    let expected: BTreeSet<String> = [
        "index.html",
        "robots.txt",
        "sitemap.xml",
        "css/site.css",
        "icons/favicon.svg",
        "images/hero-network.svg",
        "images/luis-fontecilla.webp",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(
        files, expected,
        "dist/ must contain exactly the public site"
    );

    for relative in &expected {
        let bytes = fs::read(dist.join(relative)).expect("public file readable");
        assert!(!bytes.is_empty(), "{relative} must not be empty");
    }

    let top_level: BTreeSet<String> = fs::read_dir(&dist)
        .expect("dist readable")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .to_string()
        })
        .collect();
    let expected_top: BTreeSet<String> = [
        "css",
        "icons",
        "images",
        "index.html",
        "robots.txt",
        "sitemap.xml",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(
        top_level, expected_top,
        "no stray directories such as _headers are created yet"
    );
}

#[test]
fn document_metadata_is_complete_and_spanish() {
    let html = dist_file("index.html");
    assert!(
        html.starts_with("<!doctype html>\n"),
        "document starts with the HTML5 doctype"
    );
    assert!(
        html.contains("<html lang=\"es-CL\">"),
        "document declares lang es-CL"
    );

    let title_start = html.find("<title>").expect("title element") + "<title>".len();
    let title_end = title_start + html[title_start..].find("</title>").expect("closed title");
    let title = &html[title_start..title_end];
    assert!(
        title.contains("Luis Fontecilla"),
        "title names the owner: {title}"
    );
    assert!(
        title.contains("Ingeniero en Optima Tech"),
        "title states the declared role: {title}"
    );

    let head = &html[..html.find("</head>").expect("closed head")];
    let description = attribute_value(
        &attributes_of(head, "<meta name=\"description\"")
            .into_iter()
            .next()
            .expect("meta description"),
        "content",
    )
    .expect("description content");
    assert!(
        (50..=160).contains(&description.chars().count()),
        "description length is suitable for search snippets: {} chars",
        description.chars().count()
    );
    assert!(
        description.contains("Luis Fontecilla"),
        "description names the owner"
    );
    assert!(
        html.contains("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">")
    );
    assert!(
        html.contains("<meta name=\"theme-color\" content=\"#FFFFFF\">"),
        "browser chrome uses the light canvas color"
    );
    assert!(
        html.contains("<meta name=\"color-scheme\" content=\"light\">"),
        "document declares only the light color scheme"
    );
    assert!(html.contains(&format!("<link rel=\"canonical\" href=\"{CANONICAL}\">")));
    assert!(html.contains("<link rel=\"icon\" href=\"icons/favicon.svg\" type=\"image/svg+xml\">"));
    assert!(html.contains("<link rel=\"stylesheet\" href=\"css/site.css\">"));
    assert!(
        html.contains("<meta property=\"og:title\""),
        "Open Graph title present"
    );
    assert!(html.contains(&format!(
        "<meta property=\"og:url\" content=\"{CANONICAL}\">"
    )));
    assert!(html.contains("<meta property=\"og:locale\" content=\"es_CL\">"));
    assert_eq!(
        html.matches("<main").count(),
        1,
        "exactly one main landmark"
    );
    assert!(
        html.contains("<main id=\"contenido\""),
        "skip link target exists"
    );
    assert!(
        html.contains("class=\"skip-link\" href=\"#contenido\""),
        "skip link leads to main content"
    );
}

#[test]
fn headings_are_logical_with_a_single_h1() {
    let html = dist_file("index.html");
    let headings = heading_levels(&html);
    let h1_count = headings.iter().filter(|(level, _)| *level == 1).count();
    assert_eq!(h1_count, 1, "exactly one h1: {headings:?}");
    assert_eq!(headings[0].0, 1, "the h1 is the first heading");
    assert_eq!(headings[0].1, "Luis Fontecilla.");
    assert!(
        headings.len() >= 13,
        "hero, five sections, the harness highlight and footer headings are present: {headings:?}"
    );

    let mut previous = 0u8;
    for (level, text) in &headings {
        assert!(
            *level <= previous + 1,
            "heading level jumps from h{previous} to h{level} at '{text}'"
        );
        previous = *level;
    }

    let section_titles: Vec<&str> = headings
        .iter()
        .filter(|(level, _)| *level == 2)
        .map(|(_, text)| text.as_str())
        .collect();
    assert_eq!(
        section_titles,
        vec![
            "Experiencia",
            "Especialidades",
            "Ecosistema tecnológico",
            "Hablemos",
        ],
        "the about heading is retired and no replacement section title is introduced"
    );
}

#[test]
fn every_in_page_anchor_resolves_to_an_existing_id() {
    let html = dist_file("index.html");
    let ids = ids_in(&html);
    for required in [
        "inicio",
        "contenido",
        "sobre-mi",
        "experiencia",
        "especialidades",
        "tecnologias",
        "contacto",
        "harness",
        "devops",
        "infraestructura-y-networking",
        "paginas-web",
        "aplicaciones",
        "cloud-administracion",
        "sistemas",
        "ciberseguridad",
    ] {
        assert!(ids.contains(required), "missing target id '{required}'");
    }

    let mut anchor_count = 0;
    for anchor in attributes_of(&html, "<a ") {
        let href = attribute_value(&anchor, "href").expect("every anchor has an href");
        anchor_count += 1;
        if let Some(target) = href.strip_prefix('#') {
            assert!(
                !target.is_empty(),
                "anchor href must not be empty: {anchor}"
            );
            assert!(ids.contains(target), "anchor '{href}' has no matching id");
        } else if href.starts_with("https://") {
            assert!(
                [GITHUB, LINKEDIN, OPTIMA, WHATSAPP].contains(&href.as_str()),
                "unexpected external link: {href}"
            );
        } else if href == format!("mailto:{OPTIMA_EMAIL}") {
            // The only permitted mailto is the Optima Tech address in #experiencia.
        } else {
            panic!(
                "unexpected anchor target '{href}': only in-page anchors, approved external links and the exact Optima Tech mailto are allowed"
            );
        }
    }
    assert!(
        anchor_count >= 10,
        "navigation, social and contact links are present"
    );

    let section_links: Vec<String> = attributes_of(&html, "<a ")
        .into_iter()
        .filter_map(|anchor| attribute_value(&anchor, "href"))
        .filter(|href| href.starts_with('#'))
        .collect();
    for target in [
        "#sobre-mi",
        "#experiencia",
        "#especialidades",
        "#tecnologias",
        "#contacto",
        "#inicio",
    ] {
        assert!(
            section_links.iter().any(|href| href == target),
            "missing link to {target}"
        );
    }

    let primary_cta = attributes_of(&html, "<a ")
        .into_iter()
        .find(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "button-primary")
            })
        })
        .expect("primary CTA exists");
    assert_eq!(
        attribute_value(&primary_cta, "href").as_deref(),
        Some("#experiencia")
    );
    assert!(
        html.contains("href=\"#experiencia\">Ver trayectoria"),
        "primary CTA is labelled Ver trayectoria"
    );
    let secondary_cta = attributes_of(&html, "<a ")
        .into_iter()
        .find(|anchor| attribute_value(anchor, "href").as_deref() == Some("#contacto"));
    assert!(
        secondary_cta.is_some(),
        "hero and navigation offer a working contact link"
    );
}

#[test]
fn contact_labels_read_conversemos_without_channel_kickers() {
    let html = dist_file("index.html");

    let header_start = html
        .find("<header class=\"site-header\"")
        .expect("site header present");
    let header_end = header_start
        + html[header_start..]
            .find("</header>")
            .expect("closed header");
    let header = &html[header_start..header_end];
    let header_contact = anchor_elements(header)
        .into_iter()
        .find(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "contact-link")
            })
        })
        .expect("header contact link exists");
    assert_eq!(
        attribute_value(&header_contact, "href").as_deref(),
        Some("#contacto"),
        "header contact link keeps its target"
    );
    assert!(
        !header_contact.contains("<svg "),
        "header contact link no longer shows an arrow"
    );
    assert_eq!(
        visible_text(&header_contact),
        "Conversemos",
        "header contact link reads Conversemos"
    );

    let hero = section_html(&html, "inicio");
    let hero_secondary = anchor_elements(&hero)
        .into_iter()
        .find(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "button-secondary")
            })
        })
        .expect("hero secondary CTA exists");
    assert_eq!(
        attribute_value(&hero_secondary, "href").as_deref(),
        Some("#contacto"),
        "hero secondary CTA keeps its target"
    );
    assert!(
        !hero_secondary.contains("<svg "),
        "hero secondary CTA no longer shows an arrow"
    );
    assert_eq!(
        visible_text(&hero_secondary),
        "Conversemos",
        "hero secondary CTA reads Conversemos"
    );

    let contact = section_html(&html, "contacto");
    assert!(
        !contact.contains("class=\"section-label\""),
        "the contact panel no longer repeats Conversemos above Hablemos"
    );
    let heading_start = contact
        .find("<h2 id=\"contact-title\" class=\"section-title\">")
        .expect("contact heading exists");
    let heading_end = heading_start
        + contact[heading_start..]
            .find("</h2>")
            .expect("closed contact heading")
        + "</h2>".len();
    assert_eq!(
        visible_text(&contact[heading_start..heading_end]),
        "Hablemos",
        "contact heading remains Hablemos"
    );

    assert!(
        !contact.contains("channel-kicker"),
        "contact channels no longer render kicker markup"
    );
    for removed in ["Contacto profesional", "Consultas comerciales"] {
        assert!(
            !contact.contains(removed),
            "removed channel kicker is absent from markup, links and accessible names: {removed}"
        );
    }
    let contact_text = visible_text(&contact);
    for removed in ["Contacto profesional", "Consultas comerciales"] {
        assert!(
            !contact_text.contains(removed),
            "removed channel kicker is gone from visible copy: {removed}"
        );
    }
    let cards: Vec<String> = anchor_elements(&contact)
        .into_iter()
        .filter(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "channel-card")
            })
        })
        .collect();
    assert_eq!(cards.len(), 2, "both contact channels keep their cards");
    for (href, cta) in [
        (LINKEDIN, "Escribir por LinkedIn"),
        (OPTIMA, "Visitar Optima Tech"),
    ] {
        let card = cards
            .iter()
            .find(|card| attribute_value(card, "href").as_deref() == Some(href))
            .unwrap_or_else(|| panic!("contact channel target is missing: {href}"));
        assert!(
            visible_text(card).contains(cta),
            "contact channel keeps its actionable title: {cta}"
        );
        assert!(
            attribute_value(card, "aria-label").is_none(),
            "contact channel does not hide removed kicker copy in an aria-label"
        );
    }
}

#[test]
fn section_labels_are_removed_while_navigation_keeps_its_names() {
    let html = dist_file("index.html");
    assert!(
        !html.contains("section-label"),
        "no template renders section-label markup any more"
    );
    let text = visible_text(&html);
    for retired in [
        "01 / Sobre mí",
        "02 / Experiencia",
        "03 / Especialidades",
        "04 / Tecnologías",
        "05 / Contacto",
    ] {
        assert!(
            !text.contains(retired),
            "retired numbered label is gone from visible copy: {retired}"
        );
    }
    let header_start = html
        .find("<header class=\"site-header\"")
        .expect("site header present");
    let header_end = header_start
        + html[header_start..]
            .find("</header>")
            .expect("closed header");
    let header = &html[header_start..header_end];
    let nav_labels: Vec<String> = anchor_elements(header)
        .into_iter()
        .map(|anchor| visible_text(&anchor))
        .collect();
    for expected in ["Sobre mí", "Tecnologías"] {
        assert!(
            nav_labels.contains(&expected.to_string()),
            "header navigation keeps its label: {expected}"
        );
    }
    assert!(
        html.contains("<section id=\"sobre-mi\" class=\"section\" aria-label=\"Sobre mí\">"),
        "the about section keeps its accessible name without a visible label"
    );
}

#[test]
fn repeated_section_labels_are_removed_without_losing_headings_or_ctas() {
    let html = dist_file("index.html");
    for (id, title, title_id) in [
        ("experiencia", "Experiencia", "experience-title"),
        ("especialidades", "Especialidades", "specializations-title"),
        (
            "tecnologias",
            "Ecosistema tecnológico",
            "technologies-title",
        ),
        ("contacto", "Hablemos", "contact-title"),
    ] {
        let section = section_html(&html, id);
        assert!(
            !section.contains("class=\"section-label\""),
            "#{id} no longer repeats its heading in a label"
        );
        let h2_titles: Vec<String> = heading_levels(&section)
            .into_iter()
            .filter(|(level, _)| *level == 2)
            .map(|(_, text)| text)
            .collect();
        assert_eq!(
            h2_titles,
            vec![title.to_string()],
            "#{id} keeps a single visible heading with the approved title"
        );
        assert!(
            section.contains(&format!("<h2 id=\"{title_id}\" class=\"section-title\">")),
            "#{id} keeps its heading id and shared title treatment"
        );
        assert!(
            section.contains(&format!("aria-labelledby=\"{title_id}\"")),
            "#{id} keeps its accessible name linked to the visible heading"
        );
        assert_eq!(
            visible_text(&section).matches(title).count(),
            1,
            "#{id} shows the title copy only once"
        );
    }

    let sobre_mi = section_html(&html, "sobre-mi");
    assert!(
        !sobre_mi.contains("class=\"section-label\""),
        "Sobre mí no longer shows a small label above the portrait"
    );
    assert!(
        !visible_text(&sobre_mi).contains("Sobre mí"),
        "Sobre mí keeps its name only as the accessible name, not visible copy"
    );

    let experiencia = section_html(&html, "experiencia");
    assert!(
        experiencia.contains("id=\"rol-actual\"") && experiencia.contains("href=\"#rol-actual\""),
        "Experiencia keeps the current role target and its timeline link"
    );

    let especialidades = section_html(&html, "especialidades");
    let service_ctas = attributes_of(&especialidades, "<a ")
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some("#contacto"))
        .count();
    assert_eq!(
        service_ctas, 8,
        "every service keeps its contact CTA without doubling the section heading"
    );

    let contacto = section_html(&html, "contacto");
    assert!(
        contacto.contains("class=\"contact-intro\"")
            && contacto.contains("class=\"whatsapp-button\"")
            && contacto.contains("class=\"contact-channels\""),
        "Hablemos keeps its intro and contact channels"
    );
    let whatsapp = anchor_elements(&contacto)
        .into_iter()
        .find(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "whatsapp-button")
            })
        })
        .expect("contact WhatsApp CTA exists");
    assert_eq!(
        attribute_value(&whatsapp, "href").as_deref(),
        Some(WHATSAPP),
        "contact WhatsApp CTA keeps its target"
    );
}

#[test]
fn section_titles_keep_no_label_offset_and_legal_styles_stay_accessible() {
    let css = dist_file("css/site.css");
    let title = css_rule_body(&css, ".section-title {");
    assert!(
        title.contains("margin-top: 0;"),
        "a section title rendered without a label keeps no ghost top gap: {title}"
    );
    assert!(
        !title.contains("margin-top: 12px;"),
        "no label offset applies to section titles: {title}"
    );
    assert!(
        !css.contains(".section-label"),
        "dead section-label styles are gone from the stylesheet"
    );
    assert!(
        !css.contains(".channel-kicker"),
        "dead channel-kicker styles are gone from the stylesheet"
    );

    let legal = css_rule_body(&css, ".footer-legal {");
    assert!(
        legal.contains("width: 100%;"),
        "legal disclosures span the full width below the footer flex row: {legal}"
    );
    let summary = css_rule_body(&css, ".legal-summary {");
    for required in [
        "min-height: 44px;",
        "cursor: pointer;",
        "font-family: var(--font-heading);",
        "letter-spacing: normal;",
    ] {
        assert!(
            summary.contains(required),
            "legal summary keeps a touch-sized, Aptos-first control: {required}"
        );
    }
    let indicator = css_rule_body(&css, "details[open] .legal-indicator {");
    assert!(
        indicator.contains("transform: rotate(180deg);"),
        "the indicator reflects the open state without script: {indicator}"
    );
    let body = css_rule_body(&css, ".legal-body {");
    assert!(
        body.contains("max-width: 68ch;"),
        "legal copy keeps a readable line length: {body}"
    );
    assert!(
        !body.contains("display:"),
        "legal body leaves display to the browser so closed details hide their content: {body}"
    );
    let heading = css_rule_body(&css, ".legal-body > .legal-heading {");
    assert!(
        heading.contains("margin-top: 22px;"),
        "legal subheadings keep more space above than below: {heading}"
    );
    let footer = css_rule_body(&css, ".site-footer {");
    assert!(
        footer.contains("padding-bottom: calc(96px + env(safe-area-inset-bottom));"),
        "footer bottom padding still clears the floating WhatsApp button: {footer}"
    );
}

#[test]
fn footer_offers_terms_and_privacy_as_native_disclosures() {
    let html = dist_file("index.html");
    let footer_start = html
        .find("<footer class=\"site-footer\"")
        .expect("site footer present");
    let footer = &html[footer_start..];
    let footer = &footer[..footer.find("</footer>").expect("closed footer")];

    assert!(
        footer.contains("class=\"container footer-inner\""),
        "existing footer flex wrapper stays in place"
    );
    for required in [
        "<div class=\"footer-brand\">",
        "<p class=\"footer-note\">",
        "<p class=\"footer-role\"><a href=\"#rol-actual\">Ingeniero en Optima Tech</a></p>",
        "<ul class=\"footer-links\" role=\"list\">",
        "class=\"brand\" href=\"#inicio\" aria-label=\"Luis Fontecilla, inicio\"",
    ] {
        assert!(footer.contains(required), "footer markup lost: {required}");
    }
    let footer_link_labels: Vec<String> = anchor_elements(footer)
        .into_iter()
        .map(|anchor| visible_text(&anchor))
        .collect();
    for label in [
        "LF.",
        "Ingeniero en Optima Tech",
        "GitHub",
        "LinkedIn",
        "Volver arriba",
    ] {
        assert!(
            footer_link_labels.contains(&label.to_string()),
            "existing footer link is missing: {label}"
        );
    }

    let legal_start = footer
        .find("<div class=\"footer-legal\">")
        .expect("legal disclosures live in their own footer wrapper");
    let legal = &footer[legal_start..];
    assert!(
        footer[..legal_start].contains("class=\"footer-links\""),
        "legal disclosures come after the existing footer links"
    );
    assert!(
        legal.contains("<details id=\"terminos\" class=\"legal-item\">")
            && legal.contains("<details id=\"privacidad\" class=\"legal-item\">"),
        "terms and privacy are independent native details with stable ids"
    );

    let blocks = details_blocks(footer);
    assert_eq!(
        blocks.len(),
        2,
        "the footer carries exactly two legal disclosures"
    );
    assert_eq!(blocks[0].0, "Términos y condiciones");
    assert_eq!(blocks[1].0, "Política de privacidad");
    let summaries = summary_blocks(footer);
    for (summary, expected) in summaries
        .iter()
        .zip(["Términos y condiciones", "Política de privacidad"])
    {
        assert_eq!(
            visible_text(summary),
            expected,
            "summary keeps its exact visible label"
        );
        assert!(
            summary.contains("class=\"legal-indicator\"")
                && summary.contains("aria-hidden=\"true\""),
            "summary exposes a decorative disclosure indicator: {summary}"
        );
        for nested in ["<a ", "<button", "<details", "<h1", "<h2", "<h3"] {
            assert!(
                !summary.contains(nested),
                "summary contains only its label and indicator: {nested}"
            );
        }
    }
    for anchor in anchor_elements(footer) {
        for nested in ["<details", "<summary", "<h3"] {
            assert!(
                !anchor.contains(nested),
                "legal disclosures and headings stay outside footer links: {nested}"
            );
        }
    }

    let terms = blocks[0].1.to_lowercase();
    for required in [
        "portafolio informativo de luis fontecilla",
        "profesional de ti en chile",
        "no constituyen una oferta vinculante ni generan un contrato automático",
        "el alcance, las entregas, los plazos y los honorarios",
        "se acuerdan por separado",
        "el rol de ingeniero corresponde a optima tech y no al sitio",
        "pertenecen a sus titulares",
        "se usan solo con fines descriptivos o informativos",
        "derechos que correspondan según la normativa vigente",
        "se rigen por sus propios términos",
        "estos términos pueden actualizarse",
        "canales de contacto",
    ] {
        assert!(
            terms.contains(required),
            "terms copy is missing: {required}"
        );
    }

    let privacy = blocks[1].1.to_lowercase();
    for required in [
        "portafolio estático e informativo de luis fontecilla",
        "sin formularios, cuentas de usuario, analítica propia, rastreadores publicitarios ni código que establezca cookies",
        "el proveedor de alojamiento puede registrar datos técnicos de acceso",
        "dirección ip, navegador, fecha y hora",
        "según sus propias políticas de retención",
        "whatsapp, correo electrónico o linkedin",
        "tu nombre, datos de contacto y el mensaje",
        "responder tu consulta y darle seguimiento",
        "no envíes contraseñas, claves, datos financieros",
        "servicios de terceros ajenos a este sitio",
        "sus propios términos, políticas de privacidad y medidas de seguridad",
        "pedir a luis el acceso, la rectificación o la eliminación",
        "canales de contacto",
        "detalle del rol actual",
    ] {
        assert!(
            privacy.contains(required),
            "privacy copy is missing: {required}"
        );
    }

    let legal_links: Vec<String> = anchor_elements(legal)
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "class").as_deref() == Some("legal-link"))
        .collect();
    assert!(
        legal_links
            .iter()
            .any(|anchor| attribute_value(anchor, "href").as_deref() == Some("#contacto")),
        "legal copy links to the existing contact section"
    );
    assert!(
        legal_links
            .iter()
            .any(|anchor| attribute_value(anchor, "href").as_deref() == Some("#rol-actual")),
        "privacy copy offers the existing current-role detail as a contact path"
    );
    for anchor in &legal_links {
        let href = attribute_value(anchor, "href").expect("legal link has an href");
        assert!(
            href.starts_with('#'),
            "legal links stay in-page without new external or mailto URLs: {href}"
        );
        assert!(
            attribute_value(anchor, "target").is_none(),
            "legal links stay in the same tab: {anchor}"
        );
    }

    let technologies = section_html(&html, "tecnologias");
    let specialties = section_html(&html, "especialidades");
    let original_disclosures = details_blocks(&technologies).len()
        + service_articles(&specialties)
            .iter()
            .map(|article| details_blocks(article).len())
            .sum::<usize>();
    assert_eq!(
        original_disclosures, 37,
        "all 13 technology and 24 service-capability disclosures remain"
    );
    assert_eq!(
        details_blocks(&html).len(),
        39,
        "the two legal disclosures add to the original 37 without replacing any"
    );
}

#[test]
fn external_links_are_the_approved_profiles_only_and_safe() {
    let html = dist_file("index.html");
    let anchors = attributes_of(&html, "<a ");
    for expected in [GITHUB, LINKEDIN, OPTIMA, WHATSAPP] {
        let matches: Vec<&String> = anchors
            .iter()
            .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(expected))
            .collect();
        assert!(!matches.is_empty(), "missing approved link {expected}");
        for anchor in matches {
            assert_eq!(
                attribute_value(anchor, "target").as_deref(),
                Some("_blank"),
                "external link opens in a new tab: {expected}"
            );
            let rel = attribute_value(anchor, "rel").expect("external link has rel");
            assert!(
                rel.contains("noopener") && rel.contains("noreferrer"),
                "external link is isolated: {expected}"
            );
        }
    }

    let linkedin_links = anchors
        .iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(LINKEDIN))
        .count();
    assert!(
        linkedin_links >= 2,
        "LinkedIn is offered as hero link and contact channel"
    );
    let optima_links = anchors
        .iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(OPTIMA))
        .count();
    assert!(
        optima_links >= 2,
        "Optima Tech is linked from experience and contact"
    );
}

#[test]
fn header_and_footer_role_references_link_to_the_current_role() {
    let html = dist_file("index.html");
    let ids = ids_in(&html);
    assert!(
        ids.contains("rol-actual") && ids.contains("experiencia"),
        "the current-role and experience anchor targets exist"
    );

    let header_start = html
        .find("<header class=\"site-header\"")
        .expect("site header present");
    let header = &html[header_start..];
    let header = &header[..header.find("</header>").expect("closed header")];
    assert_eq!(
        header.matches("class=\"status-pill\"").count(),
        1,
        "the header keeps a single status reference"
    );
    let status = attributes_of(header, "<a ")
        .into_iter()
        .find(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "status-pill")
            })
        })
        .expect("the header status pill is a native anchor");
    assert_eq!(
        attribute_value(&status, "href").as_deref(),
        Some("#rol-actual"),
        "the company-specific status pill links to the current role"
    );
    assert!(
        attribute_value(&status, "target").is_none(),
        "the status link stays in the same tab"
    );
    let status_inner_start = header.find(&status).expect("status anchor") + status.len() + 1;
    let status_inner_end = status_inner_start
        + header[status_inner_start..]
            .find("</a>")
            .expect("closed status link");
    let status_inner = &header[status_inner_start..status_inner_end];
    assert_eq!(
        visible_text(status_inner),
        "Optima Tech",
        "the status link names only the company"
    );
    assert!(
        status_inner.contains("<span class=\"status-dot\" aria-hidden=\"true\"></span>"),
        "the status link keeps its decorative dot: {status_inner}"
    );
    for nested in ["<a ", "<button", "<summary", "<details"] {
        assert!(
            !status_inner.contains(nested),
            "the status link has no nested controls: {nested}"
        );
    }

    let footer_start = html
        .find("<footer class=\"site-footer\"")
        .expect("site footer present");
    let footer = &html[footer_start..];
    let footer = &footer[..footer.find("</footer>").expect("closed footer")];
    assert!(
        footer.contains("class=\"footer-role\""),
        "the footer keeps its role wrapper"
    );
    let role_link = attributes_of(footer, "<a ")
        .into_iter()
        .find(|anchor| attribute_value(anchor, "href").as_deref() == Some("#rol-actual"))
        .expect("the footer role is a native anchor to the current role");
    assert!(
        attribute_value(&role_link, "target").is_none(),
        "the footer role link stays in the same tab"
    );
    let role_inner_start =
        footer.find(&role_link).expect("footer role anchor") + role_link.len() + 1;
    let role_inner_end = role_inner_start
        + footer[role_inner_start..]
            .find("</a>")
            .expect("closed footer role link");
    let role_inner = &footer[role_inner_start..role_inner_end];
    assert_eq!(
        visible_text(role_inner),
        "Ingeniero en Optima Tech",
        "the footer role link keeps its visible text"
    );
    for nested in ["<a ", "<button", "<summary", "<details"] {
        assert!(
            !role_inner.contains(nested),
            "the footer role link has no nested controls: {nested}"
        );
    }
    let hero_start = html
        .find("<section id=\"inicio\"")
        .expect("hero section present");
    let hero_end = hero_start + html[hero_start..].find("</section>").expect("closed hero");
    let hero = &html[hero_start..hero_end];
    assert!(
        !hero.contains("eyebrow") && !hero.contains("Ingeniero en Optima Tech"),
        "the hero no longer repeats the role eyebrow above the name"
    );
}

#[test]
fn current_role_card_drops_the_status_label_and_keeps_role_details() {
    let html = dist_file("index.html");
    let ids = ids_in(&html);
    assert!(
        ids.contains("rol-actual") && ids.contains("role-title"),
        "the current-role target and its heading id remain"
    );

    let role_start = html
        .find("<article id=\"rol-actual\"")
        .expect("current role card present");
    let role = &html[role_start..];
    let role = &role[..role.find("</article>").expect("closed role card")];
    assert!(
        role.contains("<h3 id=\"role-title\" class=\"role-title\">Ingeniero en Optima Tech</h3>"),
        "the role heading keeps its id and full declared role: {role}"
    );
    assert!(
        role.contains("<p class=\"role-company\">Somos una empresa de Outsourcing TI en Chile</p>"),
        "the approved company phrase stays in the role card"
    );
    assert!(
        html.contains(
            "<article id=\"rol-actual\" class=\"role-card\" aria-labelledby=\"role-title\">"
        ),
        "the role card keeps its accessible name"
    );
    assert!(
        !role.contains("role-status")
            && !role.contains("Rol actual")
            && !role.contains("status-dot"),
        "the role card no longer renders the status label or its dot: {role}"
    );
    for required in [
        "href=\"https://optimatech.cl/\"",
        "mailto:lfontecilla@optimatech.cl",
        "role-links",
        "Administración de consolas Google y Microsoft.",
    ] {
        assert!(
            role.contains(required),
            "current-role detail or link lost: {required}"
        );
    }
    assert!(
        html.contains("detalle del rol actual"),
        "the legal mention of the current-role detail is preserved"
    );

    let css = dist_file("css/site.css");
    assert!(
        !css.contains(".role-status"),
        "dead current-role status styles are removed"
    );
}

#[test]
fn whatsapp_button_is_a_prominent_link_inside_the_contact_section() {
    let html = dist_file("index.html");
    let contact = section_html(&html, "contacto");
    let contact_links: Vec<String> = anchor_elements(&contact)
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(WHATSAPP))
        .collect();
    assert_eq!(
        contact_links.len(),
        1,
        "exactly one WhatsApp link lives inside #contacto"
    );
    let button = &contact_links[0];
    assert!(
        attribute_value(button, "class").is_some_and(|classes| classes
            .split_whitespace()
            .any(|class| class == "whatsapp-button")),
        "the contact CTA keeps its existing class: {button}"
    );
    assert_eq!(
        attribute_value(button, "target").as_deref(),
        Some("_blank"),
        "WhatsApp opens in a new tab"
    );
    let rel = attribute_value(button, "rel").expect("WhatsApp link has rel");
    assert!(
        rel.contains("noopener") && rel.contains("noreferrer"),
        "WhatsApp link is isolated: {rel}"
    );
    assert!(
        contact.contains("whatsapp-button") && visible_text(&contact).contains("WhatsApp"),
        "the WhatsApp button is labeled for visitors"
    );
    assert!(
        visible_text(button).contains("Escríbeme por WhatsApp"),
        "the contact CTA keeps its visible WhatsApp label: {button}"
    );

    let all_links: Vec<String> = anchor_elements(&html)
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(WHATSAPP))
        .collect();
    assert_eq!(
        all_links.len(),
        2,
        "exactly two WhatsApp links ship site-wide: the contact CTA and the floating shortcut"
    );
    assert_eq!(
        all_links
            .iter()
            .filter(
                |anchor| attribute_value(anchor, "class").is_some_and(|classes| classes
                    .split_whitespace()
                    .any(|class| class == "whatsapp-button"))
            )
            .count(),
        1,
        "only the existing contact CTA carries the whatsapp-button class"
    );
    let floating: Vec<&String> = all_links
        .iter()
        .filter(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "whatsapp-float")
            })
        })
        .collect();
    assert_eq!(
        floating.len(),
        1,
        "one independent floating WhatsApp shortcut ships"
    );
    let float = floating[0];
    assert!(
        !attribute_value(float, "class")
            .expect("floating class")
            .split_whitespace()
            .any(|class| class == "whatsapp-button"),
        "the floating shortcut is independent from the contact button"
    );
    assert!(
        !contact.contains(float.as_str()),
        "the floating shortcut sits outside #contacto"
    );
    let footer_open = html.find("<footer").expect("footer present");
    let footer_close = html.find("</footer>").expect("closed footer") + "</footer>".len();
    let float_at = html
        .find(float.as_str())
        .expect("floating shortcut in document");
    assert!(
        float_at > footer_close && float_at < html.rfind("</body>").expect("closed body"),
        "the floating shortcut follows the footer include in the base layout"
    );
    assert!(
        !html[footer_open..footer_close].contains(float.as_str()),
        "the floating shortcut is not nested inside the footer"
    );
    assert_eq!(
        attribute_value(float, "href").as_deref(),
        Some(WHATSAPP),
        "the floating shortcut uses the approved WhatsApp URL"
    );
    assert_eq!(
        attribute_value(float, "target").as_deref(),
        Some("_blank"),
        "the floating shortcut opens in a new tab"
    );
    let float_rel = attribute_value(float, "rel").expect("floating link has rel");
    assert!(
        float_rel.contains("noopener") && float_rel.contains("noreferrer"),
        "the floating shortcut is isolated: {float_rel}"
    );
    let label = attribute_value(float, "aria-label").expect("floating link has accessible name");
    assert!(
        label.contains("WhatsApp")
            && label.contains("Luis")
            && label.contains("pestaña nueva")
            && label.chars().count() >= 30,
        "the floating shortcut has a descriptive Spanish name: {label}"
    );
    let float_svgs = attributes_of(float, "<svg ");
    assert_eq!(
        float_svgs.len(),
        1,
        "the floating shortcut uses one local inline icon"
    );
    assert_eq!(
        attribute_value(&float_svgs[0], "aria-hidden").as_deref(),
        Some("true"),
        "the floating glyph is decorative"
    );
    assert_eq!(
        attribute_value(&float_svgs[0], "focusable").as_deref(),
        Some("false"),
        "the floating glyph cannot receive focus"
    );
    assert!(
        float.contains("<path ") && float.contains("fill=\"currentColor\""),
        "the floating glyph is an inline vector bubble with handset"
    );
    for forbidden in ["<img", "<script", "<iframe", " style=", "http://"] {
        assert!(
            !float.contains(forbidden),
            "the floating shortcut avoids {forbidden}"
        );
    }
}

#[test]
fn harness_chapter_shares_the_flat_editorial_service_treatment() {
    let html = dist_file("index.html");
    let services = section_html(&html, "especialidades");
    let harness_at = services
        .find("<article id=\"harness\"")
        .expect("harness article present");
    let harness_end = harness_at
        + services[harness_at..]
            .find("</article>")
            .expect("closed harness article")
        + "</article>".len();
    let harness = &services[harness_at..harness_end];
    assert!(
        harness.starts_with("<article id=\"harness\" class=\"harness-highlight\""),
        "the harness offer keeps its existing class hook"
    );
    assert!(
        !harness.contains("service-chapter-compact"),
        "the harness chapter keeps the standard two-column chapter layout"
    );

    let css = dist_file("css/site.css");
    let shared_start = css
        .find(".service-chapter,\n.harness-highlight {")
        .expect("harness and the other services share one chapter rule");
    let shared_end = shared_start + css[shared_start..].find('}').expect("closed shared rule");
    let shared = &css[shared_start..shared_end];
    for declaration in [
        "display: grid;",
        "grid-template-columns: minmax(0, 1.1fr) minmax(0, 0.9fr);",
        "align-items: center;",
        "gap: clamp(24px, 4vw, 56px);",
        "padding-block: clamp(28px, 3.6vw, 44px);",
        "border-top: 1px solid var(--line-strong);",
    ] {
        assert!(
            shared.contains(declaration),
            "shared chapter rule carries `{declaration}`"
        );
    }
    for retired in [
        "border-radius:",
        "background:",
        "border: 1px solid",
        "padding: clamp(24px",
    ] {
        assert!(
            !shared.contains(retired),
            "shared chapter rule drops the raised box treatment: {retired}"
        );
    }
    for retired_rule in [
        ".harness-highlight + .service-chapter",
        "padding: clamp(24px, 3.4vw, 40px)",
        ".service-chapter .service-title",
    ] {
        assert!(
            !css.contains(retired_rule),
            "retired chapter exception is gone: {retired_rule}"
        );
    }
}

#[test]
fn optima_tech_website_and_email_are_grouped_in_the_experience_section() {
    let html = dist_file("index.html");
    let experience = section_html(&html, "experiencia");

    let site_links: Vec<String> = attributes_of(&experience, "<a ")
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(OPTIMA))
        .collect();
    assert_eq!(
        site_links.len(),
        1,
        "Optima Tech website is linked once from #experiencia"
    );
    let site = &site_links[0];
    assert_eq!(attribute_value(site, "target").as_deref(), Some("_blank"));
    let site_rel = attribute_value(site, "rel").expect("Optima link has rel");
    assert!(site_rel.contains("noopener") && site_rel.contains("noreferrer"));

    let mail_href = format!("mailto:{OPTIMA_EMAIL}");
    let mail_links: Vec<String> = attributes_of(&experience, "<a ")
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(mail_href.as_str()))
        .collect();
    assert_eq!(
        mail_links.len(),
        1,
        "the exact Optima Tech mailto is linked once from #experiencia"
    );
    let mail = &mail_links[0];
    assert!(
        attribute_value(mail, "target").is_none(),
        "mailto links do not force a new tab"
    );
    assert!(
        attribute_value(mail, "rel").is_none(),
        "mailto links do not need a new-tab rel"
    );
    assert!(
        visible_text(&experience).contains(OPTIMA_EMAIL),
        "the Optima Tech email is visible as text"
    );
    assert!(
        experience.contains("role-links"),
        "website and email are visually grouped with the role"
    );

    let all_mailtos: Vec<String> = attributes_of(&html, "<a ")
        .into_iter()
        .filter_map(|anchor| attribute_value(&anchor, "href"))
        .filter(|href| href.starts_with("mailto:"))
        .collect();
    assert_eq!(
        all_mailtos,
        vec![mail_href],
        "no other mailto address is published"
    );
}

#[test]
fn about_section_presents_github_identity_with_the_local_avatar() {
    let html = dist_file("index.html");
    let about = section_html(&html, "sobre-mi");
    let text = visible_text(&about);

    assert!(
        text.contains("Hola, soy Luis Fontecilla"),
        "the identity block greets visitors by name"
    );

    let greetings = about.matches("class=\"about-greeting\"").count();
    assert_eq!(greetings, 1, "the greeting is rendered exactly once");
    let greeting_at = about
        .find("class=\"about-greeting\"")
        .expect("about greeting present");
    let lockup_at = about
        .find("class=\"about-author\"")
        .expect("about lockup present");
    let avatar_at = about
        .find("class=\"about-avatar\"")
        .expect("about avatar present");
    let signature_at = about
        .find("class=\"about-signature\"")
        .expect("about signature band present");
    assert!(
        !about.contains("class=\"section-label\"") && !text.contains("Sobre mí"),
        "the about label is gone from markup and visible copy"
    );
    assert!(
        lockup_at < avatar_at && avatar_at < greeting_at && greeting_at < signature_at,
        "the photo and greeting share one lockup at the top of the heading, before the signature band"
    );
    assert!(
        !about.contains("about-title") && !about.contains("<h2"),
        "the retired about heading leaves no replacement title behind"
    );
    assert!(
        !text.contains("Tecnología al servicio de las empresas"),
        "the retired about heading copy is gone"
    );
    assert!(
        lockup_at < signature_at,
        "the lockup sits in the heading above the signature band"
    );
    let identity_at = about
        .find("class=\"about-identity\"")
        .expect("identity block present");
    assert!(
        greeting_at < identity_at,
        "the greeting lives in the section heading, not in the identity block"
    );
    assert!(
        !about[signature_at..identity_at].contains("about-avatar"),
        "the signature band no longer keeps the former avatar slot"
    );
    assert_eq!(
        text.matches("Hola, soy").count(),
        1,
        "the greeting text is not duplicated"
    );

    let images: Vec<String> = attributes_of(&about, "<img ").into_iter().collect();
    assert_eq!(
        images.len(),
        1,
        "the avatar is the only image inside #sobre-mi"
    );
    let avatar = &images[0];
    assert_eq!(
        attribute_value(avatar, "src").as_deref(),
        Some(AVATAR),
        "the avatar uses the local optimised portrait"
    );
    let alt = attribute_value(avatar, "alt").expect("avatar has alt text");
    assert!(
        alt.chars().count() >= 30 && alt.contains("Luis Fontecilla"),
        "avatar alt describes the portrait and its owner: {alt}"
    );
    let width = attribute_value(avatar, "width").expect("avatar declares width");
    let height = attribute_value(avatar, "height").expect("avatar declares height");
    assert_eq!(width, height, "avatar reserves a square aspect ratio");
    assert!(
        width.parse::<u32>().is_ok_and(|value| value > 0),
        "avatar dimensions are explicit positive integers"
    );
    assert!(
        about.contains("class=\"about-avatar\"")
            && about.contains("class=\"about-badges\"")
            && about.contains("class=\"about-handle\""),
        "identity treatment exposes the avatar, handle and technical badges"
    );

    let asset = repo_root().join("dist").join(AVATAR);
    let bytes = fs::read(&asset).expect("avatar asset exists in dist");
    assert!(
        bytes.len() > 8 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        "avatar is a WebP image"
    );

    let github_links: Vec<String> = attributes_of(&about, "<a ")
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(GITHUB))
        .collect();
    assert_eq!(
        github_links.len(),
        2,
        "the portrait and the GitHub handle both link to the owner"
    );
    let handles: Vec<String> = github_links
        .iter()
        .filter(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "about-handle")
            })
        })
        .cloned()
        .collect();
    assert_eq!(handles.len(), 1, "the GitHub handle keeps its own link");
    let handle = &handles[0];
    assert!(
        about.contains("class=\"about-handle\""),
        "handle link carries the about-handle class"
    );
    assert!(
        text.contains("@lufecito"),
        "the GitHub handle is visible in #sobre-mi"
    );
    assert_eq!(attribute_value(handle, "target").as_deref(), Some("_blank"));
    let rel = attribute_value(handle, "rel").expect("handle link has rel");
    assert!(rel.contains("noopener") && rel.contains("noreferrer"));

    for badge in [
        "Bash",
        "Python",
        "GitHub Actions",
        "Docker",
        "Kubernetes",
        "AWS",
        "Terraform",
        "Ansible",
        "Rust",
    ] {
        assert!(
            text.contains(badge),
            "compact technical badge missing from #sobre-mi: {badge}"
        );
    }
    assert!(
        about.contains("automatización"),
        "current focus is stated in the identity block"
    );
}

#[test]
fn about_section_has_an_accurate_accessible_name_without_dangling_references() {
    let html = dist_file("index.html");
    let section_start = html
        .find("<section id=\"sobre-mi\"")
        .expect("about section present");
    let section_end = section_start
        + html[section_start..]
            .find('>')
            .expect("about section opening tag is closed")
        + 1;
    let opening_tag = &html[section_start..section_end];
    assert_eq!(
        attribute_value(opening_tag, "aria-label").as_deref(),
        Some("Sobre mí"),
        "the about section is named after its visible label"
    );
    assert!(
        attribute_value(opening_tag, "aria-labelledby").is_none(),
        "the about section no longer points aria-labelledby at a removed heading"
    );

    let ids = ids_in(&html);
    let mut index = 0;
    while let Some(offset) = html[index..].find("aria-labelledby=\"") {
        let start = index + offset + "aria-labelledby=\"".len();
        let end = start + html[start..].find('"').expect("closed aria-labelledby");
        for id in html[start..end].split_whitespace() {
            assert!(
                ids.contains(id),
                "aria-labelledby references missing id '{id}'"
            );
        }
        index = end;
    }
    assert!(
        !html.contains("id=\"about-title\""),
        "the retired about title id is not left dangling in the markup"
    );
}

#[test]
fn services_are_distinct_anchorable_chapters_led_by_the_harness_offer() {
    let html = dist_file("index.html");
    let services = section_html(&html, "especialidades");
    let text = visible_text(&services);
    let lowered = text.to_lowercase();

    assert!(
        services.contains("class=\"harness-highlight\""),
        "the agentic harness offer keeps its dedicated highlight"
    );
    assert!(
        text.contains("Harness agénticos a medida para empresas"),
        "the highlight names the offer verbatim"
    );
    for expected in [
        "Diseño entornos de IA para cada rol de la empresa.",
        "habilidades (skills)",
        "servidores MCP",
        "herramientas (tools)",
        "Por ejemplo",
        "tickets",
        "operaciones",
    ] {
        assert!(
            text.contains(expected),
            "agentic harness copy is missing: {expected}"
        );
    }
    assert!(
        lowered.contains("servidores mcp") && lowered.contains("se conecta"),
        "MCP is described as the connection to company systems"
    );
    assert!(
        !services.contains("class=\"service-list\"")
            && !services.contains("class=\"specialty-row\""),
        "the old uniform specialty rows are retired"
    );

    let articles = service_articles(&services);
    let expected = [
        ("harness", "Harness agénticos a medida para empresas"),
        ("devops", "DevOps"),
        (
            "infraestructura-y-networking",
            "Infraestructura y Networking",
        ),
        ("paginas-web", "Páginas web"),
        ("aplicaciones", "Aplicaciones con backend"),
        ("cloud-administracion", "Cloud & Administration"),
        ("sistemas", "Systems Engineering"),
        ("ciberseguridad", "Cybersecurity"),
    ];
    assert_eq!(
        articles.len(),
        expected.len(),
        "each service is its own anchorable article"
    );
    let mut summaries = BTreeSet::new();
    let mut leads = BTreeSet::new();
    for (article, (id, title)) in articles.iter().zip(expected) {
        assert!(
            article.starts_with(&format!("<article id=\"{id}\"")),
            "service anchor id is unique and stable: {id}"
        );
        assert!(
            article.contains(&format!("aria-labelledby=\"{id}-title\"")),
            "service is labelled by its own heading: {id}"
        );
        assert!(
            article.contains(&format!("<h3 id=\"{id}-title\"")),
            "service heading carries a unique id: {id}"
        );
        let article_text = visible_text(article);
        assert!(
            article_text.contains(title),
            "service heading missing: {title}"
        );
        assert!(
            article.contains("class=\"service-lead\""),
            "service has a short technical offer: {id}"
        );
        let lead_match = article
            .split("class=\"service-lead\">")
            .nth(1)
            .and_then(|chunk| chunk.split("</p>").next())
            .expect("lead paragraph");
        let lead = visible_text(lead_match);
        assert!(
            lead.chars().count() >= 40,
            "service lead explains scope while closed: {id}"
        );
        assert!(leads.insert(lead), "service leads are distinct copy: {id}");
        assert!(
            article.contains("class=\"service-example\"") && article_text.contains("Por ejemplo"),
            "service shows a practical example: {id}"
        );

        let anchors = attributes_of(article, "<a ");
        let cta = anchors
            .iter()
            .find(|anchor| attribute_value(anchor, "href").as_deref() == Some("#contacto"))
            .unwrap_or_else(|| panic!("service keeps a contact CTA: {id}"));
        assert!(
            attribute_value(cta, "class")
                .is_some_and(|classes| classes.split_whitespace().any(|c| c == "service-link")),
            "service CTA uses the shared link treatment: {id}"
        );
        assert!(
            article_text.contains("Conversemos"),
            "service CTA has visible text: {id}"
        );

        let blocks = details_blocks(article);
        assert_eq!(
            blocks.len(),
            3,
            "each service exposes three capability rows: {id}"
        );
        for (summary, body) in &blocks {
            assert!(
                summary.chars().count() >= 8,
                "capability row names its term while closed: {id}"
            );
            assert!(
                body.chars().count() >= 40,
                "capability row opens a useful technical explanation: {id} / {summary}"
            );
            assert!(
                summaries.insert(summary.clone()),
                "capability rows have distinct labels: {summary}"
            );
        }
    }

    let first_article = services.find("<article id=\"harness\"").unwrap();
    let devops_at = services.find("<article id=\"devops\"").unwrap();
    assert!(
        first_article < devops_at,
        "DevOps is the first service after the agentic harness highlight"
    );
}

#[test]
fn service_copy_covers_the_requested_technical_scope() {
    let html = dist_file("index.html");
    let services = section_html(&html, "especialidades");
    let articles = service_articles(&services);
    let article = |id: &str| -> String {
        articles
            .iter()
            .find(|item| item.starts_with(&format!("<article id=\"{id}\"")))
            .unwrap_or_else(|| panic!("missing service article #{id}"))
            .clone()
    };

    let devops = visible_text(&article("devops")).to_lowercase();
    for term in [
        "aplicaciones ya listas",
        "despliegue",
        "ci/cd",
        "optimización",
        "hardening",
        "nube",
        "terraform",
        "ansible",
        "linux",
        "aws",
        "docker",
        "kubernetes",
    ] {
        assert!(devops.contains(term), "DevOps copy is missing: {term}");
    }

    let infra = visible_text(&article("infraestructura-y-networking")).to_lowercase();
    for term in [
        "ordenamiento de racks",
        "cableado estructurado",
        "puntos de acceso",
        "switches",
        "firewalls",
        "monitoreo",
        "cisco",
        "unifi",
        "palo alto",
        "huawei",
        "no certificaciones",
    ] {
        assert!(
            infra.contains(term),
            "Infraestructura y Networking copy is missing: {term}"
        );
    }

    let web = visible_text(&article("paginas-web")).to_lowercase();
    for term in [
        "html semántico",
        "responsivo",
        "rendimiento",
        "seo técnico",
        "ci/cd",
    ] {
        assert!(web.contains(term), "Páginas web copy is missing: {term}");
    }
    assert!(
        !web.contains("microservicios") && !web.contains("backend"),
        "Páginas web stays separate from backend applications"
    );

    let apps_article = article("aplicaciones");
    let apps = visible_text(&apps_article).to_lowercase();
    for term in [
        "backend",
        "interfaz",
        "api",
        "base de datos",
        "microservicios",
    ] {
        assert!(
            apps.contains(term),
            "Aplicaciones con backend copy is missing: {term}"
        );
    }
    let microservices = details_blocks(&apps_article)
        .into_iter()
        .find(|(summary, _)| summary.to_lowercase().contains("microservicios"))
        .expect("Microservicios is a visible clickable summary in Aplicaciones con backend");
    let micro_body = microservices.1.to_lowercase();
    for term in [
        "contratos",
        "propiedad de datos",
        "comunicación",
        "despliegue",
    ] {
        assert!(
            micro_body.contains(term),
            "Microservicios explanation is missing: {term}"
        );
    }

    let cloud = visible_text(&article("cloud-administracion")).to_lowercase();
    for term in ["google workspace", "microsoft 365", "servidores"] {
        assert!(
            cloud.contains(term),
            "Cloud & Administration copy is missing: {term}"
        );
    }
    let systems = visible_text(&article("sistemas")).to_lowercase();
    for term in ["windows", "macos", "linux", "servidores"] {
        assert!(
            systems.contains(term),
            "Systems Engineering copy is missing: {term}"
        );
    }
    let security = visible_text(&article("ciberseguridad")).to_lowercase();
    for term in ["seguridad", "accesos", "incidentes"] {
        assert!(
            security.contains(term),
            "Cybersecurity copy is missing: {term}"
        );
    }
}

#[test]
fn technology_items_are_clickable_disclosures_with_distinct_copy() {
    let html = dist_file("index.html");
    let technologies = section_html(&html, "tecnologias");
    let blocks = details_blocks(&technologies);
    let expected = [
        "Linux",
        "AWS",
        "Terraform",
        "Docker",
        "Kubernetes",
        "Microservicios",
        "CCNA",
        "PowerShell",
        "Python",
        "Odoo",
        "MCP",
        "Ansible",
        "Rust",
    ];
    assert_eq!(
        blocks.len(),
        expected.len(),
        "every technology item is an expandable disclosure"
    );
    let mut bodies = BTreeSet::new();
    for (name, (summary, body)) in expected.iter().zip(&blocks) {
        assert!(
            summary.contains(name),
            "technology summary names the item: {name}"
        );
        assert!(
            body.chars().count() >= 40,
            "technology disclosure reveals useful text: {name}"
        );
        assert!(
            bodies.insert(body.clone()),
            "technology disclosures have distinct copy: {name}"
        );
    }
    assert!(
        technologies.contains("class=\"tech-summary\"")
            && technologies.contains("class=\"tech-toggle\""),
        "technology disclosures expose a full-row summary and affordance"
    );
    assert!(
        !technologies.contains("<a "),
        "technology rows use native details instead of inert anchors"
    );
}

#[test]
fn decorative_marks_cover_technologies_badges_and_services_without_extra_noise() {
    let html = dist_file("index.html");

    let sprite_start = html
        .find("<svg class=\"mark-sprite\"")
        .expect("one inline symbol sprite ships with the page");
    assert_eq!(
        html.matches("<svg class=\"mark-sprite\"").count(),
        1,
        "the symbol sprite is included exactly once"
    );
    let sprite_end = sprite_start
        + html[sprite_start..]
            .find("</svg>")
            .expect("closed symbol sprite")
        + "</svg>".len();
    let sprite = &html[sprite_start..sprite_end];
    assert!(
        sprite.contains("aria-hidden=\"true\"") && sprite.contains("focusable=\"false\""),
        "the sprite itself is decorative"
    );
    assert_eq!(
        sprite.matches("<symbol ").count(),
        24,
        "the sprite holds 23 delivered marks plus the neutral fallback"
    );
    for forbidden in [
        "<text",
        "<title",
        "<script",
        "<img",
        " style=",
        "http://",
        "https://",
        "xlink:href",
    ] {
        assert!(
            !sprite.contains(forbidden),
            "sprite avoids forbidden or remote content: {forbidden}"
        );
    }
    let symbols = [
        "mark-linux",
        "mark-aws",
        "mark-terraform",
        "mark-docker",
        "mark-kubernetes",
        "mark-microservicios",
        "mark-ccna",
        "mark-powershell",
        "mark-python",
        "mark-odoo",
        "mark-mcp",
        "mark-ansible",
        "mark-rust",
        "mark-bash",
        "mark-github-actions",
        "mark-service-harness",
        "mark-service-devops",
        "mark-service-infraestructura",
        "mark-service-paginas-web",
        "mark-service-aplicaciones",
        "mark-service-cloud",
        "mark-service-sistemas",
        "mark-service-ciberseguridad",
    ];
    assert_eq!(symbols.len(), 23, "23 unique delivered marks");
    for symbol in symbols {
        assert!(
            sprite.contains(&format!("id=\"{symbol}\"")),
            "sprite defines {symbol}"
        );
    }
    assert!(sprite.contains("id=\"mark-neutral\""));
    assert!(
        !html.contains("href=\"#mark-neutral\""),
        "the default page uses only the 23 deliberate marks"
    );

    let technologies = section_html(&html, "tecnologias");
    let summaries = summary_blocks(&technologies);
    let expected_tech = [
        ("Linux", "mark-linux", false),
        ("AWS", "mark-aws", true),
        ("Terraform", "mark-terraform", false),
        ("Docker", "mark-docker", false),
        ("Kubernetes", "mark-kubernetes", false),
        ("Microservicios", "mark-microservicios", false),
        ("CCNA", "mark-ccna", false),
        ("PowerShell", "mark-powershell", false),
        ("Python", "mark-python", false),
        ("Odoo", "mark-odoo", true),
        ("MCP", "mark-mcp", false),
        ("Ansible", "mark-ansible", false),
        ("Rust", "mark-rust", false),
    ];
    assert_eq!(
        summaries.len(),
        expected_tech.len(),
        "all 13 technology summaries carry a mark"
    );
    for ((name, symbol, wide), summary) in expected_tech.iter().zip(&summaries) {
        assert!(
            visible_text(summary).contains(name),
            "technology label stays intact: {name}"
        );
        let svgs = attributes_of(summary, "<svg ");
        assert_eq!(svgs.len(), 1, "one decorative mark beside {name}");
        let svg = &svgs[0];
        let classes = attribute_value(svg, "class").expect("technology mark class");
        assert!(
            classes.split_whitespace().any(|class| class == "tech-mark"),
            "technology mark class for {name}"
        );
        assert_eq!(
            classes
                .split_whitespace()
                .any(|class| class == "tech-mark-wide"),
            *wide,
            "wide optical sizing matches {name}"
        );
        assert_eq!(attribute_value(svg, "aria-hidden").as_deref(), Some("true"));
        assert_eq!(attribute_value(svg, "focusable").as_deref(), Some("false"));
        assert!(!svg.contains("style="), "no inline style on {name}");
        let uses = attributes_of(summary, "<use ");
        assert_eq!(uses.len(), 1, "one local symbol reference for {name}");
        assert_eq!(
            attribute_value(&uses[0], "href").expect("symbol href"),
            format!("#{symbol}"),
            "symbol reference for {name}"
        );
        assert!(
            summary.find("<svg ").unwrap() < summary.find(&format!(">{name}<")).unwrap(),
            "mark sits visually before the label: {name}"
        );
        assert!(
            !summary.contains("<img") && !summary.contains("<text") && !summary.contains("<title"),
            "mark is inline vector only: {name}"
        );
    }

    let about = section_html(&html, "sobre-mi");
    let badges: Vec<String> = anchor_elements(&about)
        .into_iter()
        .filter(|anchor| {
            attribute_value(anchor, "class").is_some_and(|classes| {
                classes
                    .split_whitespace()
                    .any(|class| class == "about-badge")
            })
        })
        .collect();
    let expected_badges = [
        ("Bash", "mark-bash", false),
        ("Python", "mark-python", false),
        ("GitHub Actions", "mark-github-actions", false),
        ("Docker", "mark-docker", false),
        ("Kubernetes", "mark-kubernetes", false),
        ("AWS", "mark-aws", true),
        ("Terraform", "mark-terraform", false),
        ("Ansible", "mark-ansible", false),
        ("Rust", "mark-rust", false),
    ];
    assert_eq!(
        badges.len(),
        expected_badges.len(),
        "all 9 badges carry a mark"
    );
    for ((name, symbol, wide), badge) in expected_badges.iter().zip(&badges) {
        assert_eq!(
            attribute_value(badge, "href").as_deref(),
            Some("#tecnologias"),
            "badge link stays unchanged: {name}"
        );
        assert_eq!(
            visible_text(badge),
            *name,
            "badge keeps its visible label: {name}"
        );
        let svgs = attributes_of(badge, "<svg ");
        assert_eq!(svgs.len(), 1, "one decorative mark inside {name}");
        let svg = &svgs[0];
        let classes = attribute_value(svg, "class").expect("badge mark class");
        assert!(
            classes
                .split_whitespace()
                .any(|class| class == "badge-mark"),
            "badge mark class for {name}"
        );
        assert_eq!(
            classes
                .split_whitespace()
                .any(|class| class == "badge-mark-wide"),
            *wide,
            "wide optical sizing matches badge {name}"
        );
        assert_eq!(attribute_value(svg, "aria-hidden").as_deref(), Some("true"));
        assert_eq!(attribute_value(svg, "focusable").as_deref(), Some("false"));
        let uses = attributes_of(badge, "<use ");
        assert_eq!(uses.len(), 1, "one local symbol reference for badge {name}");
        assert_eq!(
            attribute_value(&uses[0], "href").expect("symbol href"),
            format!("#{symbol}"),
            "reuses the same brand symbol for badge {name}"
        );
        assert!(
            badge.find("<svg ").unwrap() < badge.find(name).unwrap(),
            "mark sits visually before the badge label: {name}"
        );
    }

    let services = section_html(&html, "especialidades");
    let articles = service_articles(&services);
    let expected_services = [
        (
            "harness",
            "Harness agénticos a medida para empresas",
            "mark-service-harness",
        ),
        ("devops", "DevOps", "mark-service-devops"),
        (
            "infraestructura-y-networking",
            "Infraestructura y Networking",
            "mark-service-infraestructura",
        ),
        ("paginas-web", "Páginas web", "mark-service-paginas-web"),
        (
            "aplicaciones",
            "Aplicaciones con backend",
            "mark-service-aplicaciones",
        ),
        (
            "cloud-administracion",
            "Cloud & Administration",
            "mark-service-cloud",
        ),
        ("sistemas", "Systems Engineering", "mark-service-sistemas"),
        (
            "ciberseguridad",
            "Cybersecurity",
            "mark-service-ciberseguridad",
        ),
    ];
    assert_eq!(
        articles.len(),
        expected_services.len(),
        "all 8 services carry a title mark"
    );
    for ((id, title, symbol), article) in expected_services.iter().zip(&articles) {
        let heading_start = article.find("<h3 ").expect("service heading");
        let heading_end = heading_start
            + article[heading_start..]
                .find("</h3>")
                .expect("closed service heading")
            + "</h3>".len();
        let heading = &article[heading_start..heading_end];
        assert!(
            heading.contains(&format!("id=\"{id}-title\"")),
            "service heading keeps its id: {id}"
        );
        let svgs = attributes_of(heading, "<svg ");
        assert_eq!(svgs.len(), 1, "one decorative pictogram beside {id}");
        let svg = &svgs[0];
        let classes = attribute_value(svg, "class").expect("service mark class");
        assert!(
            classes
                .split_whitespace()
                .any(|class| class == "service-mark"),
            "service mark class for {id}"
        );
        assert_eq!(attribute_value(svg, "aria-hidden").as_deref(), Some("true"));
        assert_eq!(attribute_value(svg, "focusable").as_deref(), Some("false"));
        assert!(!svg.contains("style="), "no inline style on {id}");
        let uses = attributes_of(heading, "<use ");
        assert_eq!(uses.len(), 1, "one local symbol reference for {id}");
        assert_eq!(
            attribute_value(&uses[0], "href").expect("symbol href"),
            format!("#{symbol}"),
            "service symbol reference for {id}"
        );
        assert_eq!(
            visible_text(heading),
            *title,
            "heading text stays exactly the approved title: {id}"
        );
        let icon_at = heading.find("<svg ").expect("service pictogram");
        let icon_end = heading.find("</svg>").expect("closed service pictogram");
        let title_at = heading
            .find("<span class=\"service-title-text\">")
            .expect("service title label");
        assert!(
            icon_at < icon_end && icon_end < title_at,
            "pictogram sits visually before the title text: {id}"
        );

        let row_summaries = summary_blocks(article);
        assert_eq!(row_summaries.len(), 3, "three capability rows remain: {id}");
        for row in &row_summaries {
            assert!(
                !row.contains("<svg ") && !row.contains("<use "),
                "capability rows gain no logos: {id}"
            );
        }
        assert_eq!(
            article.matches("<use ").count(),
            1,
            "only the service title carries a mark inside {id}"
        );
    }

    let all_uses = attributes_of(&html, "<use ");
    assert_eq!(
        all_uses.len(),
        30,
        "13 technology + 9 badge + 8 service placements"
    );
    let mut referenced = BTreeSet::new();
    for icon in &all_uses {
        let href = attribute_value(icon, "href").expect("icon href");
        let target = href.strip_prefix('#').expect("local symbol reference");
        assert!(
            symbols.contains(&target) || target == "mark-neutral",
            "symbol reference resolves inside the sprite: {href}"
        );
        referenced.insert(target.to_string());
    }
    assert_eq!(
        referenced.len(),
        23,
        "the 30 placements reuse 23 unique marks"
    );
}

#[test]
fn aws_mark_fills_its_canvas_and_keeps_glyphs_and_smile_separate() {
    let html = dist_file("index.html");
    let sprite_start = html
        .find("<svg class=\"mark-sprite\"")
        .expect("mark sprite is present");
    let sprite_end = sprite_start
        + html[sprite_start..]
            .find("</svg>")
            .expect("closed mark sprite")
        + "</svg>".len();
    let sprite = &html[sprite_start..sprite_end];
    let symbol_start = sprite
        .find("<symbol id=\"mark-aws\"")
        .expect("AWS symbol is present");
    let symbol_end = symbol_start
        + sprite[symbol_start..]
            .find("</symbol>")
            .expect("closed AWS symbol")
        + "</symbol>".len();
    let symbol = &sprite[symbol_start..symbol_end];

    assert_eq!(
        attribute_value(symbol, "viewBox").as_deref(),
        Some("0 0 32 20"),
        "AWS keeps the shared 32x20 sprite viewBox"
    );
    let group = attributes_of(symbol, "<g ")
        .into_iter()
        .next()
        .expect("AWS shares one stroked path group");
    assert_eq!(attribute_value(&group, "fill").as_deref(), Some("none"));
    assert_eq!(
        attribute_value(&group, "stroke").as_deref(),
        Some("currentColor"),
        "AWS ink follows the current text color in rest and hover states"
    );
    assert_eq!(
        attribute_value(&group, "stroke-linecap").as_deref(),
        Some("round")
    );
    assert_eq!(
        attribute_value(&group, "stroke-linejoin").as_deref(),
        Some("round")
    );
    let stroke_width: f64 = attribute_value(&group, "stroke-width")
        .expect("AWS stroke width")
        .parse()
        .expect("numeric AWS stroke width");
    assert!(
        (1.8..=2.2).contains(&stroke_width),
        "AWS line weight stays in family: {stroke_width}"
    );
    let half_stroke = stroke_width / 2.0;

    let paths: Vec<String> = attributes_of(symbol, "<path ")
        .into_iter()
        .filter_map(|path| attribute_value(&path, "d"))
        .collect();
    assert_eq!(
        paths.len(),
        5,
        "AWS keeps three glyph paths, one smile curve and one arrowhead"
    );
    let ink: Vec<SvgBounds> = paths
        .iter()
        .map(|path| svg_path_bounds(path).expand(half_stroke))
        .collect();
    for (index, bounds) in ink.iter().enumerate() {
        assert!(
            bounds.min_x >= 0.0
                && bounds.min_y >= 0.0
                && bounds.max_x <= 32.0
                && bounds.max_y <= 20.0,
            "AWS path {index} must stay fully inside the 32x20 viewBox: {bounds:?}"
        );
    }

    let word = ink[0].union(ink[1]).union(ink[2]);
    assert!(
        word.width() >= 27.0,
        "lowercase aws spans the marker instead of bunching up: {word:?}"
    );
    assert!(
        word.height() >= 7.8,
        "lowercase aws keeps a legible ink height at its rendered marker size: {word:?}"
    );
    assert!(
        word.min_y >= 3.5 && word.max_y <= 13.0,
        "word uses the upper band instead of wasting half the sprite: {word:?}"
    );
    let a_w_gap = ink[1].min_x - ink[0].max_x;
    let w_s_gap = ink[2].min_x - ink[1].max_x;
    assert!(
        a_w_gap >= 0.95,
        "a and w keep optical separation at rendered size: {a_w_gap:.3}"
    );
    assert!(
        w_s_gap >= 0.95,
        "w and s keep optical separation at rendered size: {w_s_gap:.3}"
    );

    let smile = ink[3].union(ink[4]);
    assert!(
        smile.min_x >= 2.0 && smile.max_x <= 31.0 && smile.min_y >= 13.0 && smile.max_y <= 19.0,
        "full smile and arrowhead bbox stays inside the viewBox with breathing room: {smile:?}"
    );
    let smile_clearance = smile.min_y - word.max_y;
    assert!(
        smile_clearance >= 1.0,
        "smile arrowhead clears the word instead of colliding with s: {smile_clearance:.3}"
    );

    let uses: Vec<usize> = html
        .match_indices("<use href=\"#mark-aws\">")
        .map(|(offset, _)| offset)
        .collect();
    assert_eq!(
        uses.len(),
        2,
        "AWS remains reused once in the badge list and once in technologies"
    );
    let mut badge_svg = None;
    let mut tech_svg = None;
    for at in uses {
        let svg_start = html[..at]
            .rfind("<svg ")
            .expect("AWS icon opens before use");
        let svg_end = svg_start + html[svg_start..].find('>').expect("closed AWS svg");
        let svg = html[svg_start..svg_end].to_string();
        let classes = attribute_value(&svg, "class").expect("AWS icon classes");
        if classes
            .split_whitespace()
            .any(|class| class == "badge-mark")
        {
            badge_svg = Some((classes, svg));
        } else if classes.split_whitespace().any(|class| class == "tech-mark") {
            tech_svg = Some((classes, svg));
        }
    }
    let (badge_classes, badge_svg) = badge_svg.expect("badge AWS mark");
    let (tech_classes, tech_svg) = tech_svg.expect("technology AWS mark");
    for (classes, svg) in [(&badge_classes, &badge_svg), (&tech_classes, &tech_svg)] {
        assert!(
            classes
                .split_whitespace()
                .any(|class| class == "tech-mark-wide")
                || classes
                    .split_whitespace()
                    .any(|class| class == "badge-mark-wide"),
            "AWS keeps its wide optical class: {classes}"
        );
        assert_eq!(
            attribute_value(svg, "viewBox").as_deref(),
            Some("0 0 32 20")
        );
        assert_eq!(attribute_value(svg, "aria-hidden").as_deref(), Some("true"));
        assert_eq!(attribute_value(svg, "focusable").as_deref(), Some("false"));
        assert!(!svg.contains("style="), "AWS icon has no inline style");
    }
    assert!(
        tech_classes
            .split_whitespace()
            .any(|class| class == "aws-wide"),
        "technology AWS opts into its wider physical allocation"
    );
    assert_eq!(attribute_value(&tech_svg, "width").as_deref(), Some("40"));
    assert_eq!(attribute_value(&tech_svg, "height").as_deref(), Some("25"));

    let css = dist_file("css/site.css");
    let badge_rule = css_rule_body(&css, ".badge-mark.badge-mark-wide");
    assert!(
        badge_rule.contains("width: 32px;") && badge_rule.contains("height: 20px;"),
        "badge AWS renders at 32x20 instead of compressing into 26x16: {badge_rule}"
    );
    let tech_rule = css_rule_body(&css, ".tech-mark.aws-wide");
    assert!(
        tech_rule.contains("width: 40px;") && tech_rule.contains("height: 25px;"),
        "technology AWS renders at 40x25 alongside its label: {tech_rule}"
    );
}

#[test]
fn about_photo_and_chips_are_actionable_with_accessible_names() {
    let html = dist_file("index.html");
    let ids = ids_in(&html);
    let about = section_html(&html, "sobre-mi");
    let anchors = attributes_of(&about, "<a ");

    let photo = anchors
        .iter()
        .find(|anchor| {
            attribute_value(anchor, "class")
                .is_some_and(|classes| classes.split_whitespace().any(|c| c == "about-avatar-link"))
        })
        .expect("the portrait is wrapped in a link");
    assert_eq!(attribute_value(photo, "href").as_deref(), Some(GITHUB));
    assert_eq!(attribute_value(photo, "target").as_deref(), Some("_blank"));
    let rel = attribute_value(photo, "rel").expect("photo link has rel");
    assert!(rel.contains("noopener") && rel.contains("noreferrer"));
    let label = attribute_value(photo, "aria-label").expect("photo link has an accessible name");
    assert!(
        label.contains("GitHub")
            && label.contains("Luis Fontecilla")
            && label.contains("@lufecito")
            && label.chars().count() >= 40,
        "photo link accessible name is descriptive: {label}"
    );
    assert!(
        about.contains("<a class=\"about-avatar-link\"")
            && about.contains(&format!("<img src=\"{AVATAR}\"")),
        "the local portrait itself is the clickable target"
    );

    let badges: Vec<String> = anchors
        .iter()
        .filter(|anchor| {
            attribute_value(anchor, "class")
                .is_some_and(|classes| classes.split_whitespace().any(|c| c == "about-badge"))
        })
        .cloned()
        .collect();
    let expected_badges = [
        "Bash",
        "Python",
        "GitHub Actions",
        "Docker",
        "Kubernetes",
        "AWS",
        "Terraform",
        "Ansible",
        "Rust",
    ];
    assert_eq!(
        badges.len(),
        expected_badges.len(),
        "every technical chip is an actionable link"
    );
    for (badge, name) in badges.iter().zip(expected_badges) {
        let href = attribute_value(badge, "href").expect("chip link has an href");
        let target = href
            .strip_prefix('#')
            .unwrap_or_else(|| panic!("chip links to an in-page section: {name} -> {href}"));
        assert!(ids.contains(target), "chip target exists: {name} -> {href}");
        assert!(
            visible_text(&about).contains(name) || badge.contains(name),
            "chip keeps its visible label: {name}"
        );
    }
}

#[test]
fn local_assets_exist_and_no_external_or_script_resources_are_used() {
    let html = dist_file("index.html");
    let dist = repo_root().join("dist");

    let mut local_references = Vec::new();
    for link in attributes_of(&html, "<link ") {
        let href = attribute_value(&link, "href").expect("link href");
        if attribute_value(&link, "rel").as_deref() == Some("canonical") {
            assert_eq!(
                href, CANONICAL,
                "canonical link points to the production domain"
            );
            continue;
        }
        local_references.push(href);
    }
    for image in attributes_of(&html, "<img ") {
        local_references.push(attribute_value(&image, "src").expect("img src"));
    }
    assert!(
        local_references.len() >= 4,
        "stylesheet, favicon, hero artwork and avatar are referenced"
    );
    for reference in &local_references {
        assert!(
            !reference.contains("://"),
            "local asset reference must be relative: {reference}"
        );
        assert!(
            !reference.starts_with('/'),
            "relative path must work from file://: {reference}"
        );
        assert!(
            !reference.contains(".."),
            "asset reference stays inside dist: {reference}"
        );
        assert!(
            dist.join(reference).is_file(),
            "referenced asset {reference} is missing from dist/"
        );
    }

    let lower = html.to_lowercase();
    assert!(!lower.contains("<script"), "no script elements are shipped");
    assert!(
        !lower.contains("javascript:"),
        "no javascript URLs are shipped"
    );
    assert!(
        !lower.contains("http://"),
        "no insecure absolute URLs are shipped"
    );
    assert!(!lower.contains("<iframe"), "no frames are embedded");
    assert!(!lower.contains("<form"), "no dead forms are shipped");
    for forbidden_attribute in [
        " onclick=",
        " onload=",
        " onerror=",
        " onmouseover=",
        " style=\"",
    ] {
        assert!(
            !lower.contains(forbidden_attribute),
            "inline handler or style found: {forbidden_attribute}"
        );
    }

    let css = dist_file("css/site.css");
    let css_lower = css.to_lowercase();
    assert!(
        !css_lower.contains("http://"),
        "CSS does not fetch insecure resources"
    );
    assert!(
        !css_lower.contains("https://"),
        "CSS does not fetch external resources"
    );
    assert!(
        !css_lower.contains("@import"),
        "CSS does not import external stylesheets"
    );
    assert!(
        !css_lower.contains("@font-face"),
        "no font files are downloaded"
    );
    assert!(
        css_lower.contains("prefers-reduced-motion: reduce"),
        "CSS respects reduced motion"
    );
    assert!(
        css_lower.contains(":focus-visible"),
        "CSS defines visible keyboard focus"
    );
    assert!(
        css_lower.contains("color-scheme: light;") && css_lower.contains("--bg: #ffffff"),
        "stylesheet declares a light color scheme on a white canvas"
    );
    assert!(
        css_lower.contains("--ink: #0b1f33")
            && css_lower.contains("background: var(--ink);")
            && css_lower.contains("color: #ffffff;"),
        "primary actions keep dark navy backgrounds with white labels"
    );
    assert!(
        !css_lower.contains("prefers-color-scheme"),
        "the light theme is not swapped by a dark color-scheme override"
    );
    for retired_effect in ["gradient(", "box-shadow", "backdrop-filter", "filter:"] {
        assert!(
            !css_lower.contains(retired_effect),
            "CSS avoids decorative effect: {retired_effect}"
        );
    }
    for retired_color in ["#080d14", "#111827", "#22d3ee", "#34d399", "#67e8f9"] {
        assert!(
            !css_lower.contains(retired_color),
            "dark prototype color {retired_color} is retired from CSS"
        );
    }

    let files = collect_tree(&dist);
    assert!(
        !files.keys().any(|name| name.ends_with(".js")),
        "no JavaScript files exist in dist/"
    );
    assert!(
        !files.keys().any(|name| name.contains(".map")),
        "no source maps exist in dist/"
    );
    assert!(
        files.keys().all(|name| !name.starts_with('_')),
        "no hosting configuration files yet"
    );
}

#[test]
fn hero_artwork_is_the_extracted_scene_with_a_content_only_viewbox() {
    let svg = dist_file("images/hero-network.svg");
    assert!(
        svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
        "standalone SVG document"
    );
    assert!(!svg.contains("<script"), "SVG contains no scripts");
    assert!(!svg.contains("<text"), "SVG contains no rendered text");
    assert!(!svg.contains("font-family"), "SVG does not depend on fonts");
    assert!(
        !svg.contains("href"),
        "SVG has no external or internal references"
    );
    assert!(
        !svg.contains("Luis"),
        "website copy is not baked into the artwork"
    );
    assert!(
        !svg.contains("Sobre mí"),
        "website copy is not baked into the artwork"
    );
    assert!(
        !svg.contains("Ingeniero"),
        "prototype copy is not baked into the artwork"
    );
    assert!(!svg.contains("topbar") && !svg.contains("headline") && !svg.contains("about-section"));
    let svg_lower = svg.to_lowercase();
    for retired_color in [
        "#080d14", "#06131f", "#05111b", "#22d3ee", "#34d399", "#67e8f9",
    ] {
        assert!(
            !svg_lower.contains(retired_color),
            "hero artwork no longer paints the dark prototype color {retired_color}"
        );
    }
    assert!(
        svg_lower.contains("#0b1f33") && svg.contains("fill=\"#FFFFFF\""),
        "hero artwork uses navy ink with restrained white fills for the light canvas"
    );
    assert!(
        svg.contains("role=\"img\"")
            && svg.contains("aria-labelledby=\"heroSceneTitle heroSceneDesc\"")
    );
    assert!(
        svg.contains("<title id=\"heroSceneTitle\">")
            && svg.contains("<desc id=\"heroSceneDesc\">")
    );

    for required_id in [
        "hero-network-scene",
        "scene-guides",
        "circuit-routes",
        "satellite-shield",
        "satellite-terminal",
        "satellite-servers",
        "satellite-network",
        "central-stack",
        "plate-bottom",
        "plate-middle",
        "plate-top",
        "cloud-hologram",
        "pulse-points",
    ] {
        assert!(
            svg.contains(&format!("id=\"{required_id}\"")),
            "artwork is missing group '{required_id}'"
        );
    }

    let mut references = Vec::new();
    let mut rest = svg.as_str();
    while let Some(offset) = rest.find("url(#") {
        let after = &rest[offset + 5..];
        let end = after.find(')').expect("closed url reference");
        references.push(after[..end].to_string());
        rest = &after[end..];
    }
    assert!(
        references.len() >= 20,
        "scene uses its gradients, pattern and mask: {}",
        references.len()
    );
    for reference in &references {
        assert!(
            svg.contains(&format!("id=\"{reference}\"")),
            "url(#{reference}) does not resolve inside the extracted SVG"
        );
    }

    assert_geometry_inside_viewbox(&svg, 724.0, 124.0, 792.0, 700.0);
}

fn assert_geometry_inside_viewbox(svg: &str, min_x: f64, min_y: f64, width: f64, height: f64) {
    let view_box = attribute_value(svg, "viewBox").expect("viewBox attribute");
    assert_eq!(view_box, format!("{min_x} {min_y} {width} {height}"));
    let max_x = min_x + width;
    let max_y = min_y + height;

    // Elements in a local coordinate system (transformed groups, pattern tiles,
    // masks and definitions) are intentionally outside the viewBox coordinates.
    let mut skipped_scopes: Vec<bool> = Vec::new();
    let mut in_defs = false;
    let mut rest = svg;
    while let Some(offset) = rest.find('<') {
        let tag_rest = &rest[offset + 1..];
        let end = tag_rest.find('>').expect("closed SVG tag");
        let tag = &tag_rest[..end].trim_end_matches('/').trim();
        rest = &tag_rest[end + 1..];

        if let Some(closing) = tag.strip_prefix('/') {
            let name = closing.split_whitespace().next().unwrap_or("");
            match name {
                "defs" => in_defs = false,
                "g" | "pattern" | "mask" => {
                    skipped_scopes.pop();
                }
                _ => {}
            }
            continue;
        }

        let name = tag.split_whitespace().next().unwrap_or("");
        if name == "defs" {
            in_defs = true;
            continue;
        }
        let local_coordinates = attribute_value(tag, "transform").is_some();
        let skipped = in_defs || skipped_scopes.iter().any(|scope| *scope);
        if !skipped && !local_coordinates {
            let number = |key: &str| -> Option<f64> {
                attribute_value(tag, key).and_then(|value| value.parse::<f64>().ok())
            };
            match name {
                "rect" => {
                    if let (Some(x), Some(y), Some(w), Some(h)) =
                        (number("x"), number("y"), number("width"), number("height"))
                    {
                        assert!(
                            x >= min_x && y >= min_y && x + w <= max_x && y + h <= max_y,
                            "rect outside viewBox: x={x} y={y} w={w} h={h}"
                        );
                    }
                }
                "circle" => {
                    if let (Some(cx), Some(cy)) = (number("cx"), number("cy")) {
                        assert!(
                            cx >= min_x && cx <= max_x && cy >= min_y && cy <= max_y,
                            "circle outside viewBox: cx={cx} cy={cy}"
                        );
                    }
                }
                "ellipse" => {
                    if let (Some(cx), Some(cy), Some(rx), Some(ry)) =
                        (number("cx"), number("cy"), number("rx"), number("ry"))
                    {
                        assert!(
                            cx - rx >= min_x
                                && cx + rx <= max_x
                                && cy - ry >= min_y
                                && cy + ry <= max_y,
                            "ellipse outside viewBox: cx={cx} cy={cy} rx={rx} ry={ry}"
                        );
                    }
                }
                "line" => {
                    if let (Some(x1), Some(y1), Some(x2), Some(y2)) =
                        (number("x1"), number("y1"), number("x2"), number("y2"))
                    {
                        assert!(
                            x1 >= min_x
                                && x2 >= min_x
                                && x1 <= max_x
                                && x2 <= max_x
                                && y1 >= min_y
                                && y2 >= min_y
                                && y1 <= max_y
                                && y2 <= max_y,
                            "line outside viewBox: ({x1},{y1})-({x2},{y2})"
                        );
                    }
                }
                "polygon" | "polyline" => {
                    if let Some(points) = attribute_value(tag, "points") {
                        let values: Vec<f64> = points
                            .split(|c: char| c == ',' || c.is_whitespace())
                            .filter(|value| !value.is_empty())
                            .map(|value| value.parse::<f64>().expect("numeric point"))
                            .collect();
                        assert_eq!(values.len() % 2, 0, "polygon has coordinate pairs");
                        for pair in values.chunks(2) {
                            assert!(
                                pair[0] >= min_x
                                    && pair[0] <= max_x
                                    && pair[1] >= min_y
                                    && pair[1] <= max_y,
                                "polygon point outside viewBox: ({}, {})",
                                pair[0],
                                pair[1]
                            );
                        }
                    }
                }
                _ => {}
            }
        }

        match name {
            "g" => skipped_scopes.push(local_coordinates),
            "pattern" | "mask" => skipped_scopes.push(true),
            _ => {}
        }
    }
    assert!(
        skipped_scopes.is_empty(),
        "every SVG group, pattern and mask is closed"
    );
}

#[test]
fn favicon_is_a_font_independent_lf_monogram() {
    let svg = dist_file("icons/favicon.svg");
    assert!(
        svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
        "standalone SVG document"
    );
    assert!(svg.contains("viewBox=\"0 0 64 64\""));
    assert!(
        svg.contains("fill=\"#0B1F33\"")
            && svg.contains("stroke=\"#FFFFFF\"")
            && !svg.contains("#22D3EE"),
        "favicon is a navy tile with a white LF. mark"
    );
    assert!(
        svg.contains("<title id=\"faviconTitle\">LF.</title>"),
        "favicon has an accessible title"
    );
    assert!(
        svg.contains("aria-labelledby=\"faviconTitle\""),
        "favicon title is wired to its accessible name"
    );
    assert!(
        !svg.contains("<text"),
        "favicon does not depend on installed fonts"
    );
    assert!(!svg.contains("<script") && !svg.contains("href"));
}

#[test]
fn sitemap_and_robots_point_to_the_canonical_domain() {
    let sitemap = dist_file("sitemap.xml");
    assert_eq!(
        sitemap,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n\
  <url>\n\
    <loc>https://luisfontecilla.cl/</loc>\n\
  </url>\n\
</urlset>\n"
    );
    let robots = dist_file("robots.txt");
    assert_eq!(
        robots,
        "User-agent: *\nAllow: /\n\nSitemap: https://luisfontecilla.cl/sitemap.xml\n"
    );
}

// ---------------------------------------------------------------------------
// Public output: approved copy and honesty constraints
// ---------------------------------------------------------------------------

#[test]
fn experience_timeline_lists_linkedin_roles_with_supported_evidence() {
    let html = dist_file("index.html");
    let experience = section_html(&html, "experiencia");
    let entries: Vec<&str> = experience
        .split("<li class=\"career-entry\">")
        .skip(1)
        .map(|chunk| chunk.split("</li>").next().unwrap_or(chunk))
        .collect();
    assert_eq!(
        entries.len(),
        5,
        "the timeline renders the verified roles, including Fontecilla Telecom E.I.R.L."
    );

    let expected = [
        (
            "Grupo de Soporte Informático Optima Tech SpA",
            "Network & Infrastructure Engineer",
            "junio de 2026 – actualidad",
            "Gran Santiago, Chile",
        ),
        (
            "Telefónica Chile S.A.",
            "Especialista Técnico Senior",
            "abril de 2023 – marzo de 2026",
            "Región Metropolitana de Santiago, Chile",
        ),
        (
            "Zener Austral Ltda.",
            "Técnico Servicios Privados",
            "diciembre de 2020 – marzo de 2023",
            "Región Metropolitana de Santiago, Chile",
        ),
        (
            "Fontecilla Telecom E.I.R.L.",
            "Fundador",
            "noviembre de 2019 – noviembre de 2020",
            "",
        ),
        (
            "Mi Fibra / Makronet",
            "Técnico de redes",
            "junio de 2018 – noviembre de 2019",
            "Gran Santiago, Chile",
        ),
    ];
    for (entry, (company, role, period, place)) in entries.iter().zip(expected) {
        let entry_text = visible_text(entry);
        assert!(
            entry.contains(&format!("<p class=\"career-company\">{company}</p>")),
            "timeline entry keeps the exact company display name '{company}': {entry}"
        );
        for fact in [company, role, period, place] {
            assert!(
                entry_text.contains(fact),
                "timeline entry is missing '{fact}': {entry_text}"
            );
        }
        assert!(
            entry.contains("<time datetime="),
            "timeline period uses semantic time elements: {entry}"
        );
        assert!(
            !entry.contains("<button"),
            "dates are not turned into controls: {entry}"
        );
    }

    assert!(
        experience.contains("class=\"career-timeline\""),
        "the roles use a dedicated timeline list"
    );
    assert!(
        experience.contains("aria-label=\"Trayectoria profesional\""),
        "the timeline is labelled for assistive technology"
    );
    assert!(
        experience.contains("id=\"rol-actual\"") && experience.contains("href=\"#rol-actual\""),
        "the current-role entry links to its detailed responsibilities"
    );

    let zener = visible_text(entries[2]);
    assert!(
        zener.contains(
            "Soporte técnico en terreno, instalación y reparación de redes FTTx y soporte técnico de cobre para empresas."
        ),
        "ZENER evidence is limited to the supplied duties: {zener}"
    );
    let fontecilla_telecom = visible_text(entries[3]);
    assert!(
        fontecilla_telecom.contains(
            "Cableado estructurado, CCTV, fibra óptica e instalación y mantenimiento de redes LAN privadas."
        ),
        "Fontecilla Telecom evidence is limited to the supplied founder duties: {fontecilla_telecom}"
    );
    let mi_fibra = visible_text(entries[4]);
    assert!(
        mi_fibra.contains("Soporte técnico en MiFibra/Makronet."),
        "Mi Fibra evidence is limited to the supplied duty: {mi_fibra}"
    );
    assert!(
        !entries[1].contains("career-note"),
        "Telefónica has no invented responsibilities"
    );
    let css = dist_file("css/site.css");
    let company_rule = css_rule_body(&css, ".career-company {");
    assert!(
        !company_rule.contains("text-transform: uppercase"),
        "timeline company names keep their exact case: {company_rule}"
    );
    assert!(
        !entries[0].contains("career-note"),
        "the current-role details stay in the existing role card"
    );

    let linkedin_links: Vec<String> = attributes_of(&experience, "<a ")
        .into_iter()
        .filter(|anchor| attribute_value(anchor, "href").as_deref() == Some(LINKEDIN))
        .collect();
    assert_eq!(
        linkedin_links.len(),
        1,
        "the timeline links once to the actual LinkedIn profile"
    );
    let linkedin_link = &linkedin_links[0];
    assert_eq!(
        attribute_value(linkedin_link, "target").as_deref(),
        Some("_blank")
    );
    let rel = attribute_value(linkedin_link, "rel").expect("timeline LinkedIn link has rel");
    assert!(rel.contains("noopener") && rel.contains("noreferrer"));
    assert!(
        visible_text(&experience).contains("Ver trayectoria en LinkedIn"),
        "the timeline link is named for visitors"
    );

    let head = &html[..html.find("</head>").expect("closed head")];
    let description = attribute_value(
        &attributes_of(head, "<meta name=\"description\"")
            .into_iter()
            .next()
            .expect("meta description"),
        "content",
    )
    .expect("description content");
    assert!(
        description.contains("desde 2018"),
        "metadata uses the verified start year: {description}"
    );
    assert!(
        !description.to_lowercase().contains("nueve"),
        "metadata drops the nine-year claim: {description}"
    );

    let lowered = html.to_lowercase();
    assert!(
        !lowered.contains("gmail"),
        "no personal Gmail address is published"
    );
    assert!(
        !lowered.contains(".pdf") && !lowered.contains("profile-1"),
        "the LinkedIn export is not published or linked"
    );
    assert!(
        !lowered.contains("más de nueve años") && !lowered.contains("nueve años de experiencia"),
        "no nine-year tenure claim remains"
    );
}

#[test]
fn approved_copy_is_present_verbatim() {
    let html = dist_file("index.html");
    let text = visible_text(&html);
    for required in [
        "Luis Fontecilla.",
        "Ingeniero en Optima Tech",
        "Mantengo redes y sistemas en funcionamiento, resuelvo incidentes y hoy profundizo mi trabajo en automatización, contenedores y nube.",
        "Ver trayectoria",
        "Conversemos",
        "GitHub",
        "LinkedIn",
        "Santiago, Chile",
        "Sobre mí",
        "Experiencia",
        "Especialidades",
        "Tecnologías",
        "Trabajo como Ingeniero en Optima Tech.",
        "Gestiono entornos de distintos clientes, desde sus redes y servidores hasta sus plataformas en la nube.",
        "Trabajo en redes e infraestructura desde 2018. A lo largo de mi trayectoria he dado soporte técnico en terreno, instalado y reparado redes FTTx y atendido incidentes de conectividad, con foco en el diagnóstico de fallas y la continuidad operativa. Hoy pongo el foco en la automatización, los contenedores, DevOps y la nube.",
        "En este sitio reúno las áreas en las que trabajo, lo que hago día a día en Optima Tech y las formas de contactarme.",
        "En Optima Tech trabajo como Ingeniero para distintos clientes. Administro consolas Google y Microsoft, mantengo equipos y servidores, despliego sitios web y automatizo procesos; además me hago cargo de la infraestructura de red y de la ciberseguridad.",
        "Cloud & Administration",
        "Systems Engineering",
        "Cybersecurity",
        "Infraestructura y Networking",
        "Páginas web",
        "Aplicaciones con backend",
        "DevOps",
        "Ordenamiento de racks, cableado estructurado, puntos de acceso, switches, firewalls y monitoreo.",
        "Somos una empresa de Outsourcing TI en Chile",
        "La mención de estas tecnologías no acredita nivel de dominio ni certificación formal.",
        "Mención en el perfil; no equivale a certificación formal.",
        "Escríbeme por WhatsApp",
        "Hola, soy Luis Fontecilla",
        "Harness agénticos a medida para empresas",
    ] {
        assert!(
            text.contains(required),
            "visible copy is missing: {required}"
        );
    }

    assert!(
        !text.contains("Tecnología al servicio de las empresas"),
        "the retired about heading is absent from visible copy"
    );

    let experience = section_html(&html, "experiencia");
    assert!(
        experience
            .contains("<p class=\"role-company\">Somos una empresa de Outsourcing TI en Chile</p>"),
        "the company context is the approved first-person sentence in #experiencia"
    );
    assert!(
        !text.contains("Optima Tech es una empresa de outsourcing TI en Chile."),
        "the previous third-person company sentence is absent from visible output"
    );

    for (name, area) in [
        ("Linux", "Sistemas operativos y servidores"),
        ("AWS", "Nube"),
        ("Terraform", "Infraestructura como código"),
        ("Docker", "Contenedores"),
        ("Kubernetes", "Orquestación de contenedores"),
        ("CCNA", "Redes"),
        ("PowerShell", "Automatización y administración"),
        ("Python", "Desarrollo y automatización"),
        ("Odoo", "Plataforma de gestión y desarrollo"),
        ("MCP", "Tecnología emergente"),
        ("Ansible", "Gestión de configuración y automatización"),
        ("Rust", "Desarrollo de sistemas"),
    ] {
        assert!(text.contains(name), "technology missing: {name}");
        assert!(text.contains(area), "technology area missing: {area}");
    }

    for responsibility in [
        "Administración de consolas Google y Microsoft.",
        "Optimización y mantenimiento de equipos Windows, macOS y Linux.",
        "Administración de servidores.",
        "Desarrollo y despliegue de páginas web con CI/CD.",
        "Infraestructura de red.",
        "Ciberseguridad.",
    ] {
        assert!(
            text.contains(responsibility),
            "responsibility missing: {responsibility}"
        );
    }
    assert!(
        !text.contains("CI/CD y despliegue"),
        "redundant CI/CD wording is removed"
    );
}

#[test]
fn unverified_or_out_of_scope_content_is_not_advertised() {
    let html = dist_file("index.html");
    let text = visible_text(&html);
    let lowered = text.to_lowercase();
    let vocabulary = words(&text);

    for forbidden_word in [
        "cv",
        "proyecto",
        "proyectos",
        "blog",
        "descargar",
        "estudios",
        "formación",
    ] {
        assert!(
            !vocabulary.contains(forbidden_word),
            "visible text must not advertise or mention '{forbidden_word}'"
        );
    }
    for forbidden_phrase in [
        "ingeniero ti senior",
        "próximamente",
        "proximamente",
        "coming soon",
        "proyectos destacados",
        "casos de éxito",
        "+10 años",
        "más de diez años",
        "más de 10 años",
        "diez años de experiencia",
        "+450",
        "+200",
        "30 ubicaciones",
        "certificación ccna",
        "certificado ccna",
        "descargar cv",
        "modo claro",
        "más de nueve años",
        "más de 9 años",
        "nueve años",
        "power bi",
        "azure",
    ] {
        assert!(
            !lowered.contains(forbidden_phrase),
            "forbidden phrase found: {forbidden_phrase}"
        );
    }
    assert!(
        lowered.contains("trabajo en redes e infraestructura desde 2018"),
        "experience is anchored to the verifiable start year instead of a nine-year claim"
    );

    assert!(!lowered.contains('%'), "no skill percentages are shown");
    assert!(!html.contains("<progress"), "no progress bars are shown");

    let mailtos: Vec<String> = attributes_of(&html, "<a ")
        .into_iter()
        .filter_map(|anchor| attribute_value(&anchor, "href"))
        .filter(|href| href.starts_with("mailto:"))
        .collect();
    assert_eq!(
        mailtos,
        vec![format!("mailto:{OPTIMA_EMAIL}")],
        "only the owner-specified Optima Tech address is linked"
    );
    let scrubbed = text.replace(OPTIMA_EMAIL, "").replace("@lufecito", "");
    assert!(
        !scrubbed.contains('@'),
        "no other contact address or handle is published"
    );

    let images = attributes_of(&html, "<img ");
    assert_eq!(
        images.len(),
        2,
        "only the hero artwork and the GitHub avatar are images"
    );
    let hero = images
        .iter()
        .find(|image| attribute_value(image, "src").as_deref() == Some("images/hero-network.svg"))
        .expect("hero artwork is present");
    assert!(
        attribute_value(hero, "alt").is_some_and(|alt| alt.len() > 40),
        "hero artwork has descriptive alt text"
    );
    let avatar = images
        .iter()
        .find(|image| attribute_value(image, "src").as_deref() == Some(AVATAR))
        .expect("local GitHub avatar is present");
    assert!(
        attribute_value(avatar, "alt").is_some_and(|alt| alt.len() > 30),
        "avatar has descriptive alt text"
    );
}

#[test]
fn about_signature_keeps_natural_spacing_without_dividers() {
    let css = dist_file("css/site.css");
    let signature = css_rule_body(&css, ".about-signature {");
    assert!(
        !signature.contains("border-top"),
        "the divider above the focus copy is gone: {signature}"
    );
    assert!(
        !signature.contains("border-bottom"),
        "the signature band does not draw a line under the badges: {signature}"
    );
    assert!(
        !signature.contains("padding-top") && !signature.contains("padding-block"),
        "no orphaned top padding remains after removing the divider: {signature}"
    );
    assert!(
        signature.contains("padding-bottom: clamp(22px, 3vw, 30px);")
            && signature.contains("margin-top: clamp(30px, 4vw, 46px);"),
        "signature spacing reads naturally without the removed line: {signature}"
    );
    let author = css_rule_body(&css, ".about-author {");
    assert!(
        !author.contains("margin-top"),
        "the author lockup no longer offsets itself from a removed label: {author}"
    );
    let divider = css_rule_body(&css, ".section::before {");
    assert!(
        divider.contains("height: 1px;") && divider.contains("background: var(--line);"),
        "the section separator before Experiencia remains the single line: {divider}"
    );
    let channels = css_rule_body(&css, ".channel-card {");
    assert!(
        channels.contains("padding: 20px 0;"),
        "contact channel rows keep their natural row padding without kickers: {channels}"
    );
}

#[test]
fn headings_and_heading_labels_use_the_aptos_first_stack() {
    let css = dist_file("css/site.css");
    let expected_token = "--font-heading: \"Aptos\", \"Noto Sans\", \"Segoe UI\", system-ui, -apple-system, \"Helvetica Neue\", Arial, \"Liberation Sans\", sans-serif;";
    assert!(
        css.contains(expected_token),
        "heading token declares Aptos first with local fallbacks and no download"
    );
    for selector in [
        "h1,\nh2,\nh3,\nh4 {",
        ".hero-title {",
        ".about-greeting {",
        ".career-company {",
        ".role-list-title {",
    ] {
        let rule = css_rule_body(&css, selector);
        assert!(
            rule.contains("font-family: var(--font-heading);"),
            "heading or heading-like label uses the Aptos-first stack: {selector}: {rule}"
        );
    }
    for selector in [
        "h1,\nh2,\nh3,\nh4 {",
        ".hero-title {",
        ".section-title {",
        ".about-greeting {",
        ".about-badge {",
        ".career-company {",
        ".career-role {",
        ".role-title {",
        ".role-list-title {",
        ".service-title {",
        ".tech-name {",
        ".service-parts .tech-name {",
        ".channel-title {",
    ] {
        let rule = css_rule_body(&css, selector);
        assert!(
            rule.contains("letter-spacing: normal;"),
            "titles and labels read with natural tracking at every viewport: {selector}: {rule}"
        );
    }
    for (selector, token) in [
        (".brand-mark {", "var(--font-display)"),
        (".whatsapp-button {", "var(--font-display)"),
        (".button {", "var(--font-body)"),
        (".tech-name {", "var(--font-mono)"),
        (".about-badge {", "var(--font-mono)"),
        (".about-handle {", "var(--font-mono)"),
        (".career-period {", "var(--font-mono)"),
    ] {
        let rule = css_rule_body(&css, selector);
        assert!(
            rule.contains(&format!("font-family: {token};")),
            "non-title typography stays on its established stack: {selector}: {rule}"
        );
    }
    let body = css_rule_body(&css, "body {");
    assert!(
        body.contains("font-family: var(--font-body);"),
        "running text keeps the body stack"
    );
}

#[test]
fn ansible_and_rust_are_listed_with_scope_and_reused_local_marks() {
    let html = dist_file("index.html");
    let technologies = section_html(&html, "tecnologias");
    let blocks = details_blocks(&technologies);
    assert_eq!(
        blocks.len(),
        13,
        "the full disclosure list adds Ansible and Rust without removing prior technologies"
    );
    let (ansible_summary, ansible_body) = blocks
        .iter()
        .find(|(summary, _)| summary.contains("Ansible"))
        .cloned()
        .expect("Ansible disclosure present");
    assert!(ansible_summary.contains("Ansible"));
    let ansible_lower = ansible_body.to_lowercase();
    for term in ["configuración", "automatiz", "inventario", "playbook"] {
        assert!(
            ansible_lower.contains(term),
            "Ansible disclosure explains scope with {term}: {ansible_body}"
        );
    }
    assert!(ansible_body.chars().count() >= 40);

    let (rust_summary, rust_body) = blocks
        .iter()
        .find(|(summary, _)| summary.contains("Rust"))
        .cloned()
        .expect("Rust disclosure present");
    assert!(rust_summary.contains("Rust"));
    let rust_lower = rust_body.to_lowercase();
    for term in ["rust", "constructor", "toml", "plantilla", "html"] {
        assert!(
            rust_lower.contains(term),
            "Rust disclosure explains its concrete use on this site with {term}: {rust_body}"
        );
    }
    assert!(rust_body.chars().count() >= 40);

    let about = section_html(&html, "sobre-mi");
    let badge_names: Vec<String> = anchor_elements(&about)
        .into_iter()
        .filter(|anchor| {
            attribute_value(anchor, "class")
                .is_some_and(|classes| classes.split_whitespace().any(|c| c == "about-badge"))
        })
        .map(|anchor| visible_text(&anchor))
        .collect();
    assert_eq!(
        badge_names,
        vec![
            "Bash",
            "Python",
            "GitHub Actions",
            "Docker",
            "Kubernetes",
            "AWS",
            "Terraform",
            "Ansible",
            "Rust",
        ],
        "the badge row appends Ansible and Rust after the seven prior badges"
    );

    let sprite_start = html
        .find("<svg class=\"mark-sprite\"")
        .expect("inline sprite present");
    let sprite = &html[sprite_start..sprite_start + html[sprite_start..].find("</svg>").unwrap()];
    let symbol = |name: &str| -> String {
        let marker = format!("<symbol id=\"{name}\"");
        let start = sprite
            .find(&marker)
            .unwrap_or_else(|| panic!("missing sprite symbol {name}"));
        let rest = &sprite[start..];
        let end = rest.find("</symbol>").expect("closed symbol") + "</symbol>".len();
        rest[..end].to_string()
    };
    for (name, needs_circle) in [("mark-ansible", true), ("mark-rust", true)] {
        let markup = symbol(name);
        assert!(
            markup.contains("stroke=\"currentColor\"") && markup.contains("<path"),
            "new mark is a monochrome inline vector: {name}"
        );
        assert!(
            !needs_circle || markup.contains("<circle"),
            "new mark keeps its circular/gear body: {name}"
        );
        for forbidden in [
            "<text",
            "<img",
            "style=",
            "http://",
            "https://",
            "xlink:href",
        ] {
            assert!(
                !markup.contains(forbidden),
                "new mark avoids {forbidden}: {name}"
            );
        }
    }
    let uses: Vec<String> = attributes_of(&html, "<use ")
        .into_iter()
        .filter_map(|tag| attribute_value(&tag, "href"))
        .collect();
    for (symbol_name, label) in [("#mark-ansible", "Ansible"), ("#mark-rust", "Rust")] {
        assert_eq!(
            uses.iter().filter(|href| *href == symbol_name).count(),
            2,
            "{label} mark is reused by its badge and full technology disclosure"
        );
    }
}

// ---------------------------------------------------------------------------
// Generator behaviour through its CLI
// ---------------------------------------------------------------------------

#[test]
fn generated_output_matches_checked_in_dist_and_is_deterministic() {
    let root = repo_root();
    let first = TempDir::new("repro-a");
    let second = TempDir::new("repro-b");
    let root_arg = root.to_string_lossy().to_string();

    for output in [first.path(), second.path()] {
        let output_arg = output.to_string_lossy().to_string();
        let result = run_site(&["--root", &root_arg, "--output", &output_arg]);
        assert_eq!(
            result.status.code(),
            Some(0),
            "stderr: {}",
            stderr_of(&result)
        );
        assert_eq!(
            stdout_of(&result),
            format!("site: generated {}\n", output.display()),
            "success message names the output directory"
        );
        assert_eq!(
            stderr_of(&result),
            "",
            "successful builds are quiet on stderr"
        );
    }

    let generated_first = collect_tree(first.path());
    let generated_second = collect_tree(second.path());
    let checked_in = collect_tree(&root.join("dist"));
    assert_eq!(
        generated_first, generated_second,
        "two builds are byte-identical"
    );
    assert_eq!(
        generated_first, checked_in,
        "checked-in dist/ matches a fresh build; regenerate dist instead of editing it by hand"
    );
}

#[test]
fn generator_preserves_unrelated_files_in_the_output_directory() {
    let root = repo_root();
    let output = TempDir::new("preserve");
    fs::write(output.path().join("keep.txt"), "no borrar").expect("seed unrelated file");
    fs::create_dir_all(output.path().join("css")).expect("seed css directory");
    fs::write(output.path().join("css/legacy.css"), "/* older */").expect("seed unrelated css");

    let result = run_site(&[
        "--root",
        &root.to_string_lossy(),
        "--output",
        &output.path().to_string_lossy(),
    ]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&result)
    );

    assert_eq!(read(&output.path().join("keep.txt")), "no borrar");
    assert_eq!(read(&output.path().join("css/legacy.css")), "/* older */");
    assert!(output.path().join("index.html").is_file());
    assert_eq!(
        read(&output.path().join("css/site.css")),
        dist_file("css/site.css")
    );
}

#[test]
fn generator_escapes_content_before_inserting_it_into_html() {
    let fixture = TempDir::new("escape-root");
    copy_fixture_root(fixture.path());
    let content_path = fixture.path().join("content/site.toml");
    let content = read(&content_path);
    let replacement = "location = \"Santiago, <script>alert(\\\"x\\\")</script> & Co\"";
    assert!(
        content.contains("location = \"Santiago, Chile\""),
        "fixture has the location value"
    );
    fs::write(
        &content_path,
        content.replace("location = \"Santiago, Chile\"", replacement),
    )
    .expect("write fixture");

    let output = fixture.path().join("out");
    let result = run_site(&[
        "--root",
        &fixture.path().to_string_lossy(),
        "--output",
        &output.to_string_lossy(),
    ]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&result)
    );

    let html = read(&output.join("index.html"));
    let escaped = "Santiago, &lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; Co";
    assert!(html.contains(escaped), "dynamic values are HTML-escaped");
    assert!(
        !html.contains("Santiago, <script>alert"),
        "raw injected markup never reaches the output"
    );
    assert!(
        !html.contains("<script>alert"),
        "no injected script element is emitted"
    );
}

#[test]
fn generator_escapes_optional_service_and_technology_fields() {
    let fixture = TempDir::new("optional-escape-root");
    copy_fixture_root(fixture.path());
    let content_path = fixture.path().join("content/site.toml");
    let mut content = read(&content_path);
    for (from, to) in [
        (
            "cta = \"Conversemos sobre tu equipo\"",
            "cta = \"Conversemos <script>alert(1)</script>\"",
        ),
        (
            "area = \"Nube\"",
            "area = \"Nube <script>alert(2)</script>\"",
        ),
        (
            "Sistema operativo base para servidores, contenedores y automatización.",
            "Sistema <script>alert(3)</script> operativo",
        ),
    ] {
        assert!(content.contains(from), "fixture has the value to replace");
        fs::write(&content_path, content.replace(from, to)).expect("write fixture");
        content = read(&content_path);
        assert!(content.contains(to), "fixture replacement persisted");
    }

    let output = fixture.path().join("out");
    let result = run_site(&[
        "--root",
        &fixture.path().to_string_lossy(),
        "--output",
        &output.to_string_lossy(),
    ]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stderr: {}",
        stderr_of(&result)
    );
    let html = read(&output.join("index.html"));
    assert!(
        !html.contains("<script>alert"),
        "injected script elements never reach the output"
    );
    for escaped in [
        "Conversemos &lt;script&gt;alert(1)&lt;/script&gt;",
        "Nube &lt;script&gt;alert(2)&lt;/script&gt;",
        "Sistema &lt;script&gt;alert(3)&lt;/script&gt; operativo",
    ] {
        assert!(
            html.contains(escaped),
            "optional field is escaped: {escaped}"
        );
    }
}

#[test]
fn generator_renders_prior_toml_without_blank_controls() {
    let fixture = TempDir::new("legacy-root");
    copy_fixture_root(fixture.path());
    let legacy = r#"[site]
base_url = "https://luisfontecilla.cl"
lang = "es-CL"
title = "Luis Fontecilla — Ingeniero en Optima Tech"
description = "Descripción de prueba del portafolio."
author = "Luis Fontecilla"

[profile]
first_name = "Luis"
last_name = "Fontecilla"
role = "Ingeniero en Optima Tech"
tagline = "Redes, Linux y cloud · Santiago, Chile"
lead = "Texto de prueba del perfil."
location = "Santiago, Chile"
about_label = "01 / Sobre mí"
about_heading = "Tecnología al servicio de las empresas"
about_lead = "Trabajo como Ingeniero en Optima Tech."
about_intro = "Texto introductorio de prueba."
about_body = "Texto de trayectoria de prueba."
about_closing = "Texto de cierre de prueba."

[social]
github = "https://github.com/lufecito"
linkedin = "https://www.linkedin.com/in/luis-felipe-fontecilla-pizarro-3aa47830a/"

[experience]
label = "02 / Experiencia"
heading = "Experiencia"
status = "Rol actual"
role = "Ingeniero en Optima Tech"
summary = "Resumen de experiencia de prueba."
company_context = "Somos una empresa de Outsourcing TI en Chile"
company_link_text = "Visitar Optima Tech"
company_url = "https://optimatech.cl/"
responsibilities_title = "Responsabilidades y áreas de trabajo"
responsibilities = ["Tarea uno.", "Tarea dos."]

[specializations]
label = "03 / Especialidades"
heading = "Especialidades"
intro = "Introducción de especialidades de prueba."

[[specializations.items]]
number = "01"
title = "Cloud & Administration"
description = "Consolas y servidores en operación."

[[specializations.items]]
number = "02"
title = "Cybersecurity"
description = "Criterios de seguridad aplicados."

[technologies]
label = "04 / Tecnologías"
heading = "Ecosistema tecnológico"
intro = "Introducción de tecnologías de prueba."
disclaimer = "La mención de estas tecnologías no acredita nivel de dominio ni certificación formal."

[[technologies.items]]
name = "Linux"
area = "Sistemas operativos y servidores"

[[technologies.items]]
name = "CCNA"
area = "Redes"
note = "Mención en el perfil; no equivale a certificación formal."

[contact]
label = "05 / Contacto"
heading = "Hablemos"
intro = "Introducción de contacto de prueba."
location_prefix = "Ubicación"
linkedin_title = "Contacto profesional"
linkedin_cta = "Escribir por LinkedIn"
linkedin_text = "Texto de contacto profesional."
optima_title = "Consultas comerciales"
optima_cta = "Visitar Optima Tech"
optima_text = "Texto de contacto comercial."
"#;
    fs::write(fixture.path().join("content/site.toml"), legacy).expect("write legacy content");

    let output = fixture.path().join("out");
    let result = run_site(&[
        "--root",
        &fixture.path().to_string_lossy(),
        "--output",
        &output.to_string_lossy(),
    ]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "prior TOML without optional fields still builds: {}",
        stderr_of(&result)
    );
    assert_eq!(
        stdout_of(&result),
        format!("site: generated {}\n", output.display())
    );
    assert_eq!(stderr_of(&result), "");
    let html = read(&output.join("index.html"));
    let text = visible_text(&html);
    for expected in [
        "Cloud & Administration",
        "Consolas y servidores en operación.",
        "Cybersecurity",
        "Criterios de seguridad aplicados.",
        "Linux",
        "Sistemas operativos y servidores",
        "CCNA",
        "Mención en el perfil; no equivale a certificación formal.",
    ] {
        assert!(
            text.contains(expected),
            "legacy content missing: {expected}"
        );
    }
    assert!(
        !text.contains("Tecnología al servicio de las empresas")
            && !html.contains("id=\"about-title\""),
        "legacy about_heading is accepted but retired from the rendered output"
    );
    assert!(
        html.contains("<section id=\"sobre-mi\" class=\"section\" aria-label=\"Sobre mí\">"),
        "legacy content still gets an accurate about accessible name"
    );
    for retired in [
        "01 / Sobre mí",
        "02 / Experiencia",
        "03 / Especialidades",
        "04 / Tecnologías",
        "05 / Contacto",
        "Contacto profesional",
        "Consultas comerciales",
    ] {
        assert!(
            !text.contains(retired) && !html.contains(retired),
            "legacy labels are accepted but no longer rendered: {retired}"
        );
    }
    assert!(
        !html.contains("section-label") && !html.contains("channel-kicker"),
        "legacy TOML never reintroduces retired label markup"
    );
    let legacy_contact = section_html(&html, "contacto");
    assert!(
        visible_text(&legacy_contact).contains("Escribir por LinkedIn"),
        "legacy contact keeps its LinkedIn action title"
    );
    assert!(
        legacy_contact.contains(&format!("href=\"{LINKEDIN}\""))
            && legacy_contact.contains(&format!("href=\"{OPTIMA}\"")),
        "legacy contact channels keep both destination URLs"
    );

    let ids = ids_in(&html);
    for expected in [
        "especialidad-1",
        "especialidad-2",
        "especialidad-1-title",
        "especialidad-2-title",
    ] {
        assert!(
            ids.contains(expected),
            "legacy-derived id missing: {expected}"
        );
    }
    assert!(
        !html.contains("class=\"harness-highlight\""),
        "the harness highlight only appears when requested"
    );
    let services = section_html(&html, "especialidades");
    let articles = service_articles(&services);
    assert_eq!(articles.len(), 2, "legacy services still render");
    for article in &articles {
        for (summary, body) in details_blocks(article) {
            assert!(
                !summary.is_empty() && !body.is_empty(),
                "legacy service details are not blank controls"
            );
        }
    }
    assert_eq!(
        html.matches("href=\"#mark-neutral\"").count(),
        2,
        "legacy services without a known id fall back to the neutral mark"
    );
    let technologies = section_html(&html, "tecnologias");
    let blocks = details_blocks(&technologies);
    assert_eq!(blocks.len(), 2, "legacy technologies render as disclosures");
    for (summary, body) in &blocks {
        assert!(
            !summary.is_empty() && body.chars().count() >= 10,
            "legacy technology disclosure is not a blank control"
        );
    }
    for anchor in attributes_of(&html, "<a ") {
        let accessible = attribute_value(&anchor, "aria-label").unwrap_or_default();
        let inner_start = html
            .find(&anchor)
            .map(|index| index + anchor.len() + 1)
            .unwrap_or(0);
        let inner_end = html[inner_start..]
            .find("</a>")
            .map(|offset| inner_start + offset)
            .unwrap_or(inner_start);
        let link_text = visible_text(&html[inner_start..inner_end]);
        assert!(
            !link_text.is_empty() || !accessible.is_empty(),
            "legacy anchors always keep an accessible name: {anchor}"
        );
        if let Some(target) = attribute_value(&anchor, "href")
            .and_then(|href| href.strip_prefix('#').map(str::to_string))
        {
            assert!(
                ids.contains(&target),
                "legacy anchor target exists: {target}"
            );
        }
    }
}

#[test]
fn profile_schema_accepts_missing_about_heading_and_keeps_strict_unknown_fields() {
    let fixture = TempDir::new("optional-about-heading");
    copy_fixture_root(fixture.path());
    let content_path = fixture.path().join("content/site.toml");
    let content = read(&content_path);
    let without_heading: String = content
        .lines()
        .filter(|line| !line.trim_start().starts_with("about_heading"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert!(
        !without_heading.contains("about_heading"),
        "test content omits the retired heading"
    );
    fs::write(&content_path, &without_heading).expect("write content without about_heading");

    let output = fixture.path().join("out");
    let result = run_site(&[
        "--root",
        &fixture.path().to_string_lossy(),
        "--output",
        &output.to_string_lossy(),
    ]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "content without about_heading builds: {}",
        stderr_of(&result)
    );
    assert_eq!(stderr_of(&result), "");
    assert_eq!(
        stdout_of(&result),
        format!("site: generated {}\n", output.display())
    );
    let html = read(&output.join("index.html"));
    assert!(
        !html.contains("about-title") && !html.contains("Tecnología al servicio de las empresas"),
        "a missing about_heading still renders no about title"
    );

    let with_unknown = without_heading.replace(
        "[profile]\n",
        "[profile]\nabout_subtitle = \"Texto no permitido\"\n",
    );
    assert!(
        with_unknown.contains("about_subtitle = "),
        "test content adds an unknown profile key"
    );
    fs::write(&content_path, with_unknown).expect("write content with an unknown profile key");

    let rejected_output = fixture.path().join("rejected");
    let rejected = run_site(&[
        "--root",
        &fixture.path().to_string_lossy(),
        "--output",
        &rejected_output.to_string_lossy(),
    ]);
    assert_eq!(
        rejected.status.code(),
        Some(1),
        "unknown profile keys are still rejected"
    );
    assert_eq!(stdout_of(&rejected), "");
    let stderr = stderr_of(&rejected);
    assert!(
        stderr.starts_with("site: error: content/site.toml: "),
        "error names the content file: {stderr}"
    );
    assert!(
        stderr.contains("about_subtitle") && stderr.contains("unknown field"),
        "error identifies the unknown key: {stderr}"
    );
    assert!(
        !rejected_output.exists(),
        "rejected content writes no output"
    );
}

#[test]
fn generator_rejects_non_https_links_without_writing_output() {
    let fixture = TempDir::new("bad-link-root");
    copy_fixture_root(fixture.path());
    let content_path = fixture.path().join("content/site.toml");
    let content = read(&content_path);
    let original = "github = \"https://github.com/lufecito\"";
    assert!(content.contains(original), "fixture has the GitHub URL");
    fs::write(
        &content_path,
        content.replace(original, "github = \"javascript:alert(1)\""),
    )
    .expect("write fixture");

    let output = fixture.path().join("out");
    let result = run_site(&[
        "--root",
        &fixture.path().to_string_lossy(),
        "--output",
        &output.to_string_lossy(),
    ]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(
        stdout_of(&result),
        "",
        "failed builds print nothing to stdout"
    );
    assert_eq!(
        stderr_of(&result),
        "site: error: content/site.toml: `social.github` must be an absolute https URL\n"
    );
    assert!(
        !output.exists(),
        "content is validated before any output is written"
    );
}

#[test]
fn generator_reports_invalid_toml_without_writing_output() {
    let fixture = TempDir::new("bad-toml-root");
    copy_fixture_root(fixture.path());
    let content_path = fixture.path().join("content/site.toml");
    let content = read(&content_path);
    assert!(content.contains("[site]"));
    fs::write(&content_path, content.replace("[site]", "[site")).expect("write fixture");

    let output = fixture.path().join("out");
    let result = run_site(&[
        "--root",
        &fixture.path().to_string_lossy(),
        "--output",
        &output.to_string_lossy(),
    ]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(stdout_of(&result), "");
    let stderr = stderr_of(&result);
    assert!(
        stderr.starts_with("site: error: content/site.toml: "),
        "error names the content file: {stderr}"
    );
    assert!(
        stderr.contains("TOML parse error"),
        "error explains the parse failure: {stderr}"
    );
    assert!(
        !output.exists(),
        "nothing is written when content cannot be parsed"
    );
}

#[test]
fn generator_cli_help_and_usage_errors_are_explicit() {
    let help = run_site(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert_eq!(stdout_of(&help), HELP);
    assert_eq!(stderr_of(&help), "");

    let unknown = run_site(&["--bogus"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert_eq!(stdout_of(&unknown), "");
    assert_eq!(
        stderr_of(&unknown),
        format!("site: error: unknown argument `--bogus`\n\n{USAGE}\n")
    );

    let missing = run_site(&["--root"]);
    assert_eq!(missing.status.code(), Some(2));
    assert_eq!(stdout_of(&missing), "");
    assert_eq!(
        stderr_of(&missing),
        format!("site: error: missing value for `--root`\n\n{USAGE}\n")
    );

    let missing_output = run_site(&["--output"]);
    assert_eq!(missing_output.status.code(), Some(2));
    assert_eq!(
        stderr_of(&missing_output),
        format!("site: error: missing value for `--output`\n\n{USAGE}\n")
    );
}
