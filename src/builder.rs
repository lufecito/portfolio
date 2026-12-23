//! Build orchestration: content -> templates -> rendered pages -> output files.
//!
//! Everything is read, rendered and validated in memory before the first byte
//! is written. Writes are limited to the intended relative paths below the
//! output directory; nothing is ever deleted.

use crate::content::{self, SiteContent, Specialization};
use crate::renderer::{Context, TemplateStore};
use crate::seo;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Builds the site below `root` into `output`.
pub fn build(root: &Path, output: &Path) -> Result<(), String> {
    let content = content::load(root)?;
    let templates = TemplateStore::load(root)?;
    let files = render_site(&content, &templates, root)?;
    write_files(output, &files)
}

fn render_site(
    content: &SiteContent,
    templates: &TemplateStore,
    root: &Path,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut context = content.context();

    let responsibility_items = render_each(
        templates,
        "components/check-item.html",
        &content.experience.responsibilities,
        |text| vec![("text", text.as_str())],
    )?;
    let specialization_views = content
        .specializations
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let id = match item.id.as_deref() {
                Some(id) => id.to_string(),
                None => format!("especialidad-{}", index + 1),
            };
            let mark = service_mark(&id);
            let parts = render_service_parts(templates, item)?;
            let service_class = if item.featured == Some(true) {
                if parts.trim().is_empty() {
                    "harness-highlight service-chapter-compact"
                } else {
                    "harness-highlight"
                }
            } else if parts.trim().is_empty() {
                "service-chapter service-chapter-compact"
            } else {
                "service-chapter"
            };
            Ok(SpecializationView {
                title_id: format!("{id}-title"),
                service_id: id,
                service_class,
                mark,
                title: item.title.clone(),
                description: item.description.clone(),
                example: item.example.clone().unwrap_or_default(),
                cta: item
                    .cta
                    .clone()
                    .unwrap_or_else(|| "Conversemos".to_string()),
                parts,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let specialization_cards = render_each(
        templates,
        "components/specialization-card.html",
        &specialization_views,
        |view| {
            vec![
                ("service_id", view.service_id.as_str()),
                ("title_id", view.title_id.as_str()),
                ("service_class", view.service_class),
                ("title", view.title.as_str()),
                ("description", view.description.as_str()),
                ("example", view.example.as_str()),
                ("cta", view.cta.as_str()),
                ("mark", view.mark.as_str()),
                ("parts", view.parts.as_str()),
            ]
        },
    )?;
    let technology_views: Vec<TechnologyView> = content
        .technologies
        .items
        .iter()
        .map(|item| TechnologyView {
            mark: technology_mark(&item.name),
            name: item.name.clone(),
            area: item.area.clone(),
            note: item.note.clone().unwrap_or_default(),
            detail: match &item.detail {
                Some(detail) => detail.clone(),
                None => format!(
                    "Tecnología del área de trabajo: {}.",
                    item.area.trim().trim_end_matches('.')
                ),
            },
        })
        .collect();
    let technology_items = render_each(
        templates,
        "components/technology.html",
        &technology_views,
        |view| {
            vec![
                ("mark", view.mark.as_str()),
                ("name", view.name.as_str()),
                ("area", view.area.as_str()),
                ("note", view.note.as_str()),
                ("detail", view.detail.as_str()),
            ]
        },
    )?;

    context.insert("responsibility_items".to_string(), responsibility_items);
    context.insert("specialization_cards".to_string(), specialization_cards);
    context.insert("technology_items".to_string(), technology_items);

    let page_content = templates.render("pages/index.html", &context)?;
    context.insert("page_content".to_string(), page_content);
    let document = templates.render("layouts/base.html", &context)?;

    let mut files: Vec<(String, Vec<u8>)> = vec![
        ("index.html".to_string(), document.into_bytes()),
        (
            "sitemap.xml".to_string(),
            seo::sitemap(&content.site.base_url).into_bytes(),
        ),
        (
            "robots.txt".to_string(),
            seo::robots(&content.site.base_url).into_bytes(),
        ),
    ];
    files.extend(collect_public_assets(root)?);
    Ok(files)
}

struct SpecializationView {
    service_id: String,
    title_id: String,
    service_class: &'static str,
    mark: String,
    title: String,
    description: String,
    example: String,
    cta: String,
    parts: String,
}

struct TechnologyView {
    mark: String,
    name: String,
    area: String,
    note: String,
    detail: String,
}

fn render_service_parts(
    templates: &TemplateStore,
    item: &Specialization,
) -> Result<String, String> {
    let Some(parts) = item.parts.as_deref() else {
        return Ok(String::new());
    };
    render_each(templates, "components/technology.html", parts, |part| {
        vec![
            ("mark", ""),
            ("name", part.label.as_str()),
            ("area", part.summary.as_str()),
            ("note", ""),
            ("detail", part.detail.as_str()),
        ]
    })
}

/// Builds the decorative inline SVG for a known technology name. Unknown names
/// keep the neutral mark so prior TOML content never renders a broken reference.
fn technology_mark(name: &str) -> String {
    match name.trim() {
        "Linux" => mark_svg("tech-mark", "mark-linux", 24, 24, 22, 22),
        "AWS" => mark_svg(
            "tech-mark tech-mark-wide aws-wide",
            "mark-aws",
            32,
            20,
            40,
            25,
        ),
        "Terraform" => mark_svg("tech-mark", "mark-terraform", 24, 24, 22, 22),
        "Docker" => mark_svg("tech-mark", "mark-docker", 24, 24, 22, 22),
        "Kubernetes" => mark_svg("tech-mark", "mark-kubernetes", 24, 24, 22, 22),
        "Microservicios" => mark_svg("tech-mark", "mark-microservicios", 24, 24, 22, 22),
        "CCNA" => mark_svg("tech-mark", "mark-ccna", 24, 24, 22, 22),
        "PowerShell" => mark_svg("tech-mark", "mark-powershell", 24, 24, 22, 22),
        "Python" => mark_svg("tech-mark", "mark-python", 24, 24, 22, 22),
        "Odoo" => mark_svg("tech-mark tech-mark-wide", "mark-odoo", 32, 18, 30, 17),
        "MCP" => mark_svg("tech-mark", "mark-mcp", 24, 24, 22, 22),
        "Ansible" => mark_svg("tech-mark", "mark-ansible", 24, 24, 22, 22),
        "Rust" => mark_svg("tech-mark", "mark-rust", 24, 24, 22, 22),
        _ => mark_svg("tech-mark", "mark-neutral", 24, 24, 22, 22),
    }
}

/// Builds the decorative service pictogram from the stable service id. Unknown
/// ids fall back to the neutral mark.
fn service_mark(id: &str) -> String {
    let symbol = match id {
        "harness" => "mark-service-harness",
        "devops" => "mark-service-devops",
        "infraestructura-y-networking" => "mark-service-infraestructura",
        "paginas-web" => "mark-service-paginas-web",
        "aplicaciones" => "mark-service-aplicaciones",
        "cloud-administracion" => "mark-service-cloud",
        "sistemas" => "mark-service-sistemas",
        "ciberseguridad" => "mark-service-ciberseguridad",
        _ => "mark-neutral",
    };
    mark_svg("service-mark", symbol, 24, 24, 26, 26)
}

fn mark_svg(class: &str, symbol: &str, units_x: u8, units_y: u8, width: u8, height: u8) -> String {
    format!(
        "<svg class=\"{class}\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {units_x} {units_y}\" aria-hidden=\"true\" focusable=\"false\"><use href=\"#{symbol}\"></use></svg>"
    )
}

fn render_each<T>(
    templates: &TemplateStore,
    template: &str,
    items: &[T],
    mut placeholders: impl FnMut(&T) -> Vec<(&'static str, &str)>,
) -> Result<String, String> {
    let mut rendered = Vec::with_capacity(items.len());
    for item in items {
        let mut context = Context::new();
        for (key, value) in placeholders(item) {
            context.insert(key.to_string(), value.to_string());
        }
        rendered.push(templates.render(template, &context)?);
    }
    Ok(rendered.join("\n"))
}

fn collect_public_assets(root: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let public_dir = root.join("public");
    let mut files = Vec::new();
    walk_public(&public_dir, Path::new(""), &mut files)?;
    if files.is_empty() {
        return Err("public/: no static assets found".to_string());
    }
    Ok(files)
}

fn walk_public(
    public_dir: &Path,
    relative: &Path,
    files: &mut Vec<(String, Vec<u8>)>,
) -> Result<(), String> {
    let directory = public_dir.join(relative);
    let mut entries: Vec<(String, PathBuf)> = fs::read_dir(&directory)
        .map_err(|error| format!("public/: cannot read {}: {error}", directory.display()))?
        .map(|entry| {
            let entry = entry.map_err(|error| format!("public/: cannot list entries: {error}"))?;
            Ok((
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    entries.sort_by(|left, right| left.0.cmp(&right.0));

    for (file_name, path) in entries {
        let file_type = fs::symlink_metadata(&path)
            .map_err(|error| format!("public/: cannot inspect {}: {error}", path.display()))?
            .file_type();
        if file_type.is_symlink() {
            return Err(format!(
                "public/: symlinks are not supported: {}",
                path.display()
            ));
        }
        let child = relative.join(&file_name);
        if file_type.is_dir() {
            walk_public(public_dir, &child, files)?;
        } else if file_type.is_file() {
            let key = relative_key(&child)?;
            let bytes =
                fs::read(&path).map_err(|error| format!("public/{key}: cannot read: {error}"))?;
            files.push((key, bytes));
        } else {
            return Err(format!(
                "public/: unsupported file type: {}",
                path.display()
            ));
        }
    }
    Ok(())
}

fn relative_key(path: &Path) -> Result<String, String> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            _ => {
                return Err(format!(
                    "public/: unsupported path component in {}",
                    path.display()
                ));
            }
        }
    }
    Ok(parts.join("/"))
}

fn write_files(output: &Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    for (relative, bytes) in files {
        write_output_file(output, relative, bytes)?;
    }
    Ok(())
}

fn write_output_file(output: &Path, relative: &str, bytes: &[u8]) -> Result<(), String> {
    let relative_path = Path::new(relative);
    let safe_relative = !relative.is_empty()
        && !relative_path.is_absolute()
        && relative_path
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
    if !safe_relative {
        return Err(format!(
            "refusing to write outside the output directory: {relative}"
        ));
    }
    let target = output.join(relative_path);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    fs::write(&target, bytes).map_err(|error| format!("cannot write {}: {error}", target.display()))
}
