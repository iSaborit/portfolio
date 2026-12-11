use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Result, SiteError};
use crate::i18n::{Locale, content_hash};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    InProgress,
    Shipped,
    SideQuest,
}

impl ProjectStatus {
    pub fn css_class(self) -> &'static str {
        match self {
            ProjectStatus::InProgress => "status-progress",
            ProjectStatus::Shipped => "status-shipped",
            ProjectStatus::SideQuest => "status-quest",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFrontmatter {
    pub title: String,
    pub date: String,
    pub description: String,
    pub status: ProjectStatus,
    pub github: Option<String>,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional SHA-256 prefix of the canonical English source file.
    pub source_hash: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostFrontmatter {
    pub title: String,
    pub date: String,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional SHA-256 prefix of the canonical English source file.
    pub source_hash: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Project {
    pub slug: String,
    pub locale: Locale,
    pub source_path: PathBuf,
    pub raw_hash: String,
    pub frontmatter: ProjectFrontmatter,
    pub body_md: String,
    pub reading_minutes: usize,
}

#[derive(Debug, Clone)]
pub struct Post {
    pub slug: String,
    pub locale: Locale,
    pub source_path: PathBuf,
    pub raw_hash: String,
    pub frontmatter: PostFrontmatter,
    pub body_md: String,
    pub reading_minutes: usize,
}

#[derive(Debug, Clone, Default)]
pub struct LocaleContent {
    pub projects: Vec<Project>,
    pub posts: Vec<Post>,
}

impl LocaleContent {
    pub fn tags_index(&self) -> BTreeMap<String, usize> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for p in &self.projects {
            for t in &p.frontmatter.tags {
                *counts.entry(t.clone()).or_insert(0) += 1;
            }
        }
        for p in &self.posts {
            for t in &p.frontmatter.tags {
                *counts.entry(t.clone()).or_insert(0) += 1;
            }
        }
        counts
    }
}

#[derive(Debug, Clone)]
pub struct I18nIssue {
    pub locale: Locale,
    pub kind: &'static str,
    pub slug: String,
    pub state: I18nState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum I18nState {
    Missing,
    Stale {
        expected: String,
        actual: Option<String>,
    },
}

pub fn split_frontmatter(raw: &str, path: &Path) -> Result<(String, String)> {
    let trimmed = raw.trim_start_matches('\u{feff}');
    let rest = trimmed
        .strip_prefix("+++\n")
        .or_else(|| trimmed.strip_prefix("+++\r\n"))
        .ok_or_else(|| SiteError::Frontmatter {
            path: path.to_path_buf(),
            reason: "Expected TOML frontmatter starting with +++".into(),
        })?;

    let (fm, body) = rest
        .split_once("\n+++\n")
        .or_else(|| rest.split_once("\r\n+++\r\n"))
        .or_else(|| {
            rest.strip_suffix("\n+++")
                .map(|f| (f, ""))
                .or_else(|| rest.strip_suffix("\r\n+++").map(|f| (f, "")))
        })
        .ok_or_else(|| SiteError::Frontmatter {
            path: path.to_path_buf(),
            reason: "Unterminated +++ frontmatter block".into(),
        })?;

    Ok((fm.to_string(), body.trim().to_string()))
}

pub fn estimate_reading_minutes(markdown: &str) -> usize {
    let words = markdown.split_whitespace().count();
    (words / 200).max(1)
}

fn validate_iso_date(date: &str, path: &Path) -> Result<()> {
    let parts: Vec<&str> = date.split('-').collect();
    let valid = parts.len() == 3
        && parts[0].len() == 4
        && parts[1].len() == 2
        && parts[2].len() == 2
        && parts[0].parse::<u32>().is_ok()
        && matches!(parts[1].parse::<u32>(), Ok(1..=12))
        && matches!(parts[2].parse::<u32>(), Ok(1..=31));

    if !valid {
        return Err(SiteError::Frontmatter {
            path: path.to_path_buf(),
            reason: format!("Invalid ISO date '{date}', expected YYYY-MM-DD"),
        });
    }
    Ok(())
}

pub fn load_locale_content(content_root: &Path, locale: Locale) -> Result<LocaleContent> {
    let locale_dir = content_root.join(locale.code());
    let mut projects = Vec::new();
    let mut posts = Vec::new();

    let projects_dir = locale_dir.join("projects");
    if projects_dir.exists() {
        for entry in fs::read_dir(&projects_dir).map_err(|source| SiteError::Io {
            path: projects_dir.clone(),
            source,
        })? {
            let entry = entry.map_err(|source| SiteError::Io {
                path: projects_dir.clone(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| SiteError::Frontmatter {
                    path: path.clone(),
                    reason: "Invalid UTF-8 filename".into(),
                })?
                .to_string();
            let raw = fs::read_to_string(&path).map_err(|source| SiteError::Io {
                path: path.clone(),
                source,
            })?;
            let raw_hash = content_hash(&raw);
            let (fm_str, body_md) = split_frontmatter(&raw, &path)?;
            let frontmatter: ProjectFrontmatter =
                toml::from_str(&fm_str).map_err(|source| SiteError::Toml {
                    path: path.clone(),
                    source,
                })?;
            validate_iso_date(&frontmatter.date, &path)?;
            let reading_minutes = estimate_reading_minutes(&body_md);
            projects.push(Project {
                slug,
                locale,
                source_path: path,
                raw_hash,
                frontmatter,
                body_md,
                reading_minutes,
            });
        }
    }

    let blog_dir = locale_dir.join("blog");
    if blog_dir.exists() {
        for entry in fs::read_dir(&blog_dir).map_err(|source| SiteError::Io {
            path: blog_dir.clone(),
            source,
        })? {
            let entry = entry.map_err(|source| SiteError::Io {
                path: blog_dir.clone(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or_else(|| SiteError::Frontmatter {
                    path: path.clone(),
                    reason: "Invalid UTF-8 filename".into(),
                })?
                .to_string();
            let raw = fs::read_to_string(&path).map_err(|source| SiteError::Io {
                path: path.clone(),
                source,
            })?;
            let raw_hash = content_hash(&raw);
            let (fm_str, body_md) = split_frontmatter(&raw, &path)?;
            let frontmatter: PostFrontmatter =
                toml::from_str(&fm_str).map_err(|source| SiteError::Toml {
                    path: path.clone(),
                    source,
                })?;
            validate_iso_date(&frontmatter.date, &path)?;
            let reading_minutes = estimate_reading_minutes(&body_md);
            posts.push(Post {
                slug,
                locale,
                source_path: path,
                raw_hash,
                frontmatter,
                body_md,
                reading_minutes,
            });
        }
    }

    // Sort newest first, tie-breaking deterministically by slug.
    projects.sort_by(|a, b| {
        b.frontmatter
            .date
            .cmp(&a.frontmatter.date)
            .then_with(|| a.slug.cmp(&b.slug))
    });
    posts.sort_by(|a, b| {
        b.frontmatter
            .date
            .cmp(&a.frontmatter.date)
            .then_with(|| a.slug.cmp(&b.slug))
    });

    Ok(LocaleContent { projects, posts })
}

/// Compare every non-English locale against the canonical English content.
pub fn audit_i18n(all: &BTreeMap<Locale, LocaleContent>) -> Vec<I18nIssue> {
    let mut issues = Vec::new();
    let Some(en) = all.get(&Locale::En) else {
        return issues;
    };

    for locale in Locale::ALL {
        if locale == Locale::En {
            continue;
        }
        let target = all.get(&locale);

        for proj in &en.projects {
            match target.and_then(|c| c.projects.iter().find(|p| p.slug == proj.slug)) {
                None => issues.push(I18nIssue {
                    locale,
                    kind: "project",
                    slug: proj.slug.clone(),
                    state: I18nState::Missing,
                }),
                Some(tr) => {
                    if tr.frontmatter.source_hash.as_deref() != Some(proj.raw_hash.as_str()) {
                        issues.push(I18nIssue {
                            locale,
                            kind: "project",
                            slug: proj.slug.clone(),
                            state: I18nState::Stale {
                                expected: proj.raw_hash.clone(),
                                actual: tr.frontmatter.source_hash.clone(),
                            },
                        });
                    }
                }
            }
        }

        for post in &en.posts {
            match target.and_then(|c| c.posts.iter().find(|p| p.slug == post.slug)) {
                None => issues.push(I18nIssue {
                    locale,
                    kind: "blog",
                    slug: post.slug.clone(),
                    state: I18nState::Missing,
                }),
                Some(tr) => {
                    if tr.frontmatter.source_hash.as_deref() != Some(post.raw_hash.as_str()) {
                        issues.push(I18nIssue {
                            locale,
                            kind: "blog",
                            slug: post.slug.clone(),
                            state: I18nState::Stale {
                                expected: post.raw_hash.clone(),
                                actual: tr.frontmatter.source_hash.clone(),
                            },
                        });
                    }
                }
            }
        }
    }

    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_toml_frontmatter() {
        let raw = "+++\ntitle = \"Hi\"\n+++\n\nHello body\n";
        let (fm, body) = split_frontmatter(raw, Path::new("test.md")).unwrap();
        assert_eq!(fm, "title = \"Hi\"");
        assert_eq!(body, "Hello body");
    }

    #[test]
    fn rejects_invalid_date() {
        assert!(validate_iso_date("2026-13-01", Path::new("x.md")).is_err());
        assert!(validate_iso_date("2026-09-05", Path::new("x.md")).is_ok());
    }
}
