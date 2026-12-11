use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::config::SiteConfig;
use crate::error::{Result, SiteError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Locale {
    En,
    Fr,
    Es,
    Ca,
}

impl Locale {
    pub const ALL: [Locale; 4] = [Locale::En, Locale::Fr, Locale::Es, Locale::Ca];
    pub const DEFAULT: Locale = Locale::En;

    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Fr => "fr",
            Locale::Es => "es",
            Locale::Ca => "ca",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Locale::En => "EN",
            Locale::Fr => "FR",
            Locale::Es => "ES",
            Locale::Ca => "CA",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Locale::En => "English",
            Locale::Fr => "Français",
            Locale::Es => "Español",
            Locale::Ca => "Català",
        }
    }

    /// URL path prefix (`""` for default English, `"fr"`/`"es"`/`"ca"` for others).
    pub fn url_prefix(self) -> &'static str {
        match self {
            Locale::En => "",
            Locale::Fr => "fr",
            Locale::Es => "es",
            Locale::Ca => "ca",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocaleBundle {
    pub meta: MetaStrings,
    pub nav: NavStrings,
    pub home: HomeStrings,
    pub sections: SectionStrings,
    pub status: StatusStrings,
    pub cv: CvStrings,
    pub palette: PaletteStrings,
    pub footer: FooterStrings,
    pub experience: Vec<ExperienceCopy>,
    pub education: Vec<EducationCopy>,
    pub roles: Vec<RoleCopy>,
    pub languages: Vec<LanguageCopy>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetaStrings {
    pub lang_name: String,
    pub lang_native: String,
    pub site_title: String,
    pub site_description: String,
    pub tagline: String,
    pub availability: String,
    pub hero_intro: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NavStrings {
    pub home: String,
    pub projects: String,
    pub blog: String,
    pub cv: String,
    pub contact: String,
    pub skip_to_content: String,
    pub search_placeholder: String,
    pub search_button: String,
    pub theme_toggle: String,
    pub language_label: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeStrings {
    pub cta_projects: String,
    pub cta_cv: String,
    pub cta_contact: String,
    pub spec_location: String,
    pub spec_focus: String,
    pub spec_focus_value: String,
    pub spec_stack: String,
    pub spec_stack_value: String,
    pub spec_status: String,
    pub spec_status_value: String,
    pub about_title: String,
    pub about_paragraphs: Vec<String>,
    pub focus_title: String,
    pub focus_items: Vec<String>,
    pub projects_title: String,
    pub projects_all: String,
    pub experience_title: String,
    pub experience_full_cv: String,
    pub blog_title: String,
    pub blog_all: String,
    pub contact_title: String,
    pub contact_body: String,
    pub contact_personal_email: String,
    pub contact_univ_email: String,
    pub copy_email: String,
    pub copied: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionStrings {
    pub projects_title: String,
    pub projects_subtitle: String,
    pub blog_title: String,
    pub blog_subtitle: String,
    pub tags_title: String,
    pub tags_subtitle: String,
    pub tag_single_prefix: String,
    pub back_home: String,
    pub all_projects: String,
    pub all_posts: String,
    pub source_code: String,
    pub read_more: String,
    pub min_read: String,
    pub toc_title: String,
    pub copy_code: String,
    pub code_copied: String,
    pub prev_post: String,
    pub next_post: String,
    pub not_found_title: String,
    pub not_found_body: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusStrings {
    pub in_progress: String,
    pub shipped: String,
    pub side_quest: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CvStrings {
    pub title: String,
    pub print_button: String,
    pub summary_title: String,
    pub summary: String,
    pub experience_title: String,
    pub education_title: String,
    pub leadership_title: String,
    pub languages_title: String,
    pub focus_title: String,
    pub projects_title: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaletteStrings {
    pub title: String,
    pub hint_navigate: String,
    pub hint_select: String,
    pub hint_close: String,
    pub group_pages: String,
    pub group_projects: String,
    pub group_blog: String,
    pub group_actions: String,
    pub action_toggle_theme: String,
    pub action_copy_email: String,
    pub action_print_cv: String,
    pub action_switch_lang: String,
    pub no_results: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FooterStrings {
    pub built_with: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperienceCopy {
    pub id: String,
    pub role: String,
    pub period: String,
    pub highlights: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EducationCopy {
    pub id: String,
    pub period: String,
    pub details: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleCopy {
    pub id: String,
    pub role: String,
    pub period: String,
    pub highlights: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageCopy {
    pub id: String,
    pub name: String,
    pub level: String,
}

impl LocaleBundle {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path).map_err(|source| SiteError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        toml::from_str(&raw).map_err(|source| SiteError::Toml {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn validate_against(&self, locale: Locale, site: &SiteConfig) -> Result<()> {
        check_id_parity(
            locale,
            "experience",
            site.experience.iter().map(|e| e.id.as_str()),
            self.experience.iter().map(|e| e.id.as_str()),
        )?;
        check_id_parity(
            locale,
            "education",
            site.education.iter().map(|e| e.id.as_str()),
            self.education.iter().map(|e| e.id.as_str()),
        )?;
        check_id_parity(
            locale,
            "roles",
            site.roles.iter().map(|r| r.id.as_str()),
            self.roles.iter().map(|r| r.id.as_str()),
        )?;
        check_id_parity(
            locale,
            "languages",
            site.languages.iter().map(|l| l.id.as_str()),
            self.languages.iter().map(|l| l.id.as_str()),
        )?;
        Ok(())
    }

    pub fn experience_copy(&self, id: &str) -> Option<&ExperienceCopy> {
        self.experience.iter().find(|e| e.id == id)
    }

    pub fn education_copy(&self, id: &str) -> Option<&EducationCopy> {
        self.education.iter().find(|e| e.id == id)
    }

    pub fn role_copy(&self, id: &str) -> Option<&RoleCopy> {
        self.roles.iter().find(|r| r.id == id)
    }

    pub fn language_copy(&self, id: &str) -> Option<&LanguageCopy> {
        self.languages.iter().find(|l| l.id == id)
    }
}

fn check_id_parity<'a>(
    locale: Locale,
    section: &str,
    expected: impl Iterator<Item = &'a str>,
    actual: impl Iterator<Item = &'a str>,
) -> Result<()> {
    let expected_set: HashSet<&str> = expected.collect();
    let actual_set: HashSet<&str> = actual.collect();

    if let Some(missing) = expected_set.difference(&actual_set).next() {
        return Err(SiteError::Validation(format!(
            "Locale '{}' is missing {} entry '{}'",
            locale.code(),
            section,
            missing
        )));
    }
    if let Some(extra) = actual_set.difference(&expected_set).next() {
        return Err(SiteError::Validation(format!(
            "Locale '{}' has unknown {} entry '{}' not in data/site.toml",
            locale.code(),
            section,
            extra
        )));
    }
    Ok(())
}

/// Load all locale bundles present in `locales_dir`. English (`en.toml`) is mandatory.
pub fn load_locales(
    locales_dir: &Path,
    site: &SiteConfig,
    require_all: bool,
) -> Result<BTreeMap<Locale, LocaleBundle>> {
    let mut map = BTreeMap::new();
    for locale in Locale::ALL {
        let path = locales_dir.join(format!("{}.toml", locale.code()));
        if !path.exists() {
            if locale == Locale::DEFAULT || require_all {
                return Err(SiteError::Validation(format!(
                    "Missing required locale file: {}",
                    path.display()
                )));
            }
            continue;
        }
        let bundle = LocaleBundle::load(&path)?;
        bundle.validate_against(locale, site)?;
        map.insert(locale, bundle);
    }
    Ok(map)
}

/// Compute a short, deterministic SHA-256 fingerprint for translation staleness tracking.
pub fn content_hash(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    let digest = hasher.finalize();
    format!("{:x}", digest)[..12].to_string()
}

/// Format an ISO date (`YYYY-MM-DD`) cleanly for each locale.
pub fn format_date(iso: &str, locale: Locale) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() != 3 {
        return iso.to_string();
    }
    let year = parts[0];
    let month: usize = match parts[1].parse() {
        Ok(m) if (1..=12).contains(&m) => m,
        _ => return iso.to_string(),
    };
    let day: u32 = match parts[2].parse() {
        Ok(d) => d,
        Err(_) => return iso.to_string(),
    };

    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const FR: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    const ES: [&str; 12] = [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ];
    const CA: [&str; 12] = [
        "gen.", "febr.", "març", "abr.", "maig", "juny", "jul.", "ag.", "set.", "oct.", "nov.",
        "des.",
    ];

    match locale {
        Locale::En => format!("{} {}, {}", EN[month - 1], day, year),
        Locale::Fr => format!("{} {} {}", day, FR[month - 1], year),
        Locale::Es => format!("{} {} {}", day, ES[month - 1], year),
        Locale::Ca => format!("{} {} {}", day, CA[month - 1], year),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_dates_per_locale() {
        assert_eq!(format_date("2026-07-26", Locale::En), "Jul 26, 2026");
        assert_eq!(format_date("2026-07-26", Locale::Fr), "26 juil. 2026");
        assert_eq!(format_date("2026-07-26", Locale::Es), "26 jul 2026");
        assert_eq!(format_date("2026-07-26", Locale::Ca), "26 jul. 2026");
    }

    #[test]
    fn content_hash_is_deterministic_and_12_chars() {
        let h1 = content_hash("hello world");
        let h2 = content_hash("hello world");
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 12);
    }
}
