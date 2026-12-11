use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use crate::assets::build_assets;
use crate::config::SiteConfig;
use crate::content::{I18nIssue, LocaleContent, audit_i18n, load_locale_content};
use crate::error::{Result, SiteError};
use crate::feeds::{build_search_index, write_rss, write_search_index, write_sitemap_and_robots};
use crate::i18n::{Locale, LocaleBundle, load_locales};
use crate::markdown::{LinkValidator, render_markdown};
use crate::templates::{
    PageContext, blog_index_page, cv_page, home_page, not_found_page, post_detail_page,
    project_detail_page, projects_index_page, tag_single_page, tags_index_page,
};

#[derive(Debug, Clone)]
pub struct BuildStats {
    pub locales: Vec<Locale>,
    pub pages_written: usize,
    pub projects_per_locale: usize,
    pub posts_per_locale: usize,
}

pub struct LoadedSite {
    pub config: SiteConfig,
    pub locales: BTreeMap<Locale, LocaleBundle>,
    pub content: BTreeMap<Locale, LocaleContent>,
}

pub fn load_site(
    root: &Path,
    base_url_override: Option<&str>,
    require_all_locales: bool,
) -> Result<LoadedSite> {
    let mut config = SiteConfig::load(&root.join("data/site.toml"))?;
    if let Some(override_url) = base_url_override {
        config.base_url = override_url.trim_end_matches('/').to_string();
    }

    let locales = load_locales(&root.join("data/locales"), &config, require_all_locales)?;
    let mut content = BTreeMap::new();
    for &locale in locales.keys() {
        let loc_content = load_locale_content(&root.join("content"), locale)?;
        content.insert(locale, loc_content);
    }

    Ok(LoadedSite {
        config,
        locales,
        content,
    })
}

fn build_validator(content: &LocaleContent) -> LinkValidator {
    LinkValidator {
        project_slugs: content.projects.iter().map(|p| p.slug.clone()).collect(),
        post_slugs: content.posts.iter().map(|p| p.slug.clone()).collect(),
    }
}

/// Validate all schemas, links, and markdown rendering across all active locales.
pub fn check_site(root: &Path, strict_i18n: bool) -> Result<Vec<I18nIssue>> {
    let loaded = load_site(root, None, strict_i18n)?;
    for (&locale, bundle) in &loaded.locales {
        let content = loaded
            .content
            .get(&locale)
            .expect("content loaded for locale");
        let validator = build_validator(content);

        for proj in &content.projects {
            render_markdown(
                &proj.body_md,
                locale,
                &loaded.config,
                &validator,
                &proj.source_path,
                &bundle.sections.copy_code,
            )?;
        }
        for post in &content.posts {
            render_markdown(
                &post.body_md,
                locale,
                &loaded.config,
                &validator,
                &post.source_path,
                &bundle.sections.copy_code,
            )?;
        }
    }

    let issues = audit_i18n(&loaded.content);
    if strict_i18n && !issues.is_empty() {
        return Err(SiteError::Validation(format!(
            "Found {} i18n parity issue(s); run `site-gen i18n-status` for details",
            issues.len()
        )));
    }
    Ok(issues)
}

fn write_html(out_dir: &Path, locale: Locale, route: &str, html: &str) -> Result<()> {
    let clean = route.trim_matches('/');
    let rel_dir = match (locale.url_prefix(), clean) {
        ("", "") => std::path::PathBuf::new(),
        ("", r) => std::path::PathBuf::from(r),
        (prefix, "") => std::path::PathBuf::from(prefix),
        (prefix, r) => std::path::PathBuf::from(prefix).join(r),
    };
    let file_path = out_dir.join(rel_dir).join("index.html");
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent).map_err(|source| SiteError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(&file_path, html).map_err(|source| SiteError::Io {
        path: file_path,
        source,
    })
}

pub fn build_site(
    root: &Path,
    out_dir: &Path,
    base_url_override: Option<&str>,
) -> Result<BuildStats> {
    let loaded = load_site(root, base_url_override, false)?;

    if out_dir.exists() {
        fs::remove_dir_all(out_dir).map_err(|source| SiteError::Io {
            path: out_dir.to_path_buf(),
            source,
        })?;
    }
    fs::create_dir_all(out_dir).map_err(|source| SiteError::Io {
        path: out_dir.to_path_buf(),
        source,
    })?;

    let assets = build_assets(&root.join("assets"), out_dir)?;
    let active_locales: Vec<Locale> = loaded.locales.keys().copied().collect();
    let mut pages_written = 0;

    for &locale in &active_locales {
        let bundle = &loaded.locales[&locale];
        let content = &loaded.content[&locale];
        let validator = build_validator(content);

        // Home
        let home_ctx = PageContext {
            site: &loaded.config,
            locale,
            active_locales: &active_locales,
            bundle,
            assets: &assets,
            route: "",
            active_nav: "home",
            title: format!("{} — {}", bundle.meta.site_title, bundle.meta.tagline),
            description: bundle.meta.site_description.clone(),
        };
        write_html(
            out_dir,
            locale,
            "",
            &home_page(&home_ctx, content).into_string(),
        )?;
        pages_written += 1;

        // Projects index
        let proj_idx_ctx = PageContext {
            site: &loaded.config,
            locale,
            active_locales: &active_locales,
            bundle,
            assets: &assets,
            route: "projects/",
            active_nav: "projects",
            title: format!(
                "{} — {}",
                bundle.sections.projects_title, bundle.meta.site_title
            ),
            description: bundle.sections.projects_subtitle.clone(),
        };
        write_html(
            out_dir,
            locale,
            "projects/",
            &projects_index_page(&proj_idx_ctx, content).into_string(),
        )?;
        pages_written += 1;

        // Individual projects
        for project in &content.projects {
            let rendered = render_markdown(
                &project.body_md,
                locale,
                &loaded.config,
                &validator,
                &project.source_path,
                &bundle.sections.copy_code,
            )?;
            let route = format!("projects/{}/", project.slug);
            let ctx = PageContext {
                site: &loaded.config,
                locale,
                active_locales: &active_locales,
                bundle,
                assets: &assets,
                route: &route,
                active_nav: "projects",
                title: format!("{} — {}", project.frontmatter.title, bundle.meta.site_title),
                description: project.frontmatter.description.clone(),
            };
            write_html(
                out_dir,
                locale,
                &route,
                &project_detail_page(&ctx, project, &rendered).into_string(),
            )?;
            pages_written += 1;
        }

        // Blog index
        let blog_idx_ctx = PageContext {
            site: &loaded.config,
            locale,
            active_locales: &active_locales,
            bundle,
            assets: &assets,
            route: "blog/",
            active_nav: "blog",
            title: format!(
                "{} — {}",
                bundle.sections.blog_title, bundle.meta.site_title
            ),
            description: bundle.sections.blog_subtitle.clone(),
        };
        write_html(
            out_dir,
            locale,
            "blog/",
            &blog_index_page(&blog_idx_ctx, content).into_string(),
        )?;
        pages_written += 1;

        // Individual blog posts
        for (i, post) in content.posts.iter().enumerate() {
            let rendered = render_markdown(
                &post.body_md,
                locale,
                &loaded.config,
                &validator,
                &post.source_path,
                &bundle.sections.copy_code,
            )?;
            let prev = content.posts.get(i + 1);
            let next = if i > 0 {
                content.posts.get(i - 1)
            } else {
                None
            };
            let route = format!("blog/{}/", post.slug);
            let ctx = PageContext {
                site: &loaded.config,
                locale,
                active_locales: &active_locales,
                bundle,
                assets: &assets,
                route: &route,
                active_nav: "blog",
                title: format!("{} — {}", post.frontmatter.title, bundle.meta.site_title),
                description: post.frontmatter.description.clone(),
            };
            write_html(
                out_dir,
                locale,
                &route,
                &post_detail_page(&ctx, post, &rendered, prev, next).into_string(),
            )?;
            pages_written += 1;
        }

        // Tags index + individual tag pages
        let tags_ctx = PageContext {
            site: &loaded.config,
            locale,
            active_locales: &active_locales,
            bundle,
            assets: &assets,
            route: "tags/",
            active_nav: "projects",
            title: format!(
                "{} — {}",
                bundle.sections.tags_title, bundle.meta.site_title
            ),
            description: bundle.sections.tags_subtitle.clone(),
        };
        write_html(
            out_dir,
            locale,
            "tags/",
            &tags_index_page(&tags_ctx, content).into_string(),
        )?;
        pages_written += 1;

        let all_tags: HashSet<String> = content.tags_index().into_keys().collect();
        for tag in all_tags {
            let route = format!("tags/{tag}/");
            let ctx = PageContext {
                site: &loaded.config,
                locale,
                active_locales: &active_locales,
                bundle,
                assets: &assets,
                route: &route,
                active_nav: "projects",
                title: format!("#{tag} — {}", bundle.meta.site_title),
                description: format!("{} #{tag}", bundle.sections.tag_single_prefix),
            };
            write_html(
                out_dir,
                locale,
                &route,
                &tag_single_page(&ctx, &tag, content).into_string(),
            )?;
            pages_written += 1;
        }

        // CV page
        let cv_ctx = PageContext {
            site: &loaded.config,
            locale,
            active_locales: &active_locales,
            bundle,
            assets: &assets,
            route: "cv/",
            active_nav: "cv",
            title: format!("{} — {}", bundle.cv.title, bundle.meta.site_title),
            description: bundle.cv.summary.clone(),
        };
        write_html(
            out_dir,
            locale,
            "cv/",
            &cv_page(&cv_ctx, content).into_string(),
        )?;
        pages_written += 1;

        // Feeds & Search Index per locale
        write_rss(out_dir, &loaded.config, locale, bundle, content)?;
        let search_entries = build_search_index(&loaded.config, locale, bundle, content);
        write_search_index(out_dir, locale, &search_entries)?;
    }

    // Root 404.html (GitHub Pages convention)
    let en_bundle = &loaded.locales[&Locale::En];
    let not_found_ctx = PageContext {
        site: &loaded.config,
        locale: Locale::En,
        active_locales: &active_locales,
        bundle: en_bundle,
        assets: &assets,
        route: "",
        active_nav: "",
        title: format!("404 — {}", en_bundle.meta.site_title),
        description: en_bundle.sections.not_found_body.clone(),
    };
    let nf_path = out_dir.join("404.html");
    fs::write(&nf_path, not_found_page(&not_found_ctx).into_string()).map_err(|source| {
        SiteError::Io {
            path: nf_path,
            source,
        }
    })?;
    pages_written += 1;

    // Sitemap & robots.txt
    write_sitemap_and_robots(out_dir, &loaded.config, &active_locales, &loaded.content)?;

    let en_content = &loaded.content[&Locale::En];
    Ok(BuildStats {
        locales: active_locales,
        pages_written,
        projects_per_locale: en_content.projects.len(),
        posts_per_locale: en_content.posts.len(),
    })
}
