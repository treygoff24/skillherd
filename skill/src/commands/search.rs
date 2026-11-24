//! `skillherd search` — Search skill names and descriptions.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::cli::SearchArgs;
use crate::error::{Error, Result};
use crate::library;
use crate::paths::Paths;

const COMPACT_LIMIT: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    coverage: usize,
    exact_name: bool,
    name_phrase: bool,
    description_phrase: bool,
    name_words: usize,
}

pub fn run(args: &SearchArgs, paths: &Paths, full: bool) -> Result<Value> {
    let query = args.query.join(" ");
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Err(Error::usage(
            "`search` needs a non-empty query; `skillherd list --all` prints the whole catalog",
        ));
    }

    let mut terms: BTreeSet<_> = words(&needle).filter(|word| !filler(word)).collect();
    if terms.is_empty() {
        terms.extend(words(&needle));
    }
    let split_query = words(&needle).count() > 1;

    let mut hits: Vec<_> = library::descriptions(paths)?
        .into_iter()
        .filter_map(|(name, description)| {
            let (rank, matched) = rank(&name, &description, &needle, &terms, split_query)?;
            Some((rank, name, description, matched))
        })
        .collect();
    // The library lists names in ascending order; keep that order on ties.
    hits.sort_by_key(|(rank, _, _, _)| Reverse(*rank));

    if args.names {
        let names: Vec<_> = hits.into_iter().map(|(_, name, _, _)| name).collect();
        return Ok(json!({
            "query": query,
            "count": names.len(),
            "names": names,
        }));
    }

    if !full && let Some((best, ..)) = hits.first() {
        let coverage = best.coverage;
        hits.retain(|(rank, ..)| rank.coverage == coverage);
        hits.truncate(COMPACT_LIMIT);
    }
    let skills: Vec<_> = hits
        .into_iter()
        .map(|(_, name, description, matched)| {
            json!({ "name": name, "description": description, "match": matched })
        })
        .collect();
    Ok(json!({ "query": query, "count": skills.len(), "skills": skills }))
}

fn rank(
    name: &str,
    description: &str,
    needle: &str,
    terms: &BTreeSet<&str>,
    split_query: bool,
) -> Option<(Rank, &'static str)> {
    let name = name.to_lowercase();
    let description = description.to_lowercase();
    let name_phrase = name.contains(needle);
    let description_phrase = description.contains(needle);
    let (name_words, description_words) = if split_query {
        (
            matching_words(&name, terms),
            matching_words(&description, terms),
        )
    } else {
        (BTreeSet::new(), BTreeSet::new())
    };
    let matched = match (
        name_phrase || !name_words.is_empty(),
        description_phrase || !description_words.is_empty(),
    ) {
        (true, true) => "name+description",
        (true, false) => "name",
        (false, true) => "description",
        (false, false) => return None,
    };
    let coverage = if name_phrase || description_phrase {
        terms.len()
    } else {
        name_words.union(&description_words).count()
    };
    Some((
        Rank {
            coverage,
            exact_name: name == needle,
            name_phrase,
            description_phrase,
            name_words: name_words.len(),
        },
        matched,
    ))
}

fn matching_words<'a>(text: &'a str, terms: &BTreeSet<&str>) -> BTreeSet<&'a str> {
    words(text).filter(|word| terms.contains(word)).collect()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

fn filler(word: &str) -> bool {
    matches!(
        word,
        "a" | "an"
            | "and"
            | "before"
            | "can"
            | "for"
            | "how"
            | "i"
            | "in"
            | "is"
            | "it"
            | "me"
            | "my"
            | "of"
            | "on"
            | "or"
            | "please"
            | "that"
            | "the"
            | "this"
            | "to"
            | "we"
            | "with"
            | "you"
    )
}
