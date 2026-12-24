use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn in_repository_markdown_fragments_resolve() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let files = tracked_markdown_files(&root).unwrap_or_else(|error| panic!("{error}"));
    let failures = markdown_fragment_failures(&root, &files);

    assert!(
        failures.is_empty(),
        "unresolved in-repository Markdown fragments:\n{}",
        failures.join("\n")
    );
}

fn tracked_markdown_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let prefix = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-prefix"])
        .output()
        .map_err(|error| {
            format!(
                "cannot enumerate tracked Markdown files under {}: failed to run git rev-parse: {error}",
                root.display()
            )
        })?;
    if !prefix.status.success() {
        return Err(format!(
            "cannot enumerate tracked Markdown files under {}: git rev-parse failed: {}",
            root.display(),
            String::from_utf8_lossy(&prefix.stderr).trim()
        ));
    }
    if !prefix.stdout.iter().all(|byte| byte.is_ascii_whitespace()) {
        return Err(format!(
            "cannot enumerate tracked Markdown files under {}: root is not the Git work-tree root",
            root.display()
        ));
    }

    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--", "*.md"])
        .output()
        .map_err(|error| {
            format!(
                "cannot enumerate tracked Markdown files under {}: failed to run git ls-files: {error}",
                root.display()
            )
        })?;
    if !output.status.success() {
        return Err(format!(
            "cannot enumerate tracked Markdown files under {}: git ls-files failed: {}",
            root.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| {
            let path = std::str::from_utf8(path).map_err(|error| {
                format!(
                    "cannot enumerate tracked Markdown files under {}: git returned a non-UTF-8 path: {error}",
                    root.display()
                )
            })?;
            Ok(root.join(path))
        })
        .collect()
}

fn markdown_fragment_failures(root: &Path, files: &[PathBuf]) -> Vec<String> {
    let mut failures = Vec::new();
    for file in files {
        let markdown = fs::read_to_string(file)
            .unwrap_or_else(|error| panic!("read {}: {error}", file.display()));
        let parent = file.parent().unwrap_or(root);
        for raw in link_targets(&markdown) {
            let Some((relative, fragment)) = relative_fragment(&raw) else {
                continue;
            };
            let target = if relative.as_os_str().is_empty() {
                file.clone()
            } else {
                parent.join(&relative)
            };
            let target = if !target.exists() && relative.is_relative() {
                let repository_target = root.join(&relative);
                if repository_target.exists() {
                    repository_target
                } else {
                    target
                }
            } else {
                target
            };
            let label = format!(
                "{} -> {raw}",
                file.strip_prefix(root).unwrap_or(file).display()
            );
            if !target.exists() {
                failures.push(format!("{label}: missing file"));
                continue;
            }
            if target.extension().and_then(|extension| extension.to_str()) != Some("md") {
                continue;
            }
            let target_markdown = fs::read_to_string(&target)
                .unwrap_or_else(|error| panic!("read {}: {error}", target.display()));
            if !heading_slugs(&target_markdown).contains(&fragment) {
                failures.push(format!("{label}: missing fragment"));
            }
        }
    }
    failures
}

#[test]
fn untracked_markdown_is_out_of_scope() {
    let root = git_fixture();
    fs::write(root.path().join("tracked.md"), "# Present\n").unwrap();
    git_add(root.path(), "tracked.md");
    fs::write(
        root.path().join("untracked.md"),
        "# Present\n\n[broken](#missing)\n",
    )
    .unwrap();

    let files = tracked_markdown_files(root.path()).unwrap();
    assert_eq!(files, vec![root.path().join("tracked.md")]);
    assert!(markdown_fragment_failures(root.path(), &files).is_empty());
}

#[test]
fn tracked_broken_markdown_fragment_is_reported() {
    let root = git_fixture();
    fs::write(
        root.path().join("tracked.md"),
        "# Present\n\n[broken](#missing)\n",
    )
    .unwrap();
    git_add(root.path(), "tracked.md");

    let files = tracked_markdown_files(root.path()).unwrap();
    assert_eq!(
        markdown_fragment_failures(root.path(), &files),
        vec!["tracked.md -> #missing: missing fragment"]
    );
}

#[test]
fn markdown_enumeration_requires_a_git_work_tree() {
    let root = tempfile::tempdir().unwrap();
    let error = tracked_markdown_files(root.path()).unwrap_err();
    assert!(error.contains("cannot enumerate tracked Markdown files"));
    assert!(error.contains("git rev-parse failed"));
    assert!(error.contains(root.path().to_str().unwrap()));
}

#[test]
fn repository_root_markdown_paths_resolve_from_nested_documents() {
    let root = git_fixture();
    fs::create_dir_all(root.path().join("docs")).unwrap();
    fs::create_dir_all(root.path().join("bindings/python")).unwrap();
    fs::write(
        root.path().join("docs/features.md"),
        "# Browser Rendering\n",
    )
    .unwrap();
    fs::write(
        root.path().join("bindings/python/README.md"),
        "[Browser](docs/features.md#browser-rendering)\n",
    )
    .unwrap();
    git_add(root.path(), "docs/features.md");
    git_add(root.path(), "bindings/python/README.md");

    let files = tracked_markdown_files(root.path()).unwrap();
    assert!(markdown_fragment_failures(root.path(), &files).is_empty());
}

fn git_fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let output = Command::new("git")
        .arg("-C")
        .arg(root.path())
        .args(["init", "--quiet"])
        .output()
        .expect("run git init");
    assert!(
        output.status.success(),
        "git init failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    root
}

fn git_add(root: &Path, path: &str) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["add", "--", path])
        .output()
        .expect("run git add");
    assert!(
        output.status.success(),
        "git add failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn relative_fragment(raw: &str) -> Option<(PathBuf, String)> {
    let target = raw.split_whitespace().next()?;
    if target.starts_with("//") || has_scheme(target) {
        return None;
    }
    let (path, fragment) = target.split_once('#')?;
    if fragment.is_empty() {
        return None;
    }
    Some((PathBuf::from(path), fragment.to_string()))
}

fn has_scheme(target: &str) -> bool {
    target.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
            })
    })
}

fn link_targets(markdown: &str) -> Vec<String> {
    let mut targets = Vec::new();
    for line in non_fenced_lines(markdown) {
        let line = strip_inline_code(line);
        targets.extend(targets_in_line(&line));
    }
    targets
}

fn non_fenced_lines(markdown: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    for line in markdown.lines() {
        if let Some((marker, length, bare)) = fence_marker(line) {
            match fence {
                None => {
                    fence = Some((marker, length));
                    continue;
                }
                Some((open_marker, open_length))
                    if marker == open_marker && length >= open_length && bare =>
                {
                    fence = None;
                    continue;
                }
                _ => {}
            }
        }
        if fence.is_none() {
            lines.push(line);
        }
    }
    lines
}

fn fence_marker(line: &str) -> Option<(char, usize, bool)> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let length = trimmed
        .chars()
        .take_while(|character| *character == marker)
        .count();
    if length < 3 {
        return None;
    }
    Some((marker, length, trimmed[length..].trim().is_empty()))
}

fn strip_inline_code(line: &str) -> String {
    let mut stripped = String::new();
    let mut in_code = false;
    for character in line.chars() {
        if character == '`' {
            in_code = !in_code;
            continue;
        }
        if !in_code {
            stripped.push(character);
        }
    }
    stripped
}

fn targets_in_line(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        let after = &rest[start + 2..];
        let Some(end) = after.find(')') else {
            break;
        };
        targets.push(after[..end].trim().to_string());
        rest = &after[end + 1..];
    }
    targets
}

fn heading_slugs(markdown: &str) -> HashSet<String> {
    let mut slugs = HashSet::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for line in non_fenced_lines(markdown) {
        let Some(heading) = heading_text(line) else {
            continue;
        };
        let base = slugify(heading);
        let count = counts.entry(base.clone()).or_insert(0);
        let slug = if *count == 0 {
            base.clone()
        } else {
            format!("{base}-{count}")
        };
        *count += 1;
        slugs.insert(slug);
    }
    slugs
}

fn heading_text(line: &str) -> Option<&str> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let level = trimmed
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &trimmed[level..];
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    Some(rest.trim())
}

fn slugify(heading: &str) -> String {
    let text = heading.trim().trim_start_matches('#').trim();
    let text = text.trim_end_matches('#').trim_end();
    let mut slug = String::new();
    for character in text.to_lowercase().chars() {
        if character.is_alphanumeric() || character == ' ' || character == '-' || character == '_' {
            slug.push(character);
        }
    }
    slug.replace(' ', "-")
}

fn unresolved_same_file(markdown: &str) -> Vec<String> {
    let slugs = heading_slugs(markdown);
    link_targets(markdown)
        .iter()
        .filter_map(|raw| relative_fragment(raw))
        .filter(|(path, _)| path.as_os_str().is_empty())
        .map(|(_, fragment)| fragment)
        .filter(|fragment| !slugs.contains(fragment))
        .collect()
}

#[test]
fn synthetic_broken_fragment_is_reported() {
    assert_eq!(
        unresolved_same_file("# Present\n\n[broken](#missing)\n"),
        vec!["missing".to_string()]
    );
}

#[test]
fn fenced_code_fragment_is_ignored() {
    assert!(unresolved_same_file("# Present\n\n```\n[broken](#missing)\n```\n").is_empty());
}

#[test]
fn inline_code_fragment_is_ignored() {
    assert!(unresolved_same_file("# Present\n\n`[broken](#missing)`\n").is_empty());
}

#[test]
fn matching_fragment_resolves() {
    assert!(unresolved_same_file("# Present\n\n[ok](#present)\n").is_empty());
}

#[test]
fn duplicate_headings_receive_github_style_suffixes() {
    let slugs = heading_slugs("# Same\n\n## Same\n");
    assert!(slugs.contains("same"));
    assert!(slugs.contains("same-1"));
}

#[test]
fn punctuation_is_dropped_from_headings() {
    assert_eq!(
        slugify("Legacy call compatibility and web field aliases"),
        "legacy-call-compatibility-and-web-field-aliases"
    );
    assert_eq!(
        slugify("Keyless-tier degradation runbook"),
        "keyless-tier-degradation-runbook"
    );
}
