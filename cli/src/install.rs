use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;

use fs2::FileExt;
use percent_encoding::utf8_percent_encode;
use percent_encoding::CONTROLS;
use semver::Version;
use tempfile::NamedTempFile;
use tempfile::TempDir;
use toml_edit::value;
use toml_edit::DocumentMut;
use toml_edit::Item;
use toml_edit::Table;
use vedic_core::packages::check_name;
use vedic_core::packages::dependencies;
use vedic_core::packages::installed_alias;
use vedic_core::packages::manifest_path;
use vedic_core::packages::read_manifest;
use vedic_core::packages::release_version;
use vedic_core::packages::reserved_filename;
use vedic_core::packages::store;
use vedic_core::packages::ALIAS_DIR;

const INDEX_URL: &str = "https://vedic-lang.github.io/package-index/v1/packages";
const MAX_LISTING_BYTES: u64 = 1024 * 1024;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn run(args: &[String]) {
    if args.len() > 1 {
        eprintln!("Usage: vedic install [package-name]");
        process::exit(64);
    }
    let name = args.first().map(String::as_str);
    if let Some(error) = name.and_then(|n| check_name(n).err()) {
        eprintln!("{error}");
        process::exit(64);
    }
    if let Err(error) = install(name) {
        eprintln!("Install failed: {error}");
        process::exit(1);
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "-c",
            "protocol.allow=never",
            "-c",
            "protocol.https.allow=always",
            "-c",
            "http.followRedirects=false",
        ])
        .args(args)
        .output()
        .map_err(|e| format!("Could not run Git: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {}: {}",
            args[0],
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(output.stdout)
}

fn valid_repository(repo: &str) -> bool {
    let Some((owner, name)) = repo.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !name.is_empty()
        && !matches!(name, "." | "..")
        && !name.ends_with(".git")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

struct Listing {
    name: String,
    aliases: BTreeSet<String>,
    repo: String,
    releases: BTreeMap<Version, String>,
}

fn index_entry(agent: &ureq::Agent, index: &str, name: &str) -> Result<DocumentMut> {
    check_name(name)?;
    let segment = utf8_percent_encode(name, CONTROLS);
    let url = format!("{index}/{segment}.toml");
    let mut response = match agent.get(&url).call() {
        Ok(response) if response.status().as_u16() == 200 => response,
        Err(ureq::Error::StatusCode(404)) => {
            return Err(format!("Package '{name}' is missing from the Vedic index").into());
        }
        Ok(response) => {
            return Err(
                format!("Unexpected index status for {name}: {}", response.status()).into(),
            );
        }
        Err(error) => {
            return Err(
                format!("Could not fetch the Vedic index entry for {name}: {error}").into(),
            );
        }
    };
    let data = response
        .body_mut()
        .with_config()
        .limit(MAX_LISTING_BYTES)
        .read_to_vec()
        .map_err(|error| format!("Could not read the Vedic index entry for {name}: {error}"))?;
    Ok(std::str::from_utf8(&data)?.parse()?)
}

impl Listing {
    fn parse(name: &str, doc: &DocumentMut) -> Result<Self> {
        if doc.contains_key("canonical") {
            return Err(format!("Expected a canonical index entry for {name}").into());
        }
        let mut aliases = BTreeSet::new();
        if let Some(item) = doc.get("aliases") {
            for alias in item.as_array().ok_or("Expected aliases to be an array")? {
                let alias = alias
                    .as_str()
                    .ok_or("Expected a package alias to be a string")?;
                check_name(alias)?;
                if alias == name || !aliases.insert(alias.to_owned()) {
                    return Err(format!("Duplicate package name in index entry for {name}").into());
                }
            }
        }
        let repo = doc
            .get("repository")
            .and_then(Item::as_str)
            .filter(|s| valid_repository(s))
            .ok_or_else(|| format!("Invalid repository in the index entry for {name}"))?;
        let table = doc
            .get("releases")
            .and_then(Item::as_table)
            .filter(|releases| !releases.is_empty())
            .ok_or("Missing or empty [releases] in index entry")?;
        let mut releases = BTreeMap::new();
        for (key, item) in table {
            let sha = item
                .as_str()
                .filter(|s| {
                    s.len() == 40
                        && s.bytes()
                            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                })
                .ok_or_else(|| format!("Expected a full lowercase Git commit for {name} {key}"))?;
            releases.insert(release_version(key)?, sha.to_owned());
        }
        Ok(Self {
            name: name.into(),
            aliases,
            repo: repo.into(),
            releases,
        })
    }
}

// Read regular blobs directly. Package hooks, checkout filters and submodules never run.
fn export_sources(repo: &Path, revision: &str, dest: &Path) -> Result<()> {
    let tree = git(repo, &["ls-tree", "-rz", revision])?;
    for row in tree.split(|&b| b == 0).filter(|r| !r.is_empty()) {
        let sep = row
            .iter()
            .position(|&b| b == b'\t')
            .ok_or("Invalid Git tree")?;
        let filename = std::str::from_utf8(&row[sep + 1..])?;
        let path = Path::new(filename);
        if path != Path::new("vedic.toml") && !crate::utilities::is_vedic_file(path) {
            continue;
        }
        let mut fields = std::str::from_utf8(&row[..sep])?.split(' ');
        if !matches!(fields.next(), Some("100644" | "100755")) || fields.next() != Some("blob") {
            return Err(format!("Expected a regular source file: {}", path.display()).into());
        }
        if filename.split('/').any(|part| {
            part.is_empty()
                || part.ends_with(['.', ' '])
                || reserved_filename(part)
                || part.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                || part.chars().any(char::is_control)
        }) {
            return Err(format!("Unsupported package path: {filename}").into());
        }
        let output = dest.join(path);
        fs::create_dir_all(output.parent().ok_or("Invalid source path")?)?;
        let contents = git(
            repo,
            &["cat-file", "blob", fields.next().ok_or("Missing blob ID")?],
        )?;
        File::create_new(output)?.write_all(&contents)?;
    }
    Ok(())
}

fn verify_library(path: &Path, name: &str, version: &Version) -> Result<BTreeMap<String, Version>> {
    let doc = read_manifest(&path.join("vedic.toml"))?;
    let package = doc
        .get("package")
        .and_then(Item::as_table_like)
        .ok_or("Library needs a [package] table")?;
    if package.get("name").and_then(Item::as_str) != Some(name)
        || package.get("version").and_then(Item::as_str) != Some(version.to_string().as_str())
    {
        return Err(
            format!("Library manifest does not match indexed package {name} {version}").into(),
        );
    }
    if !path.join("lib.ved").is_file() {
        return Err(format!("Library {name} {version} has no lib.ved").into());
    }
    Ok(dependencies(&doc)?)
}

struct Installer {
    agent: ureq::Agent,
    index: String,
    listings: BTreeMap<String, Rc<Listing>>,
    root: PathBuf,
    installed: BTreeSet<(String, Version)>,
    visiting: BTreeSet<(String, Version)>,
}

fn index_url() -> String {
    // Fixture builds can address a loopback server. Release builds always use the official HTTPS API.
    #[cfg(all(debug_assertions, feature = "package-index-test"))]
    if let Some(address) = env::var("VEDIC_TEST_INDEX_ADDR")
        .ok()
        .and_then(|value| value.parse::<std::net::SocketAddr>().ok())
        .filter(|address| address.ip().is_loopback())
    {
        return format!("http://{address}/v1/packages");
    }
    INDEX_URL.into()
}

impl Installer {
    fn new(root: PathBuf) -> Self {
        let index = index_url();
        let config = ureq::Agent::config_builder()
            .https_only(index.starts_with("https://"))
            .tls_config(
                ureq::tls::TlsConfig::builder()
                    .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                    .build(),
            )
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(20)))
            .build();
        Self {
            agent: ureq::Agent::new_with_config(config),
            index,
            listings: BTreeMap::new(),
            root,
            installed: BTreeSet::new(),
            visiting: BTreeSet::new(),
        }
    }

    fn listing(&mut self, name: &str) -> Result<Rc<Listing>> {
        if let Some(listing) = self.listings.get(name) {
            return Ok(Rc::clone(listing));
        }
        let entry = index_entry(&self.agent, &self.index, name)?;
        let listing = if let Some(item) = entry.get("canonical") {
            let target = item.as_str().ok_or("Expected a canonical package name")?;
            check_name(target)?;
            if target == name {
                return Err(format!("Package alias {name} refers to itself").into());
            }
            let listing = if let Some(cached) = self.listings.get(target) {
                Rc::clone(cached)
            } else {
                let entry = index_entry(&self.agent, &self.index, target)?;
                Rc::new(Listing::parse(target, &entry)?)
            };
            if listing.name != target || !listing.aliases.contains(name) {
                return Err(
                    format!("The index does not declare {name} as an alias for {target}").into(),
                );
            }
            self.listings.insert(target.into(), Rc::clone(&listing));
            listing
        } else {
            Rc::new(Listing::parse(name, &entry)?)
        };
        self.listings.insert(name.into(), Rc::clone(&listing));
        Ok(listing)
    }

    fn remember_aliases(&self, listing: &Listing) -> Result<()> {
        for alias in &listing.aliases {
            match installed_alias(&self.root, alias)? {
                Some(canonical) if canonical == listing.name => continue,
                Some(_) => {
                    return Err(format!(
                        "Installed package alias {alias} points to another package"
                    )
                    .into())
                }
                None => {}
            }
            let directory = self.root.join(ALIAS_DIR);
            fs::create_dir_all(&directory)?;
            let mut output = NamedTempFile::new_in(&directory)?;
            output.write_all(listing.name.as_bytes())?;
            output.persist_noclobber(directory.join(alias))?;
        }
        Ok(())
    }

    fn ensure(
        &mut self,
        name: &str,
        requested: Option<&Version>,
    ) -> Result<(Rc<Listing>, Version)> {
        let listing = self.listing(name)?;
        let name = listing.name.as_str();
        let (version, revision) = match requested {
            Some(v) => listing.releases.get_key_value(v),
            None => listing.releases.last_key_value(),
        }
        .ok_or_else(|| {
            format!(
                "No indexed release of {name} matches {}",
                requested.map_or_else(|| "latest".into(), ToString::to_string)
            )
        })?;
        let version = version.clone();
        let key = (name.to_owned(), version.clone());
        if self.installed.contains(&key) {
            return Ok((listing, version));
        }
        if !self.visiting.insert(key.clone()) {
            return Err(format!("Circular package dependency at {name} {version}").into());
        }

        let parent = self.root.join(name);
        fs::create_dir_all(&parent)?;
        let destination = parent.join(version.to_string());
        let staging = if destination.try_exists()? {
            if fs::read_to_string(destination.join(".vedic-revision"))? != *revision {
                return Err(
                    format!("Cached revision differs from the index for {name} {version}").into(),
                );
            }
            None
        } else {
            let repo = TempDir::new()?;
            git(repo.path(), &["init", "--bare", "--template=", "--quiet"])?;
            let url = format!("https://github.com/{}.git", listing.repo);
            git(
                repo.path(),
                &["fetch", "--no-tags", "--depth=1", "--", &url, revision],
            )?;
            let fetched = git(
                repo.path(),
                &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
            )?;
            if std::str::from_utf8(&fetched)?.trim() != revision {
                return Err(
                    format!("Fetched commit differs from the index for {name} {version}").into(),
                );
            }
            let temp = TempDir::new_in(&parent)?;
            export_sources(repo.path(), revision, temp.path())?;
            fs::write(temp.path().join(".vedic-revision"), revision)?;
            Some(temp)
        };
        let source = staging.as_ref().map_or(destination.as_path(), |d| d.path());
        for (dep, pin) in verify_library(source, name, &version)? {
            self.ensure(&dep, Some(&pin))?;
        }
        if let Some(temp) = staging {
            fs::rename(temp.path(), &destination)?;
        }
        self.remember_aliases(&listing)?;
        self.visiting.remove(&key);
        self.installed.insert(key);
        Ok((listing, version))
    }
}

fn install(name: Option<&str>) -> Result<()> {
    let cwd = env::current_dir()?;
    let root = store()?;
    fs::create_dir_all(&root)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join(".install.lock"))?;
    lock.lock_exclusive()?;

    let project = manifest_path(&cwd)?;
    let mut doc = match &project {
        Some(path) => read_manifest(path)?,
        None if name.is_none() => {
            return Err("No vedic.toml found. Run 'vedic install <package-name>' first".into())
        }
        None => DocumentMut::new(),
    };
    let deps = dependencies(&doc)?;
    if name.is_none() && deps.is_empty() {
        println!("No dependencies to install.");
        return Ok(());
    }
    let mut installer = Installer::new(root);
    if let Some(name) = name {
        let (listing, version) = installer.ensure(name, None)?;
        let canonical = &listing.name;
        let path = project.unwrap_or_else(|| cwd.join("vedic.toml"));
        if deps.get(canonical) != Some(&version)
            || listing.aliases.iter().any(|alias| deps.contains_key(alias))
        {
            let table = doc
                .entry("dependencies")
                .or_insert(Item::Table(Table::new()))
                .as_table_like_mut()
                .unwrap();
            for alias in &listing.aliases {
                table.remove(alias);
            }
            table.insert(canonical, value(version.to_string()));
            let mut output =
                NamedTempFile::new_in(path.parent().ok_or("Invalid project directory")?)?;
            if path.try_exists()? {
                if fs::symlink_metadata(&path)?.is_symlink() {
                    return Err(format!(
                        "Expected a regular project manifest at {}",
                        path.display()
                    )
                    .into());
                }
                output
                    .as_file()
                    .set_permissions(fs::metadata(&path)?.permissions())?;
            }
            output.write_all(doc.to_string().as_bytes())?;
            output.persist(&path)?;
        }
        println!("Installed {name} {version} for {}", path.display());
    } else {
        for (dep, version) in deps {
            installer.ensure(&dep, Some(&version))?;
            println!("Installed {dep} {version}");
        }
    }
    Ok(())
}
