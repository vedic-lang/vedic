//! Shared on-disk layout for installed native CLI packages.
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;

use semver::Version;
use toml_edit::DocumentMut;
use unicode_normalization::is_nfc;

pub const ALIAS_DIR: &str = ".aliases";

// Windows reserves these names even with a file extension.
pub fn reserved_filename(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_lowercase();
    matches!(
        stem.as_str(),
        "con" | "prn" | "aux" | "nul" | "conin$" | "conout$"
    ) || stem
        .strip_prefix("com")
        .or_else(|| stem.strip_prefix("lpt"))
        .is_some_and(|n| {
            matches!(
                n,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}

fn devanagari_letter(c: char) -> bool {
    matches!(c, '\u{0904}'..='\u{0939}' | '\u{0960}'..='\u{0961}' | '\u{0972}'..='\u{097f}')
}

pub fn check_name(name: &str) -> Result<(), String> {
    let ascii = name.len() <= 64
        && !reserved_filename(name)
        && name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    let devanagari = name.chars().count() <= 64
        && is_nfc(name)
        && name.split('-').all(|word| {
            let mut chars = word.chars();
            chars.next().is_some_and(devanagari_letter)
                && chars.all(|c| {
                    devanagari_letter(c)
                        || matches!(c, '\u{0900}'..='\u{0903}' | '\u{093a}'..='\u{094d}' | '\u{0951}'..='\u{0957}' | '\u{0962}'..='\u{0963}' | '\u{0966}'..='\u{096f}' | '0'..='9')
                })
        });
    if ascii || devanagari {
        Ok(())
    } else {
        Err(format!(
            "Invalid package name '{name}'. Use an ASCII or NFC Devanagari name from the Vedic \
             package index."
        ))
    }
}

pub fn installed_alias(root: &Path, name: &str) -> Result<Option<String>, String> {
    check_name(name)?;
    let path = root.join(ALIAS_DIR).join(name);
    match fs::read_to_string(&path) {
        Ok(canonical) => {
            check_name(&canonical)?;
            Ok(Some(canonical))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

pub fn release_version(text: &str) -> Result<Version, String> {
    let version = Version::parse(text).map_err(|_| format!("Invalid package version '{text}'"))?;
    if !version.pre.is_empty() || !version.build.is_empty() {
        return Err(format!("Expected a stable package version, got '{text}'"));
    }
    Ok(version)
}

pub fn store() -> Result<PathBuf, String> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    let home = env::var_os("VEDIC_INSTALL")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os(var).map(|s| Path::new(&s).join(".vedic")))
        .filter(|p| p.is_absolute())
        .ok_or("Set VEDIC_INSTALL to an absolute directory for your Vedic installation")?;
    Ok(home.join("packages"))
}

pub fn manifest_path(start: &Path) -> Result<Option<PathBuf>, String> {
    let start = env::current_dir().map_err(|e| e.to_string())?.join(start);
    for dir in start.ancestors() {
        let path = dir.join("vedic.toml");
        match fs::symlink_metadata(&path) {
            Ok(_) => return Ok(Some(path)),
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(None)
}

pub fn read_manifest(path: &Path) -> Result<DocumentMut, String> {
    fs::read_to_string(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub fn dependencies(doc: &DocumentMut) -> Result<BTreeMap<String, Version>, String> {
    let mut result = BTreeMap::new();
    if let Some(deps) = doc.get("dependencies") {
        let table = deps
            .as_table_like()
            .ok_or("Expected a [dependencies] table")?;
        for (name, value) in table.iter() {
            check_name(name)?;
            let version = value
                .as_str()
                .ok_or_else(|| format!("Expected a version string for {name}"))?;
            result.insert(name.into(), release_version(version)?);
        }
    }
    Ok(result)
}

pub fn package_entry(from: &Path, name: &str) -> Result<PathBuf, String> {
    check_name(name)?;
    let hint = format!("Run 'vedic install {name}' in your project");
    let manifest = manifest_path(from)?.ok_or_else(|| format!("No vedic.toml found. {hint}"))?;
    let deps = dependencies(&read_manifest(&manifest)?)?;
    let root = store()?;
    let canonical = installed_alias(&root, name)?.unwrap_or_else(|| name.to_owned());
    let mut version = deps.get(&canonical).or_else(|| deps.get(name));
    if version.is_none() {
        for (dependency, pin) in &deps {
            if installed_alias(&root, dependency)?.as_deref() == Some(canonical.as_str()) {
                if version.is_some_and(|previous| previous != pin) {
                    return Err(format!(
                        "Conflicting versions of {canonical} in {}",
                        manifest.display()
                    ));
                }
                version = Some(pin);
            }
        }
    }
    let version =
        version.ok_or_else(|| format!("{name} is missing from {}. {hint}", manifest.display()))?;
    let entry = root
        .join(canonical)
        .join(version.to_string())
        .join("lib.ved");
    if !entry.is_file() {
        return Err(format!(
            "{name} {version} is missing from the user package store. Run 'vedic install' in your \
             project"
        ));
    }
    Ok(entry)
}
