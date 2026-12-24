// Only approved IDs are compiled. Nothing here runs PostScript.
#[path = "src/package.rs"]
mod package;
use anyhow::{Context, Result, ensure};
use package::*;
use std::{env, fs, path::PathBuf};

fn checked(path: &str) -> Result<PathBuf> {
    let file = PathBuf::from(path);
    ensure!(
        file.is_file() && file.canonicalize()? == env::current_dir()?.join(&file),
        "missing or indirect package file {path}"
    );
    Ok(file)
}

fn read(path: &str) -> Result<String> {
    Ok(fs::read_to_string(checked(path)?)?)
}

fn entry(id: &str, public: bool) -> Result<String> {
    let dir = format!("cast/{id}");
    let descriptor = format!("{dir}/avatar.json");
    let d: Descriptor = serde_json::from_str(&read(&descriptor)?)?;
    d.validate(id)?;
    ensure!(
        !public || d.profile.is_some(),
        "public movie needs a live profile"
    );
    let preview = format!("{dir}/preview.png");
    checked(&preview)?;
    let profile = if d.profile.is_some() {
        let path = format!("{dir}/profile.json");
        serde_json::from_str::<Profile>(&read(&path)?)?.validate()?;
        format!("Some(resource!({path:?}))")
    } else {
        "None".into()
    };
    let mut loader = String::new();
    let mut sources = String::new();
    for path in d
        .dependencies
        .iter()
        .map(|key| format!("lib/{key}.ps"))
        .chain([format!("{dir}/model.ps")])
    {
        checked(&path)?;
        loader.push_str(&format!("({path}) run\n"));
        sources.push_str(&format!("resource!({path:?}),"));
    }
    ensure!(
        read(&format!("{dir}/load.ps"))? == loader,
        "load.ps must match declared imports\n{loader}"
    );
    Ok(format!(
        "Entry::new(resource!({descriptor:?}), {profile}, &[{sources}], image!({preview:?})),\n"
    ))
}

fn main() -> Result<()> {
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("targets.rs"),
        targets()?,
    )?;
    for path in ["cast", "lib", "src/package.rs"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let ids: Vec<String> = serde_json::from_str(&read("cast/approved.json")?)?;
    check_ids(&ids)?;
    let gallery: Vec<String> = serde_json::from_str(&read("cast/gallery.json")?)?;
    check_ids(&gallery)?;
    let mut source = String::from("static INDEX: LazyLock<Vec<Entry>> = LazyLock::new(|| vec![\n");
    for id in &ids {
        source.push_str(
            &entry(id, gallery.contains(id)).with_context(|| format!("invalid package {id}"))?,
        );
    }
    source.push_str("]);\n");
    source.push_str(&format!("pub const CAST: [Actor; {}] = [", gallery.len()));
    for id in gallery {
        ensure!(ids.contains(&id), "unknown gallery actor {id}");
        source.push_str(&format!("Actor({id:?}),"));
    }
    source.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR")?).join("index.rs"), source)?;
    Ok(())
}

// Parse just the literal data table, never evaluate a package at build time.
fn targets() -> Result<String> {
    let source = read("lib/expressions.ps")?;
    let (_, table) = source
        .split_once("/targets <<")
        .context("missing expression table")?;
    let (rows, _) = table
        .split_once(">> def")
        .context("unclosed expression table")?;
    let mut output = String::from("fn face(name: &str) -> [f64; 5] { match name {\n");
    let mut keys = Vec::new();
    for row in rows.trim().lines() {
        let (key, values) = row
            .trim()
            .strip_prefix('/')
            .and_then(|r| r.strip_suffix(']'))
            .and_then(|r| r.split_once('['))
            .context("invalid expression row")?;
        let key = key.trim();
        keys.push(key.to_owned());
        let values = values
            .split_whitespace()
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()?;
        ensure!(
            values.len() == 5 && values.iter().all(|v| v.abs() <= 1.) && values[4] >= 0.,
            "bad expression {key}"
        );
        output.push_str(&format!("{key:?} => {values:?},\n"));
    }
    check_ids(&keys)?;
    ensure!(keys.iter().any(|k| k == "neutral"), "missing neutral");
    output.push_str("_ => [0.; 5], }}\n");
    Ok(output)
}
