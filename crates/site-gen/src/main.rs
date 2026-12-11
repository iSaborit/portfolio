use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use site_gen::build::{build_site, check_site, load_site};
use site_gen::content::{I18nState, audit_i18n};
use site_gen::server::serve_site;

#[derive(Parser)]
#[command(
    name = "site-gen",
    about = "Custom Rust static site generator for Iker Saborit López's portfolio"
)]
struct Cli {
    /// Repository root directory
    #[arg(long, default_value = ".")]
    root: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Build the static site into the output directory
    Build {
        #[arg(long, default_value = "public")]
        out: PathBuf,
        #[arg(long)]
        base_url: Option<String>,
    },
    /// Serve the site locally with auto-rebuild on file changes
    Serve {
        #[arg(long, default_value = "public")]
        out: PathBuf,
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
    /// Validate schemas, internal links, markdown, and (optionally) full i18n parity
    Check {
        #[arg(long)]
        strict_i18n: bool,
    },
    /// Report missing or stale translations across fr, es, and ca
    I18nStatus,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Build { out, base_url } => {
            build_site(&cli.root, &out, base_url.as_deref()).map(|stats| {
                let langs: Vec<&str> = stats.locales.iter().map(|l| l.code()).collect();
                println!(
                    "Built {} pages across [{}] ({} projects, {} posts per locale) -> {}",
                    stats.pages_written,
                    langs.join(", "),
                    stats.projects_per_locale,
                    stats.posts_per_locale,
                    out.display()
                );
            })
        }
        Command::Serve { out, port } => serve_site(&cli.root, &out, port),
        Command::Check { strict_i18n } => check_site(&cli.root, strict_i18n).map(|issues| {
            if issues.is_empty() {
                println!("All checks passed (100% i18n parity).");
            } else {
                println!(
                    "Schema and links OK ({} pending i18n items; run `i18n-status` for details).",
                    issues.len()
                );
            }
        }),
        Command::I18nStatus => load_site(&cli.root, None, false).map(|loaded| {
            if let Some(en) = loaded.content.get(&site_gen::i18n::Locale::En) {
                println!("Canonical EN source hashes:");
                for p in &en.projects {
                    println!("  project/{:<14} {}", p.slug, p.raw_hash);
                }
                for p in &en.posts {
                    println!("  blog/{:<17} {}", p.slug, p.raw_hash);
                }
            }
            let issues = audit_i18n(&loaded.content);
            if issues.is_empty() {
                println!("\nAll translations (fr, es, ca) are complete and up to date.");
            } else {
                println!("\nPending translation items ({}):", issues.len());
                for issue in issues {
                    match issue.state {
                        I18nState::Missing => {
                            println!(
                                "  [MISSING] {}/{}/{}.md",
                                issue.locale.code(),
                                issue.kind,
                                issue.slug
                            );
                        }
                        I18nState::Stale { expected, actual } => {
                            println!(
                                "  [STALE]   {}/{}/{}.md (expected {}, got {:?})",
                                issue.locale.code(),
                                issue.kind,
                                issue.slug,
                                expected,
                                actual
                            );
                        }
                    }
                }
            }
        }),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
