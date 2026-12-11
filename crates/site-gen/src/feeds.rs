use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::config::SiteConfig;
use crate::content::LocaleContent;
use crate::error::{Result, SiteError};
use crate::i18n::{Locale, LocaleBundle};

#[derive(Debug, Clone, Serialize)]
pub struct SearchEntry {
    pub title: String,
    pub description: String,
    pub url: String,
    pub kind: String,
    pub tags: Vec<String>,
}

pub fn build_search_index(
    site: &SiteConfig,
    locale: Locale,
    bundle: &LocaleBundle,
    content: &LocaleContent,
) -> Vec<SearchEntry> {
    let mut entries = vec![
        // Top-level pages
        SearchEntry {
            title: bundle.nav.home.clone(),
            description: bundle.meta.tagline.clone(),
            url: site.localized_href(locale, ""),
            kind: "page".into(),
            tags: vec![],
        },
        SearchEntry {
            title: bundle.nav.projects.clone(),
            description: bundle.sections.projects_subtitle.clone(),
            url: site.localized_href(locale, "projects/"),
            kind: "page".into(),
            tags: vec![],
        },
        SearchEntry {
            title: bundle.nav.blog.clone(),
            description: bundle.sections.blog_subtitle.clone(),
            url: site.localized_href(locale, "blog/"),
            kind: "page".into(),
            tags: vec![],
        },
        SearchEntry {
            title: bundle.cv.title.clone(),
            description: bundle.cv.summary.clone(),
            url: site.localized_href(locale, "cv/"),
            kind: "page".into(),
            tags: vec!["cv".into(), "resume".into()],
        },
    ];

    for p in &content.projects {
        entries.push(SearchEntry {
            title: p.frontmatter.title.clone(),
            description: p.frontmatter.description.clone(),
            url: site.localized_href(locale, &format!("projects/{}/", p.slug)),
            kind: "project".into(),
            tags: p.frontmatter.tags.clone(),
        });
    }

    for post in &content.posts {
        entries.push(SearchEntry {
            title: post.frontmatter.title.clone(),
            description: post.frontmatter.description.clone(),
            url: site.localized_href(locale, &format!("blog/{}/", post.slug)),
            kind: "blog".into(),
            tags: post.frontmatter.tags.clone(),
        });
    }

    entries
}

pub fn write_search_index(out_dir: &Path, locale: Locale, entries: &[SearchEntry]) -> Result<()> {
    let path = out_dir.join(format!("search-index.{}.json", locale.code()));
    let json = serde_json::to_string(entries)?;
    fs::write(&path, json).map_err(|source| SiteError::Io { path, source })
}

pub fn write_rss(
    out_dir: &Path,
    site: &SiteConfig,
    locale: Locale,
    bundle: &LocaleBundle,
    content: &LocaleContent,
) -> Result<()> {
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n<channel>\n");
    xml.push_str(&format!(
        "  <title>{}</title>\n",
        xml_escape(&bundle.meta.site_title)
    ));
    xml.push_str(&format!(
        "  <link>{}</link>\n",
        xml_escape(&site.abs_url(locale, ""))
    ));
    xml.push_str(&format!(
        "  <description>{}</description>\n",
        xml_escape(&bundle.meta.site_description)
    ));
    xml.push_str(&format!("  <language>{}</language>\n", locale.code()));
    xml.push_str(&format!(
        "  <atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\"/>\n",
        xml_escape(&site.abs_url(locale, "rss.xml"))
    ));

    for post in &content.posts {
        let link = site.abs_url(locale, &format!("blog/{}/", post.slug));
        xml.push_str("  <item>\n");
        xml.push_str(&format!(
            "    <title>{}</title>\n",
            xml_escape(&post.frontmatter.title)
        ));
        xml.push_str(&format!("    <link>{}</link>\n", xml_escape(&link)));
        xml.push_str(&format!("    <guid>{}</guid>\n", xml_escape(&link)));
        xml.push_str(&format!(
            "    <description>{}</description>\n",
            xml_escape(&post.frontmatter.description)
        ));
        xml.push_str(&format!(
            "    <pubDate>{}T00:00:00Z</pubDate>\n",
            xml_escape(&post.frontmatter.date)
        ));
        xml.push_str("  </item>\n");
    }

    xml.push_str("</channel>\n</rss>\n");

    let rel = match locale.url_prefix() {
        "" => "rss.xml".to_string(),
        prefix => format!("{prefix}/rss.xml"),
    };
    let path = out_dir.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| SiteError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(&path, xml).map_err(|source| SiteError::Io { path, source })
}

pub fn write_sitemap_and_robots(
    out_dir: &Path,
    site: &SiteConfig,
    locales: &[Locale],
    all_content: &BTreeMap<Locale, LocaleContent>,
) -> Result<()> {
    let mut routes: Vec<String> = vec![
        "".to_string(),
        "projects/".to_string(),
        "blog/".to_string(),
        "cv/".to_string(),
        "tags/".to_string(),
    ];

    if let Some(en) = all_content.get(&Locale::En) {
        for p in &en.projects {
            routes.push(format!("projects/{}/", p.slug));
        }
        for post in &en.posts {
            routes.push(format!("blog/{}/", post.slug));
        }
    }

    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(
        "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );

    for route in &routes {
        for &loc in locales {
            let url = site.abs_url(loc, route);
            xml.push_str("  <url>\n");
            xml.push_str(&format!("    <loc>{}</loc>\n", xml_escape(&url)));
            for &alt in locales {
                let alt_url = site.abs_url(alt, route);
                xml.push_str(&format!(
                    "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\"/>\n",
                    alt.code(),
                    xml_escape(&alt_url)
                ));
            }
            xml.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\"/>\n",
                xml_escape(&site.abs_url(Locale::DEFAULT, route))
            ));
            xml.push_str("  </url>\n");
        }
    }
    xml.push_str("</urlset>\n");

    let sitemap_path = out_dir.join("sitemap.xml");
    fs::write(&sitemap_path, xml).map_err(|source| SiteError::Io {
        path: sitemap_path,
        source,
    })?;

    let robots = format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
        site.base_url
    );
    let robots_path = out_dir.join("robots.txt");
    fs::write(&robots_path, robots).map_err(|source| SiteError::Io {
        path: robots_path,
        source,
    })
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
