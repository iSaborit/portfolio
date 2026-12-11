use std::fs;
use std::path::PathBuf;

use site_gen::build::{build_site, check_site};
use tempfile::tempdir;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn strict_i18n_and_link_checks_pass() {
    let issues = check_site(&repo_root(), true).expect("strict site check should pass");
    assert!(issues.is_empty(), "expected zero i18n issues");
}

#[test]
fn full_multilingual_build_generates_expected_artifacts() {
    let tmp = tempdir().expect("tempdir");
    let stats = build_site(&repo_root(), tmp.path(), None).expect("site build should succeed");

    assert_eq!(stats.locales.len(), 4);
    assert_eq!(stats.projects_per_locale, 5);
    assert_eq!(stats.posts_per_locale, 1);

    // Core files across all 4 locales
    for expected in [
        "index.html",
        "cv/index.html",
        "projects/rudist/index.html",
        "blog/useless-projects/index.html",
        "rss.xml",
        "fr/index.html",
        "fr/cv/index.html",
        "fr/projects/rudist/index.html",
        "fr/blog/useless-projects/index.html",
        "fr/rss.xml",
        "es/index.html",
        "es/cv/index.html",
        "es/projects/rudist/index.html",
        "es/blog/useless-projects/index.html",
        "es/rss.xml",
        "ca/index.html",
        "ca/cv/index.html",
        "ca/projects/rudist/index.html",
        "ca/blog/useless-projects/index.html",
        "ca/rss.xml",
        "search-index.en.json",
        "search-index.fr.json",
        "search-index.es.json",
        "search-index.ca.json",
        "sitemap.xml",
        "robots.txt",
        "404.html",
    ] {
        assert!(
            tmp.path().join(expected).exists(),
            "missing generated artifact: {expected}"
        );
    }

    // Verify hreflang & resolved internal links in localized blog post
    let es_post = fs::read_to_string(tmp.path().join("es/blog/useless-projects/index.html"))
        .expect("read es post");
    assert!(es_post.contains(r#"hreflang="ca""#));
    assert!(es_post.contains(r#"href="/portfolio/es/projects/custom-top/""#));
    assert!(!es_post.contains("@/projects/"));

    // Verify sitemap includes xhtml:link hreflang alternates
    let sitemap = fs::read_to_string(tmp.path().join("sitemap.xml")).expect("read sitemap");
    assert!(sitemap.contains(r#"hreflang="fr""#));
    assert!(sitemap.contains(r#"hreflang="x-default""#));
}
