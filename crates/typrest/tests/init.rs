use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::tempdir;

const SKILL_DIRS: [&str; 2] = [".agents/skills/typrest", ".claude/skills/typrest"];

fn typrest(current_dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_typrest"))
        .env_remove("RUST_LOG")
        .current_dir(current_dir)
        .args(args)
        .output()
        .unwrap()
}

/// Every file under `root`, by relative path.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let relative = path.strip_prefix(root).unwrap().to_path_buf();
                found.insert(relative, fs::read(path).unwrap());
            }
        }
    }
    found
}

fn skill_source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("agents/skills/typrest")
}

#[test]
fn init_with_agents_writes_instructions_and_both_skill_copies() {
    let root = tempdir().unwrap();

    let output = typrest(root.path(), &["init", "--agents"]);

    assert!(output.status.success());
    let instructions = fs::read_to_string(root.path().join("AGENTS.md")).unwrap();
    let image = format!(
        "ghcr.io/talis-fb/typrest:{}.{}",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR")
    );
    assert!(instructions.contains(&image));
    assert!(!instructions.contains("{{"));
    assert_eq!(
        fs::read_to_string(root.path().join("CLAUDE.md")).unwrap(),
        "@AGENTS.md\n"
    );
    let source = files(&skill_source());
    assert!(source.contains_key(Path::new("SKILL.md")));
    for skill_dir in SKILL_DIRS {
        assert_eq!(files(&root.path().join(skill_dir)), source, "{skill_dir}");
    }
}

#[test]
fn init_without_agents_writes_no_agent_files() {
    let root = tempdir().unwrap();

    let output = typrest(root.path(), &["init"]);

    assert!(output.status.success());
    for name in ["AGENTS.md", "CLAUDE.md", ".agents", ".claude"] {
        assert!(!root.path().join(name).exists(), "{name}");
    }
}

#[test]
fn init_with_agents_keeps_each_existing_item_and_writes_the_others() {
    let items = [
        ("AGENTS.md", "AGENTS.md", "by hand"),
        ("CLAUDE.md", "CLAUDE.md", "`@AGENTS.md`"),
        (
            SKILL_DIRS[0],
            ".agents/skills/typrest/SKILL.md",
            "npx skills add",
        ),
        (
            SKILL_DIRS[1],
            ".claude/skills/typrest/SKILL.md",
            "npx skills add",
        ),
    ];
    for (item, existing_file, hint) in items {
        let root = tempdir().unwrap();
        let existing = root.path().join(existing_file);
        fs::create_dir_all(existing.parent().unwrap()).unwrap();
        fs::write(&existing, "mine").unwrap();

        let output = typrest(root.path(), &["init", "--agents", "--color", "never"]);

        assert!(output.status.success(), "{item}");
        assert_eq!(fs::read_to_string(&existing).unwrap(), "mine", "{item}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout.matches("kept existing").count(), 1, "{stdout}");
        assert!(
            stdout.contains(&format!(" INFO kept existing {item}: ")),
            "{stdout}"
        );
        assert!(stdout.contains(hint), "{stdout}");
        for (other, other_file, _) in items {
            if other != item {
                assert!(root.path().join(other_file).is_file(), "{item}: {other}");
            }
        }
    }
}

#[test]
fn init_with_agents_writes_into_the_target_directory() {
    let root = tempdir().unwrap();

    let output = typrest(root.path(), &["init", "pdf", "--agents"]);

    assert!(output.status.success());
    assert!(root.path().join("pdf/AGENTS.md").is_file());
    assert!(!root.path().join("AGENTS.md").exists());
}

#[test]
fn init_with_agents_creates_nothing_when_an_item_cannot_be_inspected() {
    let root = tempdir().unwrap();
    fs::write(root.path().join(".claude"), "").unwrap();

    let output = typrest(root.path(), &["init", "--agents"]);

    assert!(!output.status.success());
    for name in [
        "typrest.toml",
        "templates",
        "AGENTS.md",
        "CLAUDE.md",
        ".agents",
    ] {
        assert!(!root.path().join(name).exists(), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn init_with_agents_reports_a_created_project_when_a_later_write_fails() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempdir().unwrap();
    let skills = root.path().join(".claude/skills");
    fs::create_dir_all(&skills).unwrap();
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::create_dir(skills.join("probe")).is_ok() {
        // Running as root: permissions cannot make the write fail.
        return;
    }

    let output = typrest(root.path(), &["init", "--agents", "--color", "never"]);
    fs::set_permissions(&skills, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("the project was created, but not all agent files were"),
        "{stdout}"
    );
    assert!(root.path().join("typrest.toml").is_file());
    assert!(root.path().join("AGENTS.md").is_file());
    assert_eq!(
        files(&root.path().join(SKILL_DIRS[0])),
        files(&skill_source())
    );
    assert!(!root.path().join(SKILL_DIRS[1]).exists());
}

/// Keeps the skill's example project in step with the product.
#[test]
fn skill_example_project_passes_check_and_renders_its_payload() {
    let example = skill_source().join("references/example");
    let output_dir = tempdir().unwrap();
    let pdf = output_dir.path().join("receipt.pdf");

    let check = typrest(&example, &["check"]);
    let render = typrest(
        &example,
        &[
            "render",
            "receipt",
            "--payload-file",
            "templates/receipt/payload.json",
            "--output",
            pdf.to_str().unwrap(),
        ],
    );

    for output in [check, render] {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{stdout}");
        assert!(!stdout.contains("warning"), "{stdout}");
    }
}
