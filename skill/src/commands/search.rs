//! `skillherd search` — Search skill names and descriptions.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::cli::SearchArgs;
use crate::error::{Error, Result};
use crate::library;
use crate::paths::Paths;

const COMPACT_LIMIT: usize = 5;

struct Hit {
    name: String,
    description: String,
    exact_name: bool,
    name_phrase: bool,
    description_phrase: bool,
    terms: Vec<(bool, bool)>,
    score: f64,
    name_score: f64,
}

impl Hit {
    fn matched(&self) -> &'static str {
        let in_name = self.name_phrase || self.terms.iter().any(|&(n, _)| n);
        let in_description = self.description_phrase || self.terms.iter().any(|&(_, d)| d);
        match (in_name, in_description) {
            (true, true) => "name+description",
            (true, false) => "name",
            _ => "description",
        }
    }
}

pub fn run(args: &SearchArgs, paths: &Paths, full: bool) -> Result<Value> {
    let query = args.query.join(" ");
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Err(Error::usage(
            "`search` needs a non-empty query; `skillherd list --all` prints the whole catalog",
        ));
    }

    let terms: BTreeSet<_> = words(&needle).filter(|word| !filler(word)).collect();
    let descriptions = library::descriptions(paths)?;
    let mut frequency = vec![0; terms.len()];
    let catalog_size = descriptions.len();
    let mut hits = Vec::new();
    for (name, description) in descriptions {
        let lower_name = name.to_lowercase();
        let lower_description = description.to_lowercase();
        let exact_name = lower_name == needle;
        let name_phrase = exact_name || !terms.is_empty() && lower_name.contains(&needle);
        let description_phrase = !terms.is_empty() && lower_description.contains(&needle);
        let matches: Vec<_> = terms
            .iter()
            .zip(&mut frequency)
            .map(|(term, frequency)| {
                let in_name = name_phrase || words(&lower_name).any(|word| related(term, word));
                let in_description =
                    description_phrase || words(&lower_description).any(|word| related(term, word));
                *frequency += usize::from(in_name || in_description);
                (in_name, in_description)
            })
            .collect();
        if name_phrase || description_phrase || matches.iter().any(|&(n, d)| n || d) {
            hits.push(Hit {
                name,
                description,
                exact_name,
                name_phrase,
                description_phrase,
                terms: matches,
                score: 0.0,
                name_score: 0.0,
            });
        }
    }

    // Smoothed inverse document frequency. Count every term at most once
    // per entry, regardless of how often it appears in the description.
    let weights: Vec<_> = frequency
        .into_iter()
        .map(|count| 1.0 + ((catalog_size + 1) as f64 / (count + 1) as f64).ln())
        .collect();
    for hit in &mut hits {
        let name = hit.name.to_ascii_lowercase();
        for ((term, &(in_name, in_description)), &weight) in
            terms.iter().zip(&hit.terms).zip(&weights)
        {
            if in_name || in_description {
                hit.score += weight;
            }
            // A compound name such as "slideshow" breaks ties with
            // description matches for "slides"; it does not add a new hit.
            if in_name
                || in_description
                    && term.len() >= 4
                    && words(&name).any(|word| word.starts_with(term))
            {
                hit.name_score += weight;
            }
        }
    }
    // A stable sort keeps the library's alphabetical order on ties.
    hits.sort_by(|a, b| {
        b.exact_name
            .cmp(&a.exact_name)
            .then_with(|| b.score.total_cmp(&a.score))
            .then_with(|| b.name_phrase.cmp(&a.name_phrase))
            .then_with(|| b.name_score.total_cmp(&a.name_score))
            .then_with(|| b.description_phrase.cmp(&a.description_phrase))
    });

    let count = hits.len();
    if args.names {
        let names: Vec<_> = hits.into_iter().map(|hit| hit.name).collect();
        return Ok(json!({ "query": query, "count": count, "names": names }));
    }

    let partial = hits
        .first()
        .is_some_and(|best| best.terms.iter().any(|&(n, d)| !(n || d)));
    if !full && let Some(best) = hits.first() {
        let score = best.score;
        hits.retain(|hit| hit.score.total_cmp(&score).is_eq());
        hits.truncate(COMPACT_LIMIT);
    }
    let skills: Vec<_> = hits
        .into_iter()
        .map(|hit| json!({ "name": hit.name, "description": hit.description, "match": hit.matched() }))
        .collect();
    let mut report = json!({ "query": query, "count": count, "skills": skills });
    if !full {
        report["partial"] = json!(partial);
    }
    Ok(report)
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

fn related(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    // Common English inflections, including write/writing and scaffold/
    // scaffolding. Arbitrary prefixes would also join repo and reporting.
    short.len() >= 4
        && short.is_ascii()
        && (matches!(long.strip_prefix(short), Some("s" | "es" | "ed" | "ing"))
            || short
                .strip_suffix('e')
                .is_some_and(|base| matches!(long.strip_prefix(base), Some("ed" | "ing"))))
}

fn filler(word: &str) -> bool {
    // Conversational glue is often *rare* in skill descriptions (e.g. "my"
    // and "help"), so its document frequency alone would give it too much weight.
    const FILLER: &str = "a an and before can for help how i in is it me my of on or please that the this to up we with you";
    FILLER.split_ascii_whitespace().any(|filler| filler == word)
}
