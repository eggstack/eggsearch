use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use tempfile::NamedTempFile;

use super::bounded::{sanitize_excerpt, sanitize_message};
use super::Transport;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JsonRootStyle {
    Codegg,
    McpServers,
    McpServersPreserveEnv,
    OpenCodeV1,
    OpenCodeV2,
    KiloV1,
    Amp,
    OpenClaw,
}

#[derive(Clone, Debug)]
pub enum JsonReadback {
    Matched,
    Mismatch { actual: String },
    Missing,
    Invalid(String),
}

pub fn expected_root(style: JsonRootStyle, entry: &Value) -> Value {
    match style {
        JsonRootStyle::Codegg => entry.clone(),
        JsonRootStyle::McpServers | JsonRootStyle::McpServersPreserveEnv => {
            json!({ "mcpServers": { "eggsearch": entry } })
        }
        JsonRootStyle::OpenCodeV2 => {
            json!({ "mcp": { "servers": { "eggsearch": entry } } })
        }
        JsonRootStyle::OpenCodeV1 | JsonRootStyle::KiloV1 => {
            json!({ "mcp": { "eggsearch": entry } })
        }
        JsonRootStyle::Amp => json!({ "amp.mcpServers": { "eggsearch": entry } }),
        JsonRootStyle::OpenClaw => {
            json!({ "mcp": { "servers": { "eggsearch": entry } } })
        }
    }
}

pub fn write_json_root(
    path: &Path,
    style: JsonRootStyle,
    transport: Transport,
    entry: &Value,
) -> Result<Option<PathBuf>> {
    if path.extension() == Some(OsStr::new("jsonc")) {
        bail!(
            "{} is JSONC; eggsearch never edits JSONC directly",
            path.display()
        );
    }
    update_json_file(path, |root| {
        let object = root
            .as_object_mut()
            .context("configuration root must be a JSON object")?;
        match style {
            JsonRootStyle::Codegg => {
                let search = object.entry("search").or_insert_with(|| json!({}));
                let search = search
                    .as_object_mut()
                    .context("CodeGG search configuration must be a JSON object")?;
                search.insert("backend".to_string(), json!("eggsearch"));
                if transport == Transport::Http {
                    let mcp_entry = entry
                        .get("mcp")
                        .and_then(|mcp| mcp.get("eggsearch"))
                        .cloned()
                        .context("CodeGG remote entry missing")?;
                    let mcp = object.entry("mcp").or_insert_with(|| json!({}));
                    let mcp = mcp
                        .as_object_mut()
                        .context("CodeGG MCP configuration must be a JSON object")?;
                    mcp.insert("eggsearch".to_string(), mcp_entry);
                }
                return Ok(());
            }
            JsonRootStyle::McpServers | JsonRootStyle::McpServersPreserveEnv => {
                let servers = object.entry("mcpServers").or_insert_with(|| json!({}));
                let servers = servers
                    .as_object_mut()
                    .context("mcpServers must be a JSON object")?;
                let mut desired = entry.clone();
                if style == JsonRootStyle::McpServersPreserveEnv {
                    if let Some(env) = servers
                        .get("eggsearch")
                        .and_then(|existing| existing.get("env"))
                        .cloned()
                    {
                        if let Some(entry_object) = desired.as_object_mut() {
                            if !entry_object.contains_key("env") {
                                entry_object.insert("env".to_string(), env);
                            }
                        }
                    }
                }
                validate_entry(desired.get("command"), transport, false)?;
                servers.insert("eggsearch".to_string(), desired);
            }
            JsonRootStyle::OpenCodeV2 => {
                insert_mcp_entry(object, true, entry, transport, true)?;
            }
            JsonRootStyle::OpenCodeV1 | JsonRootStyle::KiloV1 => {
                insert_mcp_entry(object, false, entry, transport, true)?;
            }
            JsonRootStyle::Amp => {
                let servers = object.entry("amp.mcpServers").or_insert_with(|| json!({}));
                let servers = servers
                    .as_object_mut()
                    .context("amp.mcpServers must be a JSON object")?;
                validate_entry(entry.get("command"), transport, false)?;
                servers.insert("eggsearch".to_string(), entry.clone());
            }
            JsonRootStyle::OpenClaw => {
                insert_mcp_entry(object, true, entry, transport, false)?;
            }
        }
        Ok(())
    })
}

fn insert_mcp_entry(
    object: &mut serde_json::Map<String, Value>,
    nested_servers: bool,
    entry: &Value,
    transport: Transport,
    require_array: bool,
) -> Result<()> {
    let mcp = object.entry("mcp").or_insert_with(|| json!({}));
    let mcp = mcp
        .as_object_mut()
        .context("mcp configuration must be a JSON object")?;
    if nested_servers {
        let servers = mcp.entry("servers").or_insert_with(|| json!({}));
        let servers = servers
            .as_object_mut()
            .context("mcp.servers must be a JSON object")?;
        validate_entry(entry.get("command"), transport, require_array)?;
        servers.insert("eggsearch".to_string(), entry.clone());
    } else {
        validate_entry(entry.get("command"), transport, require_array)?;
        mcp.insert("eggsearch".to_string(), entry.clone());
    }
    Ok(())
}

fn validate_entry(
    command: Option<&Value>,
    transport: Transport,
    require_array: bool,
) -> Result<()> {
    if transport != Transport::Stdio {
        return Ok(());
    }
    if let Some(command) = command {
        if require_array {
            if !command.is_array() {
                bail!("local command must be an argument array");
            }
        } else if !command.is_string() {
            bail!("stdio configuration command must be a string");
        }
    }
    Ok(())
}

pub fn update_json_file<F>(path: &Path, update: F) -> Result<Option<PathBuf>>
where
    F: FnOnce(&mut Value) -> Result<()>,
{
    update_json_file_impl(path, update, None)
}

#[cfg(test)]
fn update_json_file_with_stamp<F>(path: &Path, update: F, stamp: &str) -> Result<Option<PathBuf>>
where
    F: FnOnce(&mut Value) -> Result<()>,
{
    update_json_file_impl(path, update, Some(stamp.to_string()))
}

fn update_json_file_impl<F>(
    path: &Path,
    update: F,
    stamp: Option<String>,
) -> Result<Option<PathBuf>>
where
    F: FnOnce(&mut Value) -> Result<()>,
{
    let existed = path.exists();
    let original = if existed {
        fs::read(path).with_context(|| format!("failed to read {}", path.display()))?
    } else {
        Vec::new()
    };
    let mut root = if existed {
        serde_json::from_slice(&original)
            .with_context(|| format!("{} is not valid JSON; no changes made", path.display()))?
    } else {
        json!({})
    };
    if !root.is_object() {
        bail!(
            "{} must contain a JSON object at the root; no changes made",
            path.display()
        );
    }
    let before = root.clone();
    update(&mut root)?;
    if root == before {
        return Ok(None);
    }
    let next = serde_json::to_vec_pretty(&root)?;
    let backup = if existed {
        let stamp = stamp.unwrap_or_else(backup_stamp);
        let backup = create_backup(path, &original, &stamp)?;
        eprintln!("backup: {}", backup.display());
        Some(backup)
    } else {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        None
    };
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut staged = NamedTempFile::new_in(parent)?;
    staged.write_all(&next)?;
    staged.write_all(b"\n")?;
    staged.as_file().sync_all()?;
    if existed {
        let permissions = fs::metadata(path)?.permissions();
        staged.as_file().set_permissions(permissions)?;
    }
    staged.persist(path).map_err(|e| anyhow::anyhow!(e.error))?;
    Ok(backup)
}

fn backup_stamp() -> String {
    #[cfg(feature = "mock")]
    if let Ok(stamp) = std::env::var("EGGSEARCH_TEST_BACKUP_STAMP") {
        if !stamp.is_empty()
            && stamp
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return stamp;
        }
    }
    chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string()
}

fn backup_candidate(path: &Path, stamp: &str, suffix: u32) -> PathBuf {
    let base = format!("{}.bak.{stamp}", path.display());
    if suffix == 0 {
        PathBuf::from(base)
    } else {
        PathBuf::from(format!("{base}.{suffix}"))
    }
}

fn create_backup(path: &Path, original: &[u8], stamp: &str) -> Result<PathBuf> {
    let permissions = fs::metadata(path)
        .with_context(|| format!("failed to read metadata for {}", path.display()))?
        .permissions();
    for suffix in 0..10_000u32 {
        let candidate = backup_candidate(path, stamp, suffix);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let written = (|| -> Result<()> {
                    file.write_all(original)?;
                    file.set_permissions(permissions.clone())?;
                    file.sync_all()?;
                    Ok(())
                })();
                if let Err(error) = written {
                    drop(file);
                    let _ = fs::remove_file(&candidate);
                    return Err(
                        error.context(format!("failed to create backup {}", candidate.display()))
                    );
                }
                return Ok(candidate);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("failed to create backup {}", candidate.display()));
            }
        }
    }
    bail!(
        "failed to allocate a unique backup path for {}",
        path.display()
    );
}

pub fn compare_json_file(path: &Path, expected_root: &Value) -> JsonReadback {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return JsonReadback::Missing,
        Err(error) => {
            return JsonReadback::Invalid(sanitize_message(&format!(
                "failed to read {}: {error}",
                path.display()
            )))
        }
    };
    let actual: Value = match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(error) => {
            return JsonReadback::Invalid(sanitize_message(&format!(
                "{} is not valid JSON: {error}",
                path.display()
            )))
        }
    };
    if matches_expected(&actual, expected_root) {
        JsonReadback::Matched
    } else {
        JsonReadback::Mismatch {
            actual: summarize_value(&actual),
        }
    }
}

pub fn matches_expected(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Object(actual_map), Value::Object(expected_map)) => {
            expected_map.iter().all(|(key, value)| {
                actual_map
                    .get(key)
                    .is_some_and(|actual_value| matches_expected(actual_value, value))
            })
        }
        _ => actual == expected,
    }
}

pub fn summarize_value(value: &Value) -> String {
    let text = serde_json::to_string(value).unwrap_or_else(|_| "<unprintable>".to_string());
    let excerpt = sanitize_excerpt(text.as_bytes());
    if excerpt.is_empty() {
        "<empty>".to_string()
    } else {
        excerpt
    }
}

pub fn read_json_root_strict(path: &Path) -> Option<Value> {
    let bytes = fs::read(path).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    value.is_object().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    fn update_marker(path: &Path, marker: u32, stamp: &str) -> Result<Option<PathBuf>> {
        update_json_file_with_stamp(
            path,
            |root| {
                let object = root
                    .as_object_mut()
                    .context("configuration root must be a JSON object")?;
                object.insert("marker".to_string(), json!(marker));
                Ok(())
            },
            stamp,
        )
    }

    fn backups(dir: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .unwrap()
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().contains(".bak."))
            })
            .collect()
    }

    #[test]
    fn same_stamp_backups_are_unique_and_preserve_each_state() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        let original = b"{\n  \"marker\": 0\n}\n";
        fs::write(&path, original).unwrap();
        let stamp = "20261219T120000Z";

        let first = update_marker(&path, 1, stamp).unwrap();
        assert_eq!(first, Some(backup_candidate(&path, stamp, 0)));
        let first_bytes = fs::read(&path).unwrap();
        let second = update_marker(&path, 2, stamp).unwrap();
        assert_eq!(second, Some(backup_candidate(&path, stamp, 1)));
        assert_ne!(first, second);
        assert_eq!(fs::read(first.unwrap()).unwrap(), original);
        assert_eq!(fs::read(second.unwrap()).unwrap(), first_bytes);
        let current: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(current["marker"], 2);
    }

    #[test]
    fn existing_backup_at_stamp_is_never_overwritten() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        let original = b"{\n  \"marker\": 0\n}\n";
        fs::write(&path, original).unwrap();
        let stamp = "20261219T120000Z";
        let occupied = backup_candidate(&path, stamp, 0);
        fs::write(&occupied, b"sentinel").unwrap();

        let backup = update_marker(&path, 1, stamp).unwrap();
        assert_eq!(backup, Some(backup_candidate(&path, stamp, 1)));
        assert_eq!(fs::read(&occupied).unwrap(), b"sentinel");
        assert_eq!(fs::read(backup.unwrap()).unwrap(), original);
    }

    #[cfg(unix)]
    #[test]
    fn backup_and_update_preserve_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempdir().unwrap();
        let path = dir.path().join("mcp.json");
        fs::write(&path, b"{\"marker\":0}\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        let stamp = "20261219T120000Z";
        let backup = update_marker(&path, 1, stamp).unwrap().unwrap();
        assert_eq!(
            fs::metadata(&backup).unwrap().permissions().mode() & 0o777,
            0o640
        );
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o640
        );
    }

    #[test]
    fn new_unchanged_and_malformed_inputs_do_not_create_backups() {
        let dir = tempdir().unwrap();
        let stamp = "20261219T120000Z";
        let new_path = dir.path().join("new.json");
        assert_eq!(update_marker(&new_path, 1, stamp).unwrap(), None);
        assert!(new_path.exists());

        let unchanged = dir.path().join("unchanged.json");
        fs::write(&unchanged, b"{\"marker\":1}\n").unwrap();
        assert_eq!(update_marker(&unchanged, 1, stamp).unwrap(), None);

        let malformed_path = dir.path().join("malformed.json");
        let malformed = b"{broken\n";
        fs::write(&malformed_path, malformed).unwrap();
        assert!(update_marker(&malformed_path, 1, stamp).is_err());
        assert_eq!(fs::read(&malformed_path).unwrap(), malformed);
        assert!(backups(dir.path()).is_empty());
    }
}
