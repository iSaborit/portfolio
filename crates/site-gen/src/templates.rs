use maud::{DOCTYPE, Markup, PreEscaped, html};

use crate::assets::AssetManifest;
use crate::config::SiteConfig;
use crate::content::{LocaleContent, Post, Project, ProjectStatus};
use crate::i18n::{Locale, LocaleBundle, format_date};
use crate::markdown::RenderedMarkdown;

pub struct PageContext<'a> {
    pub site: &'a SiteConfig,
    pub locale: Locale,
    pub active_locales: &'a [Locale],
    pub bundle: &'a LocaleBundle,
    pub assets: &'a AssetManifest,
    /// Route relative to locale root (e.g. `""`, `"projects/"`, `"projects/rudist/"`, `"cv/"`).
    pub route: &'a str,
    pub active_nav: &'a str,
    pub title: String,
    pub description: String,
}

fn status_label(status: ProjectStatus, bundle: &LocaleBundle) -> &str {
    match status {
        ProjectStatus::InProgress => &bundle.status.in_progress,
        ProjectStatus::Shipped => &bundle.status.shipped,
        ProjectStatus::SideQuest => &bundle.status.side_quest,
    }
}

pub fn base_layout(ctx: &PageContext<'_>, body_content: Markup) -> Markup {
    let canonical = ctx.site.abs_url(ctx.locale, ctx.route);
    let og_image = format!("{}{}", ctx.site.base_url, ctx.site.profile_image);
    let search_index_url = ctx
        .site
        .href(&format!("search-index.{}.json", ctx.locale.code()));
    let wasm_url = ctx.site.href("wasm/search_wasm.js");

    // Inline FOUC-free theme initializer
    let theme_init = PreEscaped(
        r#"(function(){try{var s=localStorage.getItem('theme');var d=window.matchMedia('(prefers-color-scheme: light)').matches?'dawn':'dark';document.documentElement.setAttribute('data-theme',s||d);}catch(e){document.documentElement.setAttribute('data-theme','dark');}})();"#,
    );

    // Language switch URLs for the Command Palette
    let lang_entries_json = serde_json::to_string(
        &ctx.active_locales
            .iter()
            .filter(|&&l| l != ctx.locale)
            .map(|&l| {
                serde_json::json!({
                    "code": l.code(),
                    "name": l.native_name(),
                    "url": ctx.site.localized_href(l, ctx.route),
                })
            })
            .collect::<Vec<_>>(),
    )
    .unwrap_or_else(|_| "[]".to_string());

    let palette_i18n_json = serde_json::to_string(&serde_json::json!({
        "groupPages": ctx.bundle.palette.group_pages,
        "groupProjects": ctx.bundle.palette.group_projects,
        "groupBlog": ctx.bundle.palette.group_blog,
        "groupActions": ctx.bundle.palette.group_actions,
        "actionToggleTheme": ctx.bundle.palette.action_toggle_theme,
        "actionCopyEmail": ctx.bundle.palette.action_copy_email,
        "actionPrintCv": ctx.bundle.palette.action_print_cv,
        "actionSwitchLang": ctx.bundle.palette.action_switch_lang,
        "noResults": ctx.bundle.palette.no_results,
        "copied": ctx.bundle.home.copied,
        "codeCopied": ctx.bundle.sections.code_copied,
        "copyCode": ctx.bundle.sections.copy_code,
        "email": ctx.site.email,
        "cvUrl": ctx.site.localized_href(ctx.locale, "cv/"),
    }))
    .unwrap_or_else(|_| "{}".to_string());

    let json_ld = serde_json::to_string(&serde_json::json!({
        "@context": "https://schema.org",
        "@type": "Person",
        "name": ctx.site.author,
        "url": ctx.site.abs_url(ctx.locale, ""),
        "sameAs": [ctx.site.github, ctx.site.linkedin],
        "jobTitle": ctx.bundle.meta.tagline,
    }))
    .unwrap_or_default();

    html! {
        (DOCTYPE)
        html lang=(ctx.locale.code()) data-theme="dark" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (ctx.title) }
                meta name="description" content=(ctx.description);
                meta name="author" content=(ctx.site.author);
                link rel="canonical" href=(canonical);

                @for &loc in ctx.active_locales {
                    link rel="alternate" hreflang=(loc.code()) href=(ctx.site.abs_url(loc, ctx.route));
                }
                link rel="alternate" hreflang="x-default" href=(ctx.site.abs_url(Locale::DEFAULT, ctx.route));

                meta property="og:title" content=(ctx.title);
                meta property="og:description" content=(ctx.description);
                meta property="og:type" content="website";
                meta property="og:url" content=(canonical);
                meta property="og:image" content=(og_image);
                meta name="theme-color" content="#191724";

                link rel="icon" type="image/png" href=(ctx.site.href(&ctx.site.profile_image));
                link rel="alternate" type="application/rss+xml" title=(format!("{} RSS", ctx.bundle.meta.site_title)) href=(ctx.site.localized_href(ctx.locale, "rss.xml"));

                // Google Fonts with preconnect + graceful system fallback
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="";
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500;600&family=Space+Grotesk:wght@500;600;700&display=swap";
                link rel="stylesheet" href=(ctx.site.href(&ctx.assets.css_path));

                script { (theme_init) }
                script type="application/ld+json" { (PreEscaped(json_ld)) }
            }
            body
                data-search-index=(search_index_url)
                data-wasm-url=(if ctx.assets.has_wasm { wasm_url.as_str() } else { "" })
                data-langs=(lang_entries_json)
                data-i18n=(palette_i18n_json)
            {
                a class="skip-link" href="#content" { (ctx.bundle.nav.skip_to_content) }

                header class="site-header" {
                    nav class="nav" aria-label="Primary" {
                        a class="nav-brand" href=(ctx.site.localized_href(ctx.locale, "")) {
                            span class="brand-dot" aria-hidden="true" {}
                            span { "isaborit" }
                            span class="brand-tilde" aria-hidden="true" { ":~" }
                        }

                        ul class="nav-links" {
                            li {
                                a href=(ctx.site.localized_href(ctx.locale, ""))
                                  class=(if ctx.active_nav == "home" { "active" } else { "" })
                                { (ctx.bundle.nav.home) }
                            }
                            li {
                                a href=(ctx.site.localized_href(ctx.locale, "projects/"))
                                  class=(if ctx.active_nav == "projects" { "active" } else { "" })
                                { (ctx.bundle.nav.projects) }
                            }
                            li {
                                a href=(ctx.site.localized_href(ctx.locale, "blog/"))
                                  class=(if ctx.active_nav == "blog" { "active" } else { "" })
                                { (ctx.bundle.nav.blog) }
                            }
                            li {
                                a href=(ctx.site.localized_href(ctx.locale, "cv/"))
                                  class=(if ctx.active_nav == "cv" { "active" } else { "" })
                                { (ctx.bundle.nav.cv) }
                            }
                        }

                        div class="nav-controls" {
                            button
                                type="button"
                                class="icon-btn cmd-trigger"
                                id="open-palette"
                                aria-label=(ctx.bundle.nav.search_button)
                                title=(format!("{} (⌘K / Ctrl+K)", ctx.bundle.nav.search_button))
                            {
                                span class="cmd-label" { (ctx.bundle.nav.search_button) }
                                kbd { "⌘K" }
                            }

                            div class="lang-switch" role="navigation" aria-label=(ctx.bundle.nav.language_label) {
                                @for &loc in ctx.active_locales {
                                    @if loc == ctx.locale {
                                        span class="lang-pill active" aria-current="true" { (loc.short_label()) }
                                    } @else {
                                        a class="lang-pill" href=(ctx.site.localized_href(loc, ctx.route)) hreflang=(loc.code()) title=(loc.native_name()) {
                                            (loc.short_label())
                                        }
                                    }
                                }
                            }

                            button
                                type="button"
                                class="icon-btn theme-toggle"
                                id="theme-toggle"
                                aria-label=(ctx.bundle.nav.theme_toggle)
                                title=(ctx.bundle.nav.theme_toggle)
                            {
                                span class="icon-sun" aria-hidden="true" { "☀" }
                                span class="icon-moon" aria-hidden="true" { "☾" }
                            }
                        }
                    }
                }

                main id="content" class="container" {
                    (body_content)
                }

                footer class="site-footer" {
                    div class="container footer-grid" {
                        div class="footer-brand-col" {
                            span class="footer-name" { (ctx.site.author) }
                            p class="footer-built" { (ctx.bundle.footer.built_with) }
                        }
                        nav class="footer-nav" aria-label="Footer" {
                            a href=(ctx.site.localized_href(ctx.locale, "")) { (ctx.bundle.nav.home) }
                            a href=(ctx.site.localized_href(ctx.locale, "projects/")) { (ctx.bundle.nav.projects) }
                            a href=(ctx.site.localized_href(ctx.locale, "blog/")) { (ctx.bundle.nav.blog) }
                            a href=(ctx.site.localized_href(ctx.locale, "cv/")) { (ctx.bundle.nav.cv) }
                            a href=(ctx.site.localized_href(ctx.locale, "rss.xml")) { "RSS" }
                            a href=(ctx.site.github) target="_blank" rel="noopener noreferrer" { "GitHub" }
                            a href=(ctx.site.linkedin) target="_blank" rel="noopener noreferrer" { "LinkedIn" }
                        }
                    }
                    div class="container footer-bottom" {
                        span { "© 2026 " (ctx.site.author) }
                        span class="mono-dim" { "Rosé Pine · EN / FR / ES / CA" }
                    }
                }

                // Command Palette Modal
                div class="palette-backdrop" id="palette-backdrop" hidden="" {
                    div class="palette-modal" role="dialog" aria-modal="true" aria-label=(ctx.bundle.palette.title) {
                        div class="palette-input-wrap" {
                            span class="palette-prompt" aria-hidden="true" { ">" }
                            input
                                type="text"
                                id="palette-input"
                                class="palette-input"
                                placeholder=(ctx.bundle.nav.search_placeholder)
                                autocomplete="off"
                                spellcheck="false";
                            kbd class="palette-esc" { "ESC" }
                        }
                        div class="palette-results" id="palette-results" role="listbox" {}
                        div class="palette-footer" {
                            span { kbd { "↑↓" } " " (ctx.bundle.palette.hint_navigate) }
                            span { kbd { "↵" } " " (ctx.bundle.palette.hint_select) }
                            span { kbd { "ESC" } " " (ctx.bundle.palette.hint_close) }
                        }
                    }
                }

                script type="module" src=(ctx.site.href(&ctx.assets.js_path)) {}
            }
        }
    }
}

pub fn home_page(ctx: &PageContext<'_>, content: &LocaleContent) -> Markup {
    let featured: Vec<&Project> = content
        .projects
        .iter()
        .filter(|p| p.frontmatter.featured)
        .chain(content.projects.iter().filter(|p| !p.frontmatter.featured))
        .take(5)
        .collect();

    let body = html! {
        section class="hero-grid" {
            div class="hero-main" {
                div class="availability-badge" {
                    span class="pulse-dot" aria-hidden="true" {}
                    span { (ctx.bundle.meta.availability) }
                }
                h1 class="hero-title" { (ctx.site.author) }
                p class="hero-tagline" { (ctx.bundle.meta.tagline) }
                p class="hero-intro" { (ctx.bundle.meta.hero_intro) }
                div class="hero-actions" {
                    a class="btn btn-primary" href=(ctx.site.localized_href(ctx.locale, "projects/")) {
                        (ctx.bundle.home.cta_projects) " →"
                    }
                    a class="btn btn-secondary" href=(ctx.site.localized_href(ctx.locale, "cv/")) {
                        (ctx.bundle.home.cta_cv)
                    }
                    a class="btn btn-ghost" href="#contact" {
                        (ctx.bundle.home.cta_contact)
                    }
                }
            }

            aside class="hero-card" {
                div class="portrait-wrap" {
                    img
                        class="portrait"
                        src=(ctx.site.href(&ctx.site.profile_image))
                        alt=(ctx.site.author)
                        width="160"
                        height="160";
                }
                dl class="spec-list" {
                    div class="spec-row" {
                        dt { (ctx.bundle.home.spec_location) }
                        dd { (ctx.site.location) }
                    }
                    div class="spec-row" {
                        dt { (ctx.bundle.home.spec_focus) }
                        dd { (ctx.bundle.home.spec_focus_value) }
                    }
                    div class="spec-row" {
                        dt { (ctx.bundle.home.spec_stack) }
                        dd class="mono" { (ctx.bundle.home.spec_stack_value) }
                    }
                    div class="spec-row" {
                        dt { (ctx.bundle.home.spec_status) }
                        dd class="accent-gold" { (ctx.bundle.home.spec_status_value) }
                    }
                }
            }
        }

        // Featured Projects — Bento Grid
        section class="section" id="projects" {
            div class="section-head" {
                h2 { (ctx.bundle.home.projects_title) }
                a class="section-more" href=(ctx.site.localized_href(ctx.locale, "projects/")) {
                    (ctx.bundle.home.projects_all) " →"
                }
            }
            div class="bento-grid" {
                @for (idx, project) in featured.iter().enumerate() {
                    article class=(if idx == 0 { "bento-card bento-wide" } else { "bento-card" }) {
                        div class="card-top" {
                            span class=(format!("status-pill {}", project.frontmatter.status.css_class())) {
                                (status_label(project.frontmatter.status, ctx.bundle))
                            }
                            span class="card-date mono" { (format_date(&project.frontmatter.date, ctx.locale)) }
                        }
                        h3 class="card-title" {
                            a href=(ctx.site.localized_href(ctx.locale, &format!("projects/{}/", project.slug))) {
                                (project.frontmatter.title)
                            }
                        }
                        p class="card-desc" { (project.frontmatter.description) }
                        div class="card-bottom" {
                            div class="tag-row" {
                                @for tag in &project.frontmatter.tags {
                                    a class="tag" href=(ctx.site.localized_href(ctx.locale, &format!("tags/{tag}/"))) { (tag) }
                                }
                            }
                            @if let Some(ref gh) = project.frontmatter.github {
                                a class="card-ext" href=(gh) target="_blank" rel="noopener noreferrer" {
                                    (ctx.bundle.sections.source_code) " ↗"
                                }
                            }
                        }
                    }
                }
            }
        }

        // About & Focus Areas (2-column)
        section class="section split-section" id="about" {
            div class="about-col" {
                div class="section-head" {
                    h2 { (ctx.bundle.home.about_title) }
                }
                @for para in &ctx.bundle.home.about_paragraphs {
                    p class="prose-p" { (para) }
                }
            }
            div class="focus-col" {
                div class="section-head" {
                    h2 { (ctx.bundle.home.focus_title) }
                }
                ul class="focus-list" {
                    @for item in &ctx.bundle.home.focus_items {
                        li { (item) }
                    }
                }
            }
        }

        // Experience Timeline (condensed, links to full CV)
        section class="section" id="experience" {
            div class="section-head" {
                h2 { (ctx.bundle.home.experience_title) }
                a class="section-more" href=(ctx.site.localized_href(ctx.locale, "cv/")) {
                    (ctx.bundle.home.experience_full_cv) " →"
                }
            }
            div class="timeline" {
                @for exp in &ctx.site.experience {
                    @if let Some(copy) = ctx.bundle.experience_copy(&exp.id) {
                        article class="timeline-item" {
                            div class="timeline-dot" aria-hidden="true" {}
                            div class="timeline-head" {
                                h3 { (exp.company) }
                                span class="timeline-period mono" { (copy.period) }
                            }
                            p class="timeline-role" { (copy.role) }
                            ul class="timeline-highlights" {
                                @for hl in &copy.highlights {
                                    li { (hl) }
                                }
                            }
                            div class="tag-row" {
                                @for tech in &exp.tech {
                                    span class="tag tag-static" { (tech) }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Latest Writing
        @if !content.posts.is_empty() {
            section class="section" id="writing" {
                div class="section-head" {
                    h2 { (ctx.bundle.home.blog_title) }
                    a class="section-more" href=(ctx.site.localized_href(ctx.locale, "blog/")) {
                        (ctx.bundle.home.blog_all) " →"
                    }
                }
                div class="post-list" {
                    @for post in content.posts.iter().take(3) {
                        a class="post-row" href=(ctx.site.localized_href(ctx.locale, &format!("blog/{}/", post.slug))) {
                            span class="post-date mono" { (format_date(&post.frontmatter.date, ctx.locale)) }
                            div class="post-info" {
                                h3 class="post-row-title" { (post.frontmatter.title) }
                                p class="post-row-desc" { (post.frontmatter.description) }
                            }
                            span class="post-read mono" { (post.reading_minutes) " " (ctx.bundle.sections.min_read) }
                        }
                    }
                }
            }
        }

        // Contact
        section class="section contact-card" id="contact" {
            h2 { (ctx.bundle.home.contact_title) }
            p class="prose-p" { (ctx.bundle.home.contact_body) }
            div class="contact-actions" {
                a class="btn btn-primary" href=(format!("mailto:{}", ctx.site.email)) {
                    (ctx.bundle.home.contact_personal_email)
                }
                button type="button" class="btn btn-secondary" data-copy-email=(ctx.site.email) {
                    (ctx.bundle.home.copy_email)
                }
                a class="btn btn-ghost" href=(format!("mailto:{}", ctx.site.univ_email)) {
                    (ctx.bundle.home.contact_univ_email)
                }
                a class="btn btn-ghost" href=(ctx.site.github) target="_blank" rel="noopener noreferrer" {
                    "GitHub ↗"
                }
                a class="btn btn-ghost" href=(ctx.site.linkedin) target="_blank" rel="noopener noreferrer" {
                    "LinkedIn ↗"
                }
            }
        }
    };

    base_layout(ctx, body)
}

pub fn projects_index_page(ctx: &PageContext<'_>, content: &LocaleContent) -> Markup {
    let body = html! {
        header class="page-header" {
            h1 { (ctx.bundle.sections.projects_title) }
            p class="page-subtitle" { (ctx.bundle.sections.projects_subtitle) }
        }
        div class="bento-grid" {
            @for project in &content.projects {
                article class="bento-card" {
                    div class="card-top" {
                        span class=(format!("status-pill {}", project.frontmatter.status.css_class())) {
                            (status_label(project.frontmatter.status, ctx.bundle))
                        }
                        span class="card-date mono" { (format_date(&project.frontmatter.date, ctx.locale)) }
                    }
                    h2 class="card-title" {
                        a href=(ctx.site.localized_href(ctx.locale, &format!("projects/{}/", project.slug))) {
                            (project.frontmatter.title)
                        }
                    }
                    p class="card-desc" { (project.frontmatter.description) }
                    div class="card-bottom" {
                        div class="tag-row" {
                            @for tag in &project.frontmatter.tags {
                                a class="tag" href=(ctx.site.localized_href(ctx.locale, &format!("tags/{tag}/"))) { (tag) }
                            }
                        }
                        @if let Some(ref gh) = project.frontmatter.github {
                            a class="card-ext" href=(gh) target="_blank" rel="noopener noreferrer" {
                                (ctx.bundle.sections.source_code) " ↗"
                            }
                        }
                    }
                }
            }
        }
    };
    base_layout(ctx, body)
}

pub fn project_detail_page(
    ctx: &PageContext<'_>,
    project: &Project,
    rendered: &RenderedMarkdown,
) -> Markup {
    let body = html! {
        article class="article-shell" {
            header class="article-header" {
                div class="article-meta-row" {
                    span class=(format!("status-pill {}", project.frontmatter.status.css_class())) {
                        (status_label(project.frontmatter.status, ctx.bundle))
                    }
                    span class="mono" { (format_date(&project.frontmatter.date, ctx.locale)) }
                    span class="mono" { (project.reading_minutes) " " (ctx.bundle.sections.min_read) }
                }
                h1 { (project.frontmatter.title) }
                p class="article-lead" { (project.frontmatter.description) }
                div class="article-bar" {
                    div class="tag-row" {
                        @for tag in &project.frontmatter.tags {
                            a class="tag" href=(ctx.site.localized_href(ctx.locale, &format!("tags/{tag}/"))) { (tag) }
                        }
                    }
                    @if let Some(ref gh) = project.frontmatter.github {
                        a class="btn btn-secondary btn-sm" href=(gh) target="_blank" rel="noopener noreferrer" {
                            (ctx.bundle.sections.source_code) " ↗"
                        }
                    }
                }
            }

            div class="prose" {
                (PreEscaped(&rendered.html))
            }

            nav class="article-footer-nav" {
                a href=(ctx.site.localized_href(ctx.locale, "projects/")) {
                    "← " (ctx.bundle.sections.all_projects)
                }
            }
        }
    };
    base_layout(ctx, body)
}

pub fn blog_index_page(ctx: &PageContext<'_>, content: &LocaleContent) -> Markup {
    let body = html! {
        header class="page-header" {
            h1 { (ctx.bundle.sections.blog_title) }
            p class="page-subtitle" { (ctx.bundle.sections.blog_subtitle) }
        }
        div class="post-list" {
            @for post in &content.posts {
                a class="post-row" href=(ctx.site.localized_href(ctx.locale, &format!("blog/{}/", post.slug))) {
                    span class="post-date mono" { (format_date(&post.frontmatter.date, ctx.locale)) }
                    div class="post-info" {
                        h2 class="post-row-title" { (post.frontmatter.title) }
                        p class="post-row-desc" { (post.frontmatter.description) }
                        div class="tag-row" {
                            @for tag in &post.frontmatter.tags {
                                span class="tag tag-static" { (tag) }
                            }
                        }
                    }
                    span class="post-read mono" { (post.reading_minutes) " " (ctx.bundle.sections.min_read) }
                }
            }
        }
    };
    base_layout(ctx, body)
}

pub fn post_detail_page(
    ctx: &PageContext<'_>,
    post: &Post,
    rendered: &RenderedMarkdown,
    prev: Option<&Post>,
    next: Option<&Post>,
) -> Markup {
    let has_toc = !rendered.toc.is_empty();
    let body = html! {
        div class="reading-progress" id="reading-progress" aria-hidden="true" {}
        div class=(if has_toc { "editorial-grid" } else { "article-shell" }) {
            article class="article-main" {
                header class="article-header" {
                    div class="article-meta-row" {
                        span class="mono" { (format_date(&post.frontmatter.date, ctx.locale)) }
                        span class="mono" { "·" }
                        span class="mono" { (post.reading_minutes) " " (ctx.bundle.sections.min_read) }
                    }
                    h1 { (post.frontmatter.title) }
                    p class="article-lead" { (post.frontmatter.description) }
                    div class="tag-row" {
                        @for tag in &post.frontmatter.tags {
                            a class="tag" href=(ctx.site.localized_href(ctx.locale, &format!("tags/{tag}/"))) { (tag) }
                        }
                    }
                }

                div class="prose" {
                    (PreEscaped(&rendered.html))
                }

                nav class="article-footer-nav" {
                    a href=(ctx.site.localized_href(ctx.locale, "blog/")) {
                        "← " (ctx.bundle.sections.all_posts)
                    }
                    div class="prev-next" {
                        @if let Some(p) = prev {
                            a href=(ctx.site.localized_href(ctx.locale, &format!("blog/{}/", p.slug))) {
                                "← " (ctx.bundle.sections.prev_post) ": " (p.frontmatter.title)
                            }
                        }
                        @if let Some(n) = next {
                            a href=(ctx.site.localized_href(ctx.locale, &format!("blog/{}/", n.slug))) {
                                (ctx.bundle.sections.next_post) ": " (n.frontmatter.title) " →"
                            }
                        }
                    }
                }
            }

            @if has_toc {
                aside class="toc-sidebar" aria-label=(ctx.bundle.sections.toc_title) {
                    p class="toc-title" { (ctx.bundle.sections.toc_title) }
                    ul class="toc-list" {
                        @for item in &rendered.toc {
                            li class=(if item.level == 3 { "toc-sub" } else { "" }) {
                                a href=(format!("#{}", item.id)) { (item.title) }
                            }
                        }
                    }
                }
            }
        }
    };
    base_layout(ctx, body)
}

pub fn tags_index_page(ctx: &PageContext<'_>, content: &LocaleContent) -> Markup {
    let counts = content.tags_index();
    let body = html! {
        header class="page-header" {
            h1 { (ctx.bundle.sections.tags_title) }
            p class="page-subtitle" { (ctx.bundle.sections.tags_subtitle) }
        }
        div class="tags-cloud" {
            @for (tag, count) in counts {
                a class="tag-chip" href=(ctx.site.localized_href(ctx.locale, &format!("tags/{tag}/"))) {
                    span { "#" (tag) }
                    span class="tag-count mono" { (count) }
                }
            }
        }
    };
    base_layout(ctx, body)
}

pub fn tag_single_page(ctx: &PageContext<'_>, tag: &str, content: &LocaleContent) -> Markup {
    let matching_projects: Vec<&Project> = content
        .projects
        .iter()
        .filter(|p| p.frontmatter.tags.iter().any(|t| t == tag))
        .collect();
    let matching_posts: Vec<&Post> = content
        .posts
        .iter()
        .filter(|p| p.frontmatter.tags.iter().any(|t| t == tag))
        .collect();

    let body = html! {
        header class="page-header" {
            p class="eyebrow mono" { (ctx.bundle.sections.tag_single_prefix) }
            h1 { "#" (tag) }
        }

        @if !matching_projects.is_empty() {
            section class="section" {
                h2 { (ctx.bundle.sections.projects_title) }
                div class="bento-grid" {
                    @for project in matching_projects {
                        article class="bento-card" {
                            div class="card-top" {
                                span class=(format!("status-pill {}", project.frontmatter.status.css_class())) {
                                    (status_label(project.frontmatter.status, ctx.bundle))
                                }
                                span class="card-date mono" { (format_date(&project.frontmatter.date, ctx.locale)) }
                            }
                            h3 class="card-title" {
                                a href=(ctx.site.localized_href(ctx.locale, &format!("projects/{}/", project.slug))) {
                                    (project.frontmatter.title)
                                }
                            }
                            p class="card-desc" { (project.frontmatter.description) }
                        }
                    }
                }
            }
        }

        @if !matching_posts.is_empty() {
            section class="section" {
                h2 { (ctx.bundle.sections.blog_title) }
                div class="post-list" {
                    @for post in matching_posts {
                        a class="post-row" href=(ctx.site.localized_href(ctx.locale, &format!("blog/{}/", post.slug))) {
                            span class="post-date mono" { (format_date(&post.frontmatter.date, ctx.locale)) }
                            div class="post-info" {
                                h3 class="post-row-title" { (post.frontmatter.title) }
                                p class="post-row-desc" { (post.frontmatter.description) }
                            }
                        }
                    }
                }
            }
        }
    };
    base_layout(ctx, body)
}

pub fn cv_page(ctx: &PageContext<'_>, content: &LocaleContent) -> Markup {
    let body = html! {
        div class="cv-sheet" {
            header class="cv-header" {
                div {
                    h1 class="cv-name" { (ctx.site.author) }
                    p class="cv-tagline" { (ctx.bundle.meta.tagline) }
                    p class="cv-availability" { (ctx.bundle.meta.availability) }
                    div class="cv-meta-links mono" {
                        span { (ctx.site.location) }
                        span { "·" }
                        a href=(format!("mailto:{}", ctx.site.email)) { (ctx.site.email) }
                        span { "·" }
                        a href=(ctx.site.github) target="_blank" rel="noopener noreferrer" { (ctx.site.github_handle) }
                        span { "·" }
                        a href=(ctx.site.linkedin) target="_blank" rel="noopener noreferrer" { "LinkedIn" }
                    }
                }
                button type="button" class="btn btn-primary no-print" id="print-cv" {
                    (ctx.bundle.cv.print_button)
                }
            }

            section class="cv-section" {
                h2 { (ctx.bundle.cv.summary_title) }
                p class="prose-p" { (ctx.bundle.cv.summary) }
            }

            section class="cv-section" {
                h2 { (ctx.bundle.cv.experience_title) }
                div class="timeline" {
                    @for exp in &ctx.site.experience {
                        @if let Some(copy) = ctx.bundle.experience_copy(&exp.id) {
                            article class="timeline-item" {
                                div class="timeline-dot" aria-hidden="true" {}
                                div class="timeline-head" {
                                    h3 { (exp.company) }
                                    span class="timeline-period mono" { (copy.period) }
                                }
                                p class="timeline-role" { (copy.role) }
                                ul class="timeline-highlights" {
                                    @for hl in &copy.highlights {
                                        li { (hl) }
                                    }
                                }
                                div class="tag-row" {
                                    @for tech in &exp.tech {
                                        span class="tag tag-static" { (tech) }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section class="cv-section" {
                h2 { (ctx.bundle.cv.education_title) }
                div class="timeline" {
                    @for edu in &ctx.site.education {
                        @if let Some(copy) = ctx.bundle.education_copy(&edu.id) {
                            article class="timeline-item" {
                                div class="timeline-dot" aria-hidden="true" {}
                                div class="timeline-head" {
                                    h3 { (edu.school) }
                                    span class="timeline-period mono" { (copy.period) }
                                }
                                p class="timeline-role" { (edu.program) }
                                ul class="timeline-highlights" {
                                    @for d in &copy.details {
                                        li { (d) }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section class="cv-section" {
                h2 { (ctx.bundle.cv.leadership_title) }
                div class="timeline" {
                    @for role in &ctx.site.roles {
                        @if let Some(copy) = ctx.bundle.role_copy(&role.id) {
                            article class="timeline-item" {
                                div class="timeline-dot" aria-hidden="true" {}
                                div class="timeline-head" {
                                    h3 { (role.organization) }
                                    span class="timeline-period mono" { (copy.period) }
                                }
                                p class="timeline-role" { (copy.role) }
                                ul class="timeline-highlights" {
                                    @for hl in &copy.highlights {
                                        li { (hl) }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div class="cv-two-col" {
                section class="cv-section" {
                    h2 { (ctx.bundle.cv.focus_title) }
                    ul class="focus-list" {
                        @for item in &ctx.bundle.home.focus_items {
                            li { (item) }
                        }
                    }
                }
                section class="cv-section" {
                    h2 { (ctx.bundle.cv.languages_title) }
                    ul class="lang-grid" {
                        @for lang in &ctx.site.languages {
                            @if let Some(copy) = ctx.bundle.language_copy(&lang.id) {
                                li class="lang-card" {
                                    span class="lang-code mono" { (lang.code) }
                                    div {
                                        strong { (copy.name) }
                                        span class="lang-level" { (copy.level) }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section class="cv-section" {
                h2 { (ctx.bundle.cv.projects_title) }
                ul class="cv-projects" {
                    @for project in &content.projects {
                        li {
                            a href=(ctx.site.localized_href(ctx.locale, &format!("projects/{}/", project.slug))) {
                                strong { (project.frontmatter.title) }
                            }
                            " — " (project.frontmatter.description)
                            @if let Some(ref gh) = project.frontmatter.github {
                                " "
                                a class="mono card-ext" href=(gh) target="_blank" rel="noopener noreferrer" { "[GitHub]" }
                            }
                        }
                    }
                }
            }
        }
    };
    base_layout(ctx, body)
}

pub fn not_found_page(ctx: &PageContext<'_>) -> Markup {
    let body = html! {
        section class="not-found" {
            p class="mono accent-love" { "ERR_NOT_FOUND" }
            h1 { (ctx.bundle.sections.not_found_title) }
            p class="prose-p" { (ctx.bundle.sections.not_found_body) }
            a class="btn btn-primary" href=(ctx.site.localized_href(ctx.locale, "")) {
                "← " (ctx.bundle.sections.back_home)
            }
        }
    };
    base_layout(ctx, body)
}
