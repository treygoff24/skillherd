//! `skillherd info` — Describe one skill.

use serde_json::{Value, json};

use crate::cli::InfoArgs;
use crate::error::Result;
use crate::library;
use crate::names::validate_name;
use crate::paths::Paths;
use crate::policy;

pub fn run(args: &InfoArgs, paths: &Paths, _dry_run: bool) -> Result<Value> {
    let name = validate_name(&args.name)?;
    let policy = policy::load(paths)?;

    let names = library::catalog_names(paths)?;
    if names
        .binary_search_by(|candidate| candidate.as_str().cmp(name))
        .is_err()
    {
        return Err(library::missing_skill(
            paths,
            &policy,
            names.iter().map(String::as_str),
            name,
        ));
    }
    let entry = library::read_entry(paths, name)?;
    let row = policy.row(name);

    Ok(json!({
        "name": entry.name,
        "path": entry.path,
        "description": entry.description,
        "is_symlink": entry.is_symlink,
        "link_target": entry.link_target,
        "variants": entry.variants,
        "npx": entry.npx,
        "local_edit": entry.local_edit,
        "tiers": row.map(library::tiers_of).unwrap_or_default(),
        "line": row.map(|row| row.line),
        "visible_in": library::visible_in(&policy, name, paths.platform),
    }))
}
