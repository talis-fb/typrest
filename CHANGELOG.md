# Changelog

All notable changes to Typrest are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- One-line install for Linux and WSL: `curl -fsSL https://typrest.talison.dev/install.sh | sh`.
  It checks the SHA-256, installs into `~/.local/bin`, and accepts `TYPREST_VERSION` and
  `TYPREST_INSTALL_DIR`. Releases also carry `typrest-x86_64-linux.tar.gz`, an unversioned copy of
  the archive that the script downloads.
- `typrest init --agents` writes `AGENTS.md`, `CLAUDE.md`, and a `typrest` Agent Skill for Claude
  Code, Codex, and OpenCode. The skill can also be installed with `npx skills add talis-fb/typrest`.
- `typrest --version` prints the package version.
- Request body limit (`[server].max_body_bytes`) with a JSON `413 payload_too_large` response.
- Graceful shutdown on `SIGTERM` and `SIGINT` with a bounded drain
  (`[server].shutdown_timeout_seconds`).

### Changed

- `typrest serve` binds to `127.0.0.1` by default. The container image and `docker-compose.yml` pass
  `--hostname 0.0.0.0` explicitly.
