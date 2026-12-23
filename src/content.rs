//! Typed site content loaded from `content/site.toml`.
//!
//! Unknown keys are rejected so typos surface at build time. Validation runs
//! before any output is written and restricts external links to https URLs.

use crate::renderer::Context;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

const CONTENT_FILE: &str = "content/site.toml";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteContent {
    pub site: SiteSettings,
    pub profile: Profile,
    pub social: Social,
    pub experience: Experience,
    pub specializations: Specializations,
    pub technologies: Technologies,
    pub contact: Contact,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteSettings {
    pub base_url: String,
    pub lang: String,
    pub title: String,
    pub description: String,
    pub author: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub first_name: String,
    pub last_name: String,
    pub role: String,
    pub tagline: String,
    pub lead: String,
    pub location: String,
    pub about_label: String,
    /// Legacy heading accepted from older TOML files, validated when present, never rendered.
    #[serde(default)]
    pub about_heading: Option<String>,
    pub about_lead: String,
    pub about_intro: String,
    pub about_body: String,
    pub about_closing: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Social {
    pub github: String,
    pub linkedin: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    pub label: String,
    pub heading: String,
    pub status: String,
    pub role: String,
    pub summary: String,
    pub company_context: String,
    pub company_link_text: String,
    pub company_url: String,
    pub responsibilities_title: String,
    pub responsibilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Specializations {
    pub label: String,
    pub heading: String,
    pub intro: String,
    pub items: Vec<Specialization>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Specialization {
    pub number: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub example: Option<String>,
    #[serde(default)]
    pub cta: Option<String>,
    #[serde(default)]
    pub featured: Option<bool>,
    #[serde(default)]
    pub parts: Option<Vec<SpecializationPart>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecializationPart {
    pub label: String,
    pub summary: String,
    pub detail: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Technologies {
    pub label: String,
    pub heading: String,
    pub intro: String,
    pub disclaimer: String,
    pub items: Vec<Technology>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Technology {
    pub name: String,
    pub area: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    pub label: String,
    pub heading: String,
    pub intro: String,
    pub location_prefix: String,
    pub linkedin_title: String,
    pub linkedin_cta: String,
    pub linkedin_text: String,
    pub optima_title: String,
    pub optima_cta: String,
    pub optima_text: String,
}

/// Loads, validates and normalises `content/site.toml` below `root`.
pub fn load(root: &Path) -> Result<SiteContent, String> {
    let path = root.join(CONTENT_FILE);
    let source = fs::read_to_string(&path).map_err(|error| format!("{CONTENT_FILE}: {error}"))?;
    let mut content: SiteContent =
        toml::from_str(&source).map_err(|error| format!("{CONTENT_FILE}: {error}"))?;
    content
        .normalise_and_validate()
        .map_err(|message| format!("{CONTENT_FILE}: {message}"))?;
    Ok(content)
}

impl SiteContent {
    fn normalise_and_validate(&mut self) -> Result<(), String> {
        self.site.base_url = self.site.base_url.trim_end_matches('/').to_string();
        require_https("site.base_url", &self.site.base_url)?;

        for (field, value) in [
            ("site.lang", &self.site.lang),
            ("site.title", &self.site.title),
            ("site.description", &self.site.description),
            ("site.author", &self.site.author),
            ("profile.first_name", &self.profile.first_name),
            ("profile.last_name", &self.profile.last_name),
            ("profile.role", &self.profile.role),
            ("profile.tagline", &self.profile.tagline),
            ("profile.lead", &self.profile.lead),
            ("profile.location", &self.profile.location),
            ("profile.about_label", &self.profile.about_label),
            ("profile.about_lead", &self.profile.about_lead),
            ("profile.about_intro", &self.profile.about_intro),
            ("profile.about_body", &self.profile.about_body),
            ("profile.about_closing", &self.profile.about_closing),
            ("experience.label", &self.experience.label),
            ("experience.heading", &self.experience.heading),
            ("experience.status", &self.experience.status),
            ("experience.role", &self.experience.role),
            ("experience.summary", &self.experience.summary),
            (
                "experience.company_context",
                &self.experience.company_context,
            ),
            (
                "experience.responsibilities_title",
                &self.experience.responsibilities_title,
            ),
            ("specializations.label", &self.specializations.label),
            ("specializations.heading", &self.specializations.heading),
            ("specializations.intro", &self.specializations.intro),
            ("technologies.label", &self.technologies.label),
            ("technologies.heading", &self.technologies.heading),
            ("technologies.intro", &self.technologies.intro),
            ("technologies.disclaimer", &self.technologies.disclaimer),
            ("contact.label", &self.contact.label),
            ("contact.heading", &self.contact.heading),
            ("contact.intro", &self.contact.intro),
            ("contact.location_prefix", &self.contact.location_prefix),
            ("contact.linkedin_title", &self.contact.linkedin_title),
            ("contact.linkedin_cta", &self.contact.linkedin_cta),
            ("contact.linkedin_text", &self.contact.linkedin_text),
            ("contact.optima_title", &self.contact.optima_title),
            ("contact.optima_cta", &self.contact.optima_cta),
            ("contact.optima_text", &self.contact.optima_text),
        ] {
            require_text(field, value)?;
        }
        if let Some(about_heading) = &self.profile.about_heading {
            require_text("profile.about_heading", about_heading)?;
        }

        for (field, value) in [
            ("social.github", self.social.github.as_str()),
            ("social.linkedin", self.social.linkedin.as_str()),
            (
                "experience.company_url",
                self.experience.company_url.as_str(),
            ),
        ] {
            require_https(field, value)?;
        }

        if self.experience.responsibilities.is_empty() {
            return Err("`experience.responsibilities` must not be empty".to_string());
        }
        for (index, responsibility) in self.experience.responsibilities.iter().enumerate() {
            require_text(
                &format!("experience.responsibilities[{index}]"),
                responsibility,
            )?;
        }

        if self.specializations.items.is_empty() {
            return Err("`specializations.items` must not be empty".to_string());
        }
        let mut service_ids = HashSet::new();
        for (index, item) in self.specializations.items.iter().enumerate() {
            require_text(
                &format!("specializations.items[{index}].number"),
                &item.number,
            )?;
            require_text(
                &format!("specializations.items[{index}].title"),
                &item.title,
            )?;
            require_text(
                &format!("specializations.items[{index}].description"),
                &item.description,
            )?;
            let effective_id = match &item.id {
                Some(id) => {
                    let field = format!("specializations.items[{index}].id");
                    require_anchor_id(&field, id)?;
                    id.clone()
                }
                None => format!("especialidad-{}", index + 1),
            };
            if !service_ids.insert(effective_id.clone()) {
                return Err(format!(
                    "`specializations.items[{index}].id` duplicates the anchor id `{effective_id}`"
                ));
            }
            if let Some(example) = &item.example {
                require_text(&format!("specializations.items[{index}].example"), example)?;
            }
            if let Some(cta) = &item.cta {
                require_text(&format!("specializations.items[{index}].cta"), cta)?;
            }
            if let Some(parts) = &item.parts {
                if parts.is_empty() {
                    return Err(format!(
                        "`specializations.items[{index}].parts` must not be empty"
                    ));
                }
                for (part_index, part) in parts.iter().enumerate() {
                    require_text(
                        &format!("specializations.items[{index}].parts[{part_index}].label"),
                        &part.label,
                    )?;
                    require_text(
                        &format!("specializations.items[{index}].parts[{part_index}].summary"),
                        &part.summary,
                    )?;
                    require_text(
                        &format!("specializations.items[{index}].parts[{part_index}].detail"),
                        &part.detail,
                    )?;
                }
            }
        }

        if self.technologies.items.is_empty() {
            return Err("`technologies.items` must not be empty".to_string());
        }
        for (index, item) in self.technologies.items.iter().enumerate() {
            require_text(&format!("technologies.items[{index}].name"), &item.name)?;
            require_text(&format!("technologies.items[{index}].area"), &item.area)?;
            if let Some(detail) = &item.detail {
                require_text(&format!("technologies.items[{index}].detail"), detail)?;
            }
        }

        Ok(())
    }

    /// Flat placeholder context shared by the page, layout and partials.
    pub fn context(&self) -> Context {
        let mut context = Context::new();
        let mut insert = |key: &str, value: &str| {
            context.insert(key.to_string(), value.to_string());
        };

        insert("lang", &self.site.lang);
        insert("page_title", &self.site.title);
        insert("description", &self.site.description);
        insert("author", &self.site.author);
        insert("canonical_url", &format!("{}/", self.site.base_url));

        insert("first_name", &self.profile.first_name);
        insert("last_name", &self.profile.last_name);
        insert("role", &self.profile.role);
        insert("tagline", &self.profile.tagline);
        insert("lead", &self.profile.lead);
        insert("location", &self.profile.location);
        insert("about_label", &self.profile.about_label);
        insert("about_lead", &self.profile.about_lead);
        insert("about_intro", &self.profile.about_intro);
        insert("about_body", &self.profile.about_body);
        insert("about_closing", &self.profile.about_closing);

        insert("github_url", &self.social.github);
        insert("linkedin_url", &self.social.linkedin);

        insert("experience_label", &self.experience.label);
        insert("experience_heading", &self.experience.heading);
        insert("experience_status", &self.experience.status);
        insert("experience_role", &self.experience.role);
        insert("experience_summary", &self.experience.summary);
        insert(
            "experience_company_context",
            &self.experience.company_context,
        );
        insert(
            "experience_company_link_text",
            &self.experience.company_link_text,
        );
        insert("optima_url", &self.experience.company_url);
        insert(
            "experience_responsibilities_title",
            &self.experience.responsibilities_title,
        );

        insert("specializations_label", &self.specializations.label);
        insert("specializations_heading", &self.specializations.heading);
        insert("specializations_intro", &self.specializations.intro);

        insert("technologies_label", &self.technologies.label);
        insert("technologies_heading", &self.technologies.heading);
        insert("technologies_intro", &self.technologies.intro);
        insert("technologies_disclaimer", &self.technologies.disclaimer);

        insert("contact_label", &self.contact.label);
        insert("contact_heading", &self.contact.heading);
        insert("contact_intro", &self.contact.intro);
        insert("contact_location_prefix", &self.contact.location_prefix);
        insert("contact_linkedin_title", &self.contact.linkedin_title);
        insert("contact_linkedin_cta", &self.contact.linkedin_cta);
        insert("contact_linkedin_text", &self.contact.linkedin_text);
        insert("contact_optima_title", &self.contact.optima_title);
        insert("contact_optima_cta", &self.contact.optima_cta);
        insert("contact_optima_text", &self.contact.optima_text);

        context
    }
}

fn require_text(field: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("`{field}` must not be empty"));
    }
    Ok(())
}

fn require_anchor_id(field: &str, value: &str) -> Result<(), String> {
    let valid = !value.is_empty()
        && !value.starts_with('-')
        && !value.ends_with('-')
        && value.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        });
    if valid {
        Ok(())
    } else {
        Err(format!(
            "`{field}` must be a lowercase anchor id using letters, digits and hyphens"
        ))
    }
}

fn require_https(field: &str, value: &str) -> Result<(), String> {
    let valid = match value.strip_prefix("https://") {
        Some(rest) => {
            let host = rest.split('/').next().unwrap_or("");
            !host.is_empty()
                && !host.contains('@')
                && !value.chars().any(|character| {
                    character.is_whitespace()
                        || character.is_control()
                        || matches!(character, '"' | '\'' | '<' | '>' | '`')
                })
        }
        None => false,
    };
    if valid {
        Ok(())
    } else {
        Err(format!("`{field}` must be an absolute https URL"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_https_urls_only() {
        assert!(require_https("link", "https://luisfontecilla.cl").is_ok());
        assert!(require_https("link", "https://www.linkedin.com/in/luis/").is_ok());
        for invalid in [
            "http://luisfontecilla.cl",
            "javascript:alert(1)",
            "//cdn.example.com/x.js",
            "https://",
            "https:///path",
            "mailto:someone@example.com",
            "https://example.com/\"onmouseover=\"x",
        ] {
            assert!(
                require_https("link", invalid).is_err(),
                "{invalid} should be rejected"
            );
        }
    }

    #[test]
    fn rejects_blank_text_fields() {
        assert!(require_text("field", "   ").is_err());
        assert!(require_text("field", "contenido").is_ok());
    }
}
