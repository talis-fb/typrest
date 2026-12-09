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

/// Writes each agent item that does not exist yet. An existing one is kept and reported.
pub(super) fn write_agent_context(project_root: &Path) -> io::Result<()> {
    let instructions = AGENTS_TEMPLATE.replace(DOCKER_IMAGE_PLACEHOLDER, DOCKER_IMAGE);
    write_file(
        project_root,
        AGENTS_FILE,
        &instructions,
        "add the Typrest instructions to it by hand, starting with a pointer to \
         .agents/skills/typrest/SKILL.md",
    )?;
    write_file(
        project_root,
        CLAUDE_FILE,
        CLAUDE_CONTENT,
        "add the line `@AGENTS.md` to it by hand, or Claude Code will not read AGENTS.md",
    )?;
    for skill_dir in SKILL_DIRS {
        write_skill(project_root, skill_dir)?;
    }
    Ok(())
}

fn write_file(project_root: &Path, name: &str, content: &str, hint: &str) -> io::Result<()> {
    // `create_new` never overwrites, and also refuses to write through an existing symlink.
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(project_root.join(name))
    {
        Ok(mut file) => file.write_all(content.as_bytes()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            report_skipped(name, hint);
            Ok(())
        }
        Err(error) => Err(error),
    }
}

fn write_skill(project_root: &Path, skill_dir: &str) -> io::Result<()> {
    let root = project_root.join(skill_dir);
    match root.symlink_metadata() {
        Ok(_) => {
            report_skipped(
                skill_dir,
                "to replace it, delete it and run \
                 `npx skills add talis-fb/typrest --skill typrest --copy`",
            );
            return Ok(());
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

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

fn report_skipped(path: &str, hint: &str) {
    info!(
        event = "project.init.agent_file.skipped",
        path = path,
        "kept existing {path}: {hint}"
    );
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
