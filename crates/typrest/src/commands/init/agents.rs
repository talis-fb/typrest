//! The files `typrest init --agents` writes for AI coding agents.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use rust_embed::Embed;
use tracing::info;

/// The skill, identical to the copy `npx skills add` installs from the repository.
#[derive(Embed)]
#[folder = "agents/skills/typrest/"]
struct Skill;

const AGENTS_FILE: &str = "AGENTS.md";
const AGENTS_TEMPLATE: &str = include_str!("../../../agents/AGENTS.md.tmpl");
const DOCKER_IMAGE_PLACEHOLDER: &str = "{{docker_image}}";
/// The release image, tagged with this binary's major.minor line.
const DOCKER_IMAGE: &str = concat!(
    "ghcr.io/talis-fb/typrest:",
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);

const CLAUDE_FILE: &str = "CLAUDE.md";
const CLAUDE_CONTENT: &str = "@AGENTS.md\n";

/// Codex and OpenCode read the first folder, Claude Code the second.
const SKILL_DIRS: [&str; 2] = [".agents/skills/typrest", ".claude/skills/typrest"];

/// One of the four items `--agents` writes.
#[derive(Clone, Copy)]
enum Item {
    Instructions,
    ClaudeImport,
    Skill(&'static str),
}

const ITEMS: [Item; 4] = [
    Item::Instructions,
    Item::ClaudeImport,
    Item::Skill(SKILL_DIRS[0]),
    Item::Skill(SKILL_DIRS[1]),
];

impl Item {
    fn path(self) -> &'static str {
        match self {
            Item::Instructions => AGENTS_FILE,
            Item::ClaudeImport => CLAUDE_FILE,
            Item::Skill(dir) => dir,
        }
    }

    fn kept_hint(self) -> &'static str {
        match self {
            Item::Instructions => {
                "add the Typrest instructions to it by hand, starting with a pointer to \
                 .agents/skills/typrest/SKILL.md"
            }
            Item::ClaudeImport => {
                "add the line `@AGENTS.md` to it by hand, or Claude Code will not read AGENTS.md"
            }
            Item::Skill(_) => {
                "to replace it, delete it and run \
                 `npx skills add talis-fb/typrest --skill typrest --copy`"
            }
        }
    }

    /// Writes the item, which must not exist yet. One that appeared since the inspection is kept.
    fn write(self, project_root: &Path) -> io::Result<()> {
        let path = project_root.join(self.path());
        let result = match self {
            Item::Instructions => write_new_file(
                &path,
                &AGENTS_TEMPLATE.replace(DOCKER_IMAGE_PLACEHOLDER, DOCKER_IMAGE),
            ),
            Item::ClaudeImport => write_new_file(&path, CLAUDE_CONTENT),
            Item::Skill(_) => write_skill(&path),
        };
        match result {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                self.report_kept();
                Ok(())
            }
            result => result,
        }
    }

    fn report_kept(self) {
        let path = self.path();
        let hint = self.kept_hint();
        info!(
            event = "project.init.agent_file.skipped",
            path = path,
            "kept existing {path}: {hint}"
        );
    }
}

/// The agent items for one project: those that already exist are kept, the others written.
pub(super) struct AgentContext {
    kept: Vec<Item>,
    missing: Vec<Item>,
}

impl AgentContext {
    /// Finds which items exist. It writes nothing, so `init` calls it before creating the project:
    /// an error here leaves the target unchanged.
    pub(super) fn inspect(project_root: &Path) -> io::Result<Self> {
        let mut context = Self {
            kept: Vec::new(),
            missing: Vec::new(),
        };
        for item in ITEMS {
            // `symlink_metadata` also sees a symlink, even a dangling one, as existing.
            match project_root.join(item.path()).symlink_metadata() {
                Ok(_) => context.kept.push(item),
                Err(error) if error.kind() == ErrorKind::NotFound => context.missing.push(item),
                Err(error) => return Err(error),
            }
        }
        Ok(context)
    }

    /// Reports the kept items and writes the missing ones.
    pub(super) fn write(&self, project_root: &Path) -> io::Result<()> {
        for item in &self.kept {
            item.report_kept();
        }
        for item in &self.missing {
            item.write(project_root)?;
        }
        Ok(())
    }
}

fn write_new_file(path: &Path, content: &str) -> io::Result<()> {
    // `create_new` never overwrites, and also refuses to write through an existing symlink.
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(content.as_bytes())
}

/// Copies the skill into `root`, which must not exist. A failed copy is removed: a later run
/// would otherwise keep it as an existing skill.
fn write_skill(root: &Path) -> io::Result<()> {
    if let Some(parent) = root.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(root)?;
    let result = copy_skill(root);
    if result.is_err() {
        // Best effort: the copy error is the one to report.
        let _ = fs::remove_dir_all(root);
    }
    result
}

fn copy_skill(root: &Path) -> io::Result<()> {
    for name in Skill::iter() {
        let Some(file) = Skill::get(&name) else {
            continue;
        };
        let path = root.join(name.as_ref());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, file.data)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Skill;

    #[test]
    fn skill_states_the_version_it_describes() {
        let skill = Skill::get("SKILL.md").unwrap();
        let skill = std::str::from_utf8(&skill.data).unwrap();
        let version = format!(
            "Typrest {}.{}",
            env!("CARGO_PKG_VERSION_MAJOR"),
            env!("CARGO_PKG_VERSION_MINOR")
        );

        assert!(skill.contains(&version), "SKILL.md must describe {version}");
    }
}
