//! Minimal HTML template renderer.
//!
//! Supported syntax:
//! - `{{ key }}` inserts an HTML-escaped value from the render context.
//! - `{{{ key }}}` inserts a pre-rendered HTML fragment verbatim.
//! - `{{> path.html }}` includes another template from the template store.
//!
//! Anything else is emitted unchanged. Unknown keys, unknown includes and
//! malformed placeholders fail the build instead of leaking into the output.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Values available to templates, keyed by placeholder name.
pub type Context = BTreeMap<String, String>;

const MAX_INCLUDE_DEPTH: usize = 8;

#[derive(Debug)]
pub struct TemplateStore {
    templates: BTreeMap<String, String>,
}

impl TemplateStore {
    /// Loads every `.html` file below `<root>/templates`, keyed by its
    /// forward-slash relative path (for example `layouts/base.html`).
    pub fn load(root: &Path) -> Result<Self, String> {
        let templates_dir = root.join("templates");
        let mut templates = BTreeMap::new();
        walk_templates(&templates_dir, Path::new(""), &mut templates)?;
        if templates.is_empty() {
            return Err("templates/: no .html templates found".to_string());
        }
        Ok(Self { templates })
    }

    pub fn render(&self, name: &str, context: &Context) -> Result<String, String> {
        let mut open = Vec::new();
        self.render_named(name, context, &mut open)
    }

    fn render_named(
        &self,
        name: &str,
        context: &Context,
        open: &mut Vec<String>,
    ) -> Result<String, String> {
        if open.iter().any(|current| current == name) {
            return Err(format!(
                "template include cycle detected: {} -> {name}",
                open.join(" -> ")
            ));
        }
        if open.len() >= MAX_INCLUDE_DEPTH {
            return Err(format!(
                "template include depth exceeded {MAX_INCLUDE_DEPTH} while including {name}"
            ));
        }
        let source = self
            .templates
            .get(name)
            .ok_or_else(|| format!("template not found: {name}"))?;
        open.push(name.to_string());
        let rendered = self.render_source(name, source, context, open);
        open.pop();
        rendered
    }

    fn render_source(
        &self,
        name: &str,
        source: &str,
        context: &Context,
        open: &mut Vec<String>,
    ) -> Result<String, String> {
        let mut output = String::with_capacity(source.len());
        let mut rest = source;
        while let Some(open_index) = rest.find("{{") {
            output.push_str(&rest[..open_index]);
            let after_open = &rest[open_index + 2..];
            if let Some(include_body) = after_open.strip_prefix('>') {
                let (placeholder, remainder) = split_placeholder(include_body, "}}", name)?;
                let target = placeholder.trim();
                validate_template_name(target, name)?;
                let rendered = self.render_named(target, context, open)?;
                output.push_str(&rendered);
                rest = remainder;
            } else if let Some(raw_body) = after_open.strip_prefix('{') {
                let (placeholder, remainder) = split_placeholder(raw_body, "}}}", name)?;
                let key = validate_key(placeholder, name)?;
                let value = context.get(key).ok_or_else(|| {
                    format!("template {name}: unknown placeholder `{{{{ {key} }}}}`")
                })?;
                output.push_str(value);
                rest = remainder;
            } else {
                let (placeholder, remainder) = split_placeholder(after_open, "}}", name)?;
                let key = validate_key(placeholder, name)?;
                let value = context.get(key).ok_or_else(|| {
                    format!("template {name}: unknown placeholder `{{{{ {key} }}}}`")
                })?;
                output.push_str(&escape_html(value));
                rest = remainder;
            }
        }
        output.push_str(rest);
        Ok(output)
    }
}

fn split_placeholder<'a>(
    body: &'a str,
    closing: &str,
    template: &str,
) -> Result<(&'a str, &'a str), String> {
    let end = body
        .find(closing)
        .ok_or_else(|| format!("template {template}: unterminated placeholder"))?;
    Ok((&body[..end], &body[end + closing.len()..]))
}

fn validate_key<'a>(placeholder: &'a str, template: &str) -> Result<&'a str, String> {
    let key = placeholder.trim();
    let valid = !key.is_empty()
        && key.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
        && key
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_lowercase());
    if !valid {
        return Err(format!(
            "template {template}: invalid placeholder name `{key}`"
        ));
    }
    Ok(key)
}

fn validate_template_name(target: &str, template: &str) -> Result<(), String> {
    let valid = !target.is_empty()
        && target.ends_with(".html")
        && !target.starts_with('/')
        && !target.contains("..")
        && target.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '_' | '-' | '/' | '.')
        });
    if !valid {
        return Err(format!(
            "template {template}: invalid include target `{target}`"
        ));
    }
    Ok(())
}

/// Escapes text for use in HTML text nodes and double-quoted attributes.
pub fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn walk_templates(
    root: &Path,
    relative: &Path,
    templates: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    let directory = root.join(relative);
    let entries = read_sorted_entries(&directory)?;
    for (file_name, path) in entries {
        let file_type = fs::symlink_metadata(&path)
            .map_err(|error| format!("templates/: cannot inspect {}: {error}", path.display()))?
            .file_type();
        if file_type.is_symlink() {
            return Err(format!(
                "templates/: symlinks are not supported: {}",
                path.display()
            ));
        }
        let child = relative.join(&file_name);
        if file_type.is_dir() {
            walk_templates(root, &child, templates)?;
        } else if file_type.is_file() {
            let key = to_relative_key(&child);
            if !key.ends_with(".html") {
                return Err(format!("templates/: unexpected non-template file `{key}`"));
            }
            let source = fs::read_to_string(&path)
                .map_err(|error| format!("templates/{key}: cannot read: {error}"))?;
            templates.insert(key, source);
        } else {
            return Err(format!(
                "templates/: unsupported file type: {}",
                path.display()
            ));
        }
    }
    Ok(())
}

fn read_sorted_entries(directory: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let read_dir = fs::read_dir(directory)
        .map_err(|error| format!("cannot read directory {}: {error}", directory.display()))?;
    let mut entries = Vec::new();
    for entry in read_dir {
        let entry =
            entry.map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
        entries.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry.path(),
        ));
    }
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(entries)
}

fn to_relative_key(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(pairs: &[(&str, &str)]) -> Context {
        pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    fn store(templates: &[(&str, &str)]) -> TemplateStore {
        TemplateStore {
            templates: templates
                .iter()
                .map(|(name, source)| (name.to_string(), source.to_string()))
                .collect(),
        }
    }

    #[test]
    fn escapes_values_in_placeholders_and_keeps_raw_fragments() {
        let store = store(&[("page.html", "<p>{{ value }}</p>{{{ raw }}}")]);
        let rendered = store
            .render(
                "page.html",
                &context(&[("value", "<b>&\"'</b>"), ("raw", "<em>ok</em>")]),
            )
            .expect("template renders");
        assert_eq!(
            rendered,
            "<p>&lt;b&gt;&amp;&quot;&#39;&lt;/b&gt;</p><em>ok</em>"
        );
    }

    #[test]
    fn resolves_nested_includes_with_the_same_context() {
        let store = store(&[
            ("layouts/base.html", "[{{> components/child.html }}]"),
            ("components/child.html", "({{ value }})"),
        ]);
        let rendered = store
            .render("layouts/base.html", &context(&[("value", "hola")]))
            .expect("template renders");
        assert_eq!(rendered, "[(hola)]");
    }

    #[test]
    fn reports_unknown_keys_and_include_cycles() {
        let unknown = store(&[("page.html", "{{ missing }}")]);
        assert_eq!(
            unknown.render("page.html", &Context::new()).unwrap_err(),
            "template page.html: unknown placeholder `{{ missing }}`"
        );

        let cycle = store(&[("a.html", "{{> b.html }}"), ("b.html", "{{> a.html }}")]);
        assert_eq!(
            cycle.render("a.html", &Context::new()).unwrap_err(),
            "template include cycle detected: a.html -> b.html -> a.html"
        );

        let unterminated = store(&[("page.html", "{{ open")]);
        assert_eq!(
            unterminated
                .render("page.html", &Context::new())
                .unwrap_err(),
            "template page.html: unterminated placeholder"
        );
    }
}
