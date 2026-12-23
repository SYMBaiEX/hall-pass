//! Explicit online source discovery for course authors.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, time::Duration};

#[derive(Deserialize)]
struct SearchResponse {
    results: Vec<SearchResult>,
}

#[derive(Deserialize)]
struct SearchResult {
    url: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    highlights: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct Candidate {
    pub url: String,
    pub title: String,
    pub highlights: Vec<String>,
}

fn candidates(response: SearchResponse) -> Vec<Candidate> {
    let mut seen = HashSet::new();
    response
        .results
        .into_iter()
        .filter_map(|result| {
            let url = url::Url::parse(&result.url).ok()?;
            if url.scheme() != "https"
                || url.host().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
                || !seen.insert(url.to_string())
            {
                return None;
            }
            Some(Candidate {
                url: url.to_string(),
                title: result.title.unwrap_or_default().chars().take(200).collect(),
                highlights: result
                    .highlights
                    .unwrap_or_default()
                    .into_iter()
                    .take(3)
                    .map(|text| text.chars().take(800).collect())
                    .collect(),
            })
        })
        .take(5)
        .collect()
}

pub fn search(query: &str) -> Result<Vec<Candidate>> {
    ensure!(
        !crate::registry::offline(),
        "Offline mode is on. Research requires a connection."
    );
    let query = query.trim();
    ensure!(
        !query.is_empty() && query.chars().count() <= 500,
        "Provide a research query of 1–500 characters."
    );
    let key = std::env::var("EXA_API_KEY").context("Set EXA_API_KEY to enable Exa research")?;
    ensure!(
        !key.trim().is_empty(),
        "Set EXA_API_KEY to enable Exa research"
    );
    let agent = ureq::Agent::new_with_config(
        crate::http_config()
            .timeout_global(Some(Duration::from_secs(15)))
            .max_redirects(0)
            .build(),
    );
    let body = serde_json::json!({
        "query": query,
        "type": "auto",
        "numResults": 5,
        "contents": {"highlights": {"maxCharacters": 800}}
    });
    let mut reply = agent
        .post("https://api.exa.ai/search")
        .header("x-api-key", key.trim())
        .content_type("application/json")
        .send(body.to_string())
        .map_err(|error| match error {
            ureq::Error::StatusCode(status) => {
                anyhow::anyhow!("Exa research failed (HTTP {status})")
            }
            _ => anyhow::anyhow!("Exa research unavailable. Check your connection and API key."),
        })?;
    let bytes = reply
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_to_vec()
        .context("Could not read Exa research response")?;
    let parsed = serde_json::from_slice(&bytes).context("Invalid Exa research response")?;
    Ok(candidates(parsed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_sources_that_cannot_be_used_as_lesson_citations() {
        let response = serde_json::from_value(serde_json::json!({"results":[
            {"url":"https://example.org/course","title":"Course","highlights":["An explanation"]},
            {"url":"https://example.org/course"},
            {"url":"http://example.org/insecure"},
            {"url":"https://user:password@example.org/private"},
            {"url":"javascript:alert(1)"},
            {"url":"https://example.org/reference","highlights":null}
        ]}))
        .unwrap();
        let found = candidates(response);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].title, "Course");
        assert_eq!(found[0].highlights, ["An explanation"]);
        assert_eq!(found[1].url, "https://example.org/reference");
    }
}
