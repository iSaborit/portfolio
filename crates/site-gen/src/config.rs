use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Result, SiteError};
use crate::i18n::Locale;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteConfig {
    pub base_url: String,
    pub author: String,
    pub profile_image: String,
    pub email: String,
    pub univ_email: String,
    pub github: String,
    pub github_handle: String,
    pub linkedin: String,
    pub location: String,
    pub experience: Vec<ExperienceMeta>,
    pub education: Vec<EducationMeta>,
    pub roles: Vec<RoleMeta>,
    pub languages: Vec<LanguageMeta>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperienceMeta {
    pub id: String,
    pub company: String,
    pub url: Option<String>,
    pub url_label: Option<String>,
    pub tech: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EducationMeta {
    pub id: String,
    pub school: String,
    pub program: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleMeta {
    pub id: String,
    pub organization: String,
    pub tech: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageMeta {
    pub id: String,
    pub code: String,
}

impl SiteConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path).map_err(|source| SiteError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let mut cfg: Self = toml::from_str(&raw).map_err(|source| SiteError::Toml {
            path: path.to_path_buf(),
            source,
        })?;
        cfg.base_url = cfg.base_url.trim_end_matches('/').to_string();
        Ok(cfg)
    }

    /// Extract the URL path prefix from `base_url` (e.g. `"/portfolio"` or `""`).
    pub fn base_path(&self) -> String {
        if let Some(rest) = self
            .base_url
            .strip_prefix("https://")
            .or_else(|| self.base_url.strip_prefix("http://"))
            && let Some(idx) = rest.find('/')
        {
            return rest[idx..].trim_end_matches('/').to_string();
        }
        String::new()
    }

    /// Build a site-relative href honoring `base_path` (e.g. `"/portfolio/fr/cv/"`).
    pub fn href(&self, route: &str) -> String {
        let base = self.base_path();
        let clean = route.trim_start_matches('/');
        if clean.is_empty() {
            if base.is_empty() {
                "/".to_string()
            } else {
                format!("{base}/")
            }
        } else if base.is_empty() {
            format!("/{clean}")
        } else {
            format!("{base}/{clean}")
        }
    }

    /// Build a localized site-relative href (e.g. `"/portfolio/projects/rudist/"` or `"/portfolio/fr/projects/rudist/"`).
    pub fn localized_href(&self, locale: Locale, route: &str) -> String {
        let clean = route.trim_start_matches('/');
        let prefixed = match locale.url_prefix() {
            "" => clean.to_string(),
            prefix => {
                if clean.is_empty() {
                    format!("{prefix}/")
                } else {
                    format!("{prefix}/{clean}")
                }
            }
        };
        self.href(&prefixed)
    }

    /// Build an absolute canonical URL (for OpenGraph, RSS, sitemap, hreflang).
    pub fn abs_url(&self, locale: Locale, route: &str) -> String {
        let clean = route.trim_start_matches('/');
        let prefixed = match locale.url_prefix() {
            "" => clean.to_string(),
            prefix => {
                if clean.is_empty() {
                    format!("{prefix}/")
                } else {
                    format!("{prefix}/{clean}")
                }
            }
        };
        if prefixed.is_empty() {
            format!("{}/", self.base_url)
        } else {
            format!("{}/{prefixed}", self.base_url)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config(base_url: &str) -> SiteConfig {
        SiteConfig {
            base_url: base_url.to_string(),
            author: "Test".into(),
            profile_image: "/img/profile.png".into(),
            email: "a@b.com".into(),
            univ_email: "u@b.com".into(),
            github: "https://github.com/test".into(),
            github_handle: "github.com/test".into(),
            linkedin: "https://linkedin.com".into(),
            location: "Toulouse".into(),
            experience: vec![],
            education: vec![],
            roles: vec![],
            languages: vec![],
        }
    }

    #[test]
    fn resolves_subpath_urls_for_all_locales() {
        let cfg = sample_config("https://iSaborit.github.io/portfolio");
        assert_eq!(cfg.base_path(), "/portfolio");
        assert_eq!(cfg.localized_href(Locale::En, ""), "/portfolio/");
        assert_eq!(cfg.localized_href(Locale::Fr, ""), "/portfolio/fr/");
        assert_eq!(
            cfg.localized_href(Locale::Es, "projects/rudist/"),
            "/portfolio/es/projects/rudist/"
        );
        assert_eq!(
            cfg.abs_url(Locale::Ca, "cv/"),
            "https://iSaborit.github.io/portfolio/ca/cv/"
        );
    }

    #[test]
    fn resolves_root_urls_when_local() {
        let cfg = sample_config("http://127.0.0.1:8080");
        assert_eq!(cfg.base_path(), "");
        assert_eq!(cfg.localized_href(Locale::En, ""), "/");
        assert_eq!(cfg.localized_href(Locale::Fr, "cv/"), "/fr/cv/");
    }
}
