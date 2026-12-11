use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

use pulldown_cmark::{CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

use crate::config::SiteConfig;
use crate::error::{Result, SiteError};
use crate::i18n::Locale;

static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();

fn syntax_set() -> &'static SyntaxSet {
    SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

#[derive(Debug, Clone)]
pub struct TocEntry {
    pub level: u8,
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone)]
pub struct RenderedMarkdown {
    pub html: String,
    pub toc: Vec<TocEntry>,
}

/// Known internal slugs used to validate `@/...` links at build time.
#[derive(Debug, Clone, Default)]
pub struct LinkValidator {
    pub project_slugs: HashSet<String>,
    pub post_slugs: HashSet<String>,
}

impl LinkValidator {
    pub fn resolve_internal(
        &self,
        raw_target: &str,
        locale: Locale,
        site: &SiteConfig,
        source_file: &Path,
    ) -> Result<String> {
        let path = raw_target.trim_start_matches("@/");
        let (path_part, anchor) = match path.split_once('#') {
            Some((p, a)) => (p, Some(a)),
            None => (path, None),
        };

        let route = match path_part {
            "_index.md" | "" => "".to_string(),
            "projects/_index.md" => "projects/".to_string(),
            "blog/_index.md" => "blog/".to_string(),
            "cv.md" => "cv/".to_string(),
            other if other.starts_with("projects/") && other.ends_with(".md") => {
                let slug = other
                    .trim_start_matches("projects/")
                    .trim_end_matches(".md");
                if !self.project_slugs.contains(slug) {
                    return Err(SiteError::BrokenLink {
                        source_file: source_file.to_path_buf(),
                        target: raw_target.to_string(),
                    });
                }
                format!("projects/{slug}/")
            }
            other if other.starts_with("blog/") && other.ends_with(".md") => {
                let slug = other.trim_start_matches("blog/").trim_end_matches(".md");
                if !self.post_slugs.contains(slug) {
                    return Err(SiteError::BrokenLink {
                        source_file: source_file.to_path_buf(),
                        target: raw_target.to_string(),
                    });
                }
                format!("blog/{slug}/")
            }
            _ => {
                return Err(SiteError::BrokenLink {
                    source_file: source_file.to_path_buf(),
                    target: raw_target.to_string(),
                });
            }
        };

        let mut href = site.localized_href(locale, &route);
        if let Some(a) = anchor {
            href.push('#');
            href.push_str(a);
        }
        Ok(href)
    }
}

pub fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

fn highlight_code(code: &str, lang: &str, copy_label: &str) -> String {
    let ss = syntax_set();
    let syntax = if lang.is_empty() {
        ss.find_syntax_plain_text()
    } else {
        ss.find_syntax_by_token(lang)
            .unwrap_or_else(|| ss.find_syntax_plain_text())
    };

    let mut generator = ClassedHTMLGenerator::new_with_class_style(
        syntax,
        ss,
        ClassStyle::SpacedPrefixed { prefix: "hl-" },
    );
    for line in LinesWithEndings::from(code) {
        let _ = generator.parse_html_for_line_which_includes_newline(line);
    }
    let highlighted = generator.finalize();
    let lang_badge = if lang.is_empty() { "text" } else { lang };

    format!(
        "<div class=\"code-block\"><div class=\"code-header\"><span class=\"code-lang\">{}</span><button type=\"button\" class=\"code-copy\" data-copy-code>{}</button></div><pre class=\"code-pre\"><code>{}</code></pre></div>",
        escape_html(lang_badge),
        escape_html(copy_label),
        highlighted
    )
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render_markdown(
    markdown: &str,
    locale: Locale,
    site: &SiteConfig,
    validator: &LinkValidator,
    source_file: &Path,
    copy_label: &str,
) -> Result<RenderedMarkdown> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_SMART_PUNCTUATION);

    let parser = Parser::new_ext(markdown, opts);
    let mut events: Vec<Event<'_>> = Vec::new();
    let mut toc: Vec<TocEntry> = Vec::new();
    let mut used_ids: HashSet<String> = HashSet::new();

    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();

    let mut in_heading: Option<HeadingLevel> = None;
    let mut heading_text = String::new();
    let mut heading_events: Vec<Event<'_>> = Vec::new();

    for event in parser {
        if in_code_block {
            match event {
                Event::End(TagEnd::CodeBlock) => {
                    let html = highlight_code(&code_buf, &code_lang, copy_label);
                    events.push(Event::Html(CowStr::Boxed(html.into_boxed_str())));
                    in_code_block = false;
                    code_lang.clear();
                    code_buf.clear();
                }
                Event::Text(t) | Event::Code(t) => {
                    code_buf.push_str(&t);
                }
                _ => {}
            }
            continue;
        }

        if let Some(level) = in_heading {
            match event {
                Event::End(TagEnd::Heading(_)) => {
                    let base_id = slugify(&heading_text);
                    let mut id = if base_id.is_empty() {
                        "section".to_string()
                    } else {
                        base_id.clone()
                    };
                    let mut n = 2;
                    while !used_ids.insert(id.clone()) {
                        id = format!("{base_id}-{n}");
                        n += 1;
                    }

                    let level_num = match level {
                        HeadingLevel::H1 => 1,
                        HeadingLevel::H2 => 2,
                        HeadingLevel::H3 => 3,
                        HeadingLevel::H4 => 4,
                        HeadingLevel::H5 => 5,
                        HeadingLevel::H6 => 6,
                    };
                    if level_num == 2 || level_num == 3 {
                        toc.push(TocEntry {
                            level: level_num,
                            id: id.clone(),
                            title: heading_text.trim().to_string(),
                        });
                    }

                    let mut inner_html = String::new();
                    pulldown_cmark::html::push_html(&mut inner_html, heading_events.drain(..));
                    let heading_html = format!(
                        "<h{lvl} id=\"{id}\"><a class=\"heading-anchor\" href=\"#{id}\" aria-hidden=\"true\">#</a>{inner}</h{lvl}>",
                        lvl = level_num,
                        id = escape_html(&id),
                        inner = inner_html
                    );
                    events.push(Event::Html(CowStr::Boxed(heading_html.into_boxed_str())));
                    in_heading = None;
                    heading_text.clear();
                }
                Event::Text(ref t) | Event::Code(ref t) => {
                    heading_text.push_str(t);
                    heading_events.push(event);
                }
                other => heading_events.push(other),
            }
            continue;
        }

        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_lang = match kind {
                    CodeBlockKind::Fenced(lang) => {
                        lang.split_whitespace().next().unwrap_or("").to_string()
                    }
                    CodeBlockKind::Indented => String::new(),
                };
            }
            Event::Start(Tag::Heading { level, .. }) => {
                in_heading = Some(level);
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                let resolved = if dest_url.starts_with("@/") {
                    let href = validator.resolve_internal(&dest_url, locale, site, source_file)?;
                    CowStr::Boxed(href.into_boxed_str())
                } else {
                    dest_url
                };
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: resolved,
                    title,
                    id,
                }));
            }
            other => events.push(other),
        }
    }

    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events.into_iter());
    Ok(RenderedMarkdown { html, toc })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_headings_cleanly() {
        assert_eq!(
            slugify("What ten hours of \"useless\" taught me"),
            "what-ten-hours-of-useless-taught-me"
        );
    }
}
