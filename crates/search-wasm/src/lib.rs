use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchItem {
    pub title: String,
    pub description: String,
    pub url: String,
    pub kind: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub title: String,
    pub description: String,
    pub url: String,
    pub kind: String,
    pub tags: Vec<String>,
    pub score: i32,
}

#[wasm_bindgen]
pub struct SearchEngine {
    items: Vec<SearchItem>,
}

#[wasm_bindgen]
impl SearchEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(index_json: &str) -> Result<SearchEngine, JsValue> {
        let items: Vec<SearchItem> = serde_json::from_str(index_json)
            .map_err(|e| JsValue::from_str(&format!("Invalid search index JSON: {e}")))?;
        Ok(SearchEngine { items })
    }

    pub fn search(&self, query: &str, limit: usize) -> String {
        let hits = self.search_internal(query, limit);
        serde_json::to_string(&hits).unwrap_or_else(|_| "[]".to_string())
    }
}

impl SearchEngine {
    pub fn from_items(items: Vec<SearchItem>) -> Self {
        Self { items }
    }

    pub fn search_internal(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self
                .items
                .iter()
                .take(limit)
                .map(|item| SearchHit {
                    title: item.title.clone(),
                    description: item.description.clone(),
                    url: item.url.clone(),
                    kind: item.kind.clone(),
                    tags: item.tags.clone(),
                    score: 0,
                })
                .collect();
        }

        let tokens: Vec<&str> = q.split_whitespace().collect();
        let mut scored: Vec<SearchHit> = self
            .items
            .iter()
            .filter_map(|item| {
                let score = score_item(item, &tokens);
                if score > 0 {
                    Some(SearchHit {
                        title: item.title.clone(),
                        description: item.description.clone(),
                        url: item.url.clone(),
                        kind: item.kind.clone(),
                        tags: item.tags.clone(),
                        score,
                    })
                } else {
                    None
                }
            })
            .collect();

        scored.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.title.cmp(&b.title)));
        scored.truncate(limit);
        scored
    }
}

fn score_item(item: &SearchItem, tokens: &[&str]) -> i32 {
    let title = item.title.to_lowercase();
    let desc = item.description.to_lowercase();
    let tags: Vec<String> = item.tags.iter().map(|t| t.to_lowercase()).collect();

    let mut total = 0;
    for &tok in tokens {
        let mut token_score = 0;
        if title == tok {
            token_score += 120;
        } else if title.starts_with(tok) {
            token_score += 80;
        } else if title.contains(tok) {
            token_score += 55;
        } else if let Some(s) = fuzzy_subsequence(&title, tok) {
            token_score += s;
        }

        for tag in &tags {
            if tag == tok {
                token_score += 65;
            } else if tag.contains(tok) {
                token_score += 35;
            }
        }

        if desc.contains(tok) {
            token_score += 20;
        }

        if token_score == 0 {
            return 0;
        }
        total += token_score;
    }
    total
}

/// Returns a small positive score if all characters of `needle` appear in order in `haystack`.
fn fuzzy_subsequence(haystack: &str, needle: &str) -> Option<i32> {
    let mut h_chars = haystack.chars();
    let mut consecutive = 0;
    let mut bonus = 0;
    for nc in needle.chars() {
        let mut found = false;
        let mut step = 0;
        for hc in h_chars.by_ref() {
            step += 1;
            if hc == nc {
                found = true;
                if step == 1 {
                    consecutive += 1;
                    bonus += consecutive * 3;
                } else {
                    consecutive = 0;
                }
                break;
            }
        }
        if !found {
            return None;
        }
    }
    Some(15 + bonus)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> SearchEngine {
        SearchEngine::from_items(vec![
            SearchItem {
                title: "rudist".into(),
                description: "Redis-compatible server built in Rust".into(),
                url: "/projects/rudist/".into(),
                kind: "project".into(),
                tags: vec!["rust".into(), "redis".into()],
            },
            SearchItem {
                title: "http-ctoy".into(),
                description: "Toy HTTP server written in C".into(),
                url: "/projects/http-ctoy/".into(),
                kind: "project".into(),
                tags: vec!["c".into(), "networking".into()],
            },
        ])
    }

    #[test]
    fn ranks_exact_and_fuzzy_matches() {
        let engine = fixture();
        let hits = engine.search_internal("rdst", 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "rudist");
    }

    #[test]
    fn matches_by_tag() {
        let engine = fixture();
        let hits = engine.search_internal("networking", 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "http-ctoy");
    }
}
