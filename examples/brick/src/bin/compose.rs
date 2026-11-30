// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! `brick-compose <target> <template> <list> <count>…`: the brick template composed for PostgreSQL
//! with `count` values of its list, for each count, as `cargo sqlc compose` lays out a target:
//! `<target>/<count>/<template's path>.sql`, with `manifest.json` beside it naming its parameters.
//! `cargo sqlc compose` composes each list with one value; this writes the other counts.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use whp_pdo::sqlc::sql_composer::parser::parse_template_file;
use whp_pdo::sqlc::sql_composer::source::{self, Flags};
use whp_pdo::sqlc::sql_composer::{ComposedSql, Dialect};

/// A list of names as JSON writes it, indented under a key at `indent`.
fn names(list: &[String], indent: &str) -> String {
    if list.is_empty() {
        return "[]".to_string();
    }
    let items: Vec<String> = list.iter().map(|n| format!("{indent}  \"{n}\"")).collect();
    format!("[\n{}\n{indent}]", items.join(",\n"))
}

/// `manifest.json` for the one file `file`, composed as `composed`.
fn manifest(file: &str, composed: &ComposedSql) -> String {
    let starts: Vec<String> = composed
        .statement_starts
        .iter()
        .map(usize::to_string)
        .collect();
    format!(
        "{{\n  \"dialect\": \"postgres\",\n  \"with\": false,\n  \"views\": null,\n  \"search_path\": [],\n  \"respell\": false,\n  \"files\": {{\n    \"{file}\": {{\n      \"bind_params\": {},\n      \"statement_starts\": {}\n    }}\n  }}\n}}\n",
        names(&composed.bind_params, "      "),
        names(&starts, "      ").replace('"', ""),
    )
}

fn run(args: &[String]) -> Result<(), String> {
    let [target, template, list, counts @ ..] = args else {
        return Err("usage: brick-compose <target> <template> <list> <count>…".into());
    };
    let dir = whp_brick::templates();
    let parsed = parse_template_file(&dir.join(template)).map_err(|e| e.to_string())?;
    let composer =
        source::composer(&dir, &Flags::new(Dialect::Postgres)).map_err(|e| e.to_string())?;
    let one = composer.compose(&parsed).map_err(|e| e.to_string())?;
    let file = source::composed_file(Path::new(template));
    for count in counts {
        let n: usize = count
            .parse()
            .map_err(|_| format!("{count} is not a count"))?;
        let mut values: BTreeMap<String, Vec<()>> = one
            .bind_params
            .iter()
            .map(|p| (p.clone(), vec![()]))
            .collect();
        values.insert(list.clone(), vec![(); n]);
        let composed = composer
            .compose_with_values(&parsed, &values)
            .map_err(|e| e.to_string())?;
        let at = Path::new(target).join(count);
        let out = at.join(&file);
        std::fs::create_dir_all(out.parent().unwrap_or(&at)).map_err(|e| e.to_string())?;
        std::fs::write(&out, &composed.sql).map_err(|e| e.to_string())?;
        std::fs::write(at.join("manifest.json"), manifest(&file, &composed))
            .map_err(|e| e.to_string())?;
        println!(
            "Composed {} with {n} value(s) of {list} into {}",
            template,
            out.display()
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("brick-compose: {e}");
            ExitCode::FAILURE
        }
    }
}
