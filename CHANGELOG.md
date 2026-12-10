# Changelog

All notable changes to Typrest are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-10

First public release: a Rust HTTP service that validates JSON payloads, renders Typst templates,
and returns PDF bytes. Filesystem-backed templates only.

### Added

- Filesystem projects configured by `typrest.toml`, with ancestor discovery. Template IDs come from
  folders; templates support recursive sources, `_shared/` files, nested assets, and
  template-local fonts.
- Optional `schema.yml` (with `schema.json` accepted for compatibility): recursive validation,
  defaults, enums, and deterministic error paths.
- In-process Typst compilation and PDF export, with the request payload available as
  `sys.inputs.data`. Literal, fully versioned `@preview` packages are downloaded during preparation
  into a project-local cache.
- Startup preparation: every template is loaded, prepared, and warm-compiled before the socket
  binds, and failures are aggregated across templates.
- Watch mode with atomic reloads that keep the last known good template when a change fails.
- CLI: `typrest init`, `check`, `serve`, and `render`. `render` writes one template and payload to a
  PDF file without starting a server. `typrest --version` prints the package version.
- HTTP API: PDF render, health, and prepared-template metadata routes, with structured JSON errors
  for validation and compilation failures.
- Pretty diagnostics and JSON Lines output, with warnings, hints, traces, and safe locations.
- Bounded render concurrency with a FIFO queue (`[server].max_concurrent_renders`,
  `max_queued_renders`). Renders run off the async runtime; a full queue returns
  `503 render_capacity_exceeded` with `Retry-After`, and a panic during compilation returns
  `500 render_execution_failed` while the server keeps serving.
- Request body limit (`[server].max_body_bytes`) with a JSON `413 payload_too_large` response.
- Graceful shutdown on `SIGTERM` and `SIGINT` with a bounded drain
  (`[server].shutdown_timeout_seconds`).
- Optional embedded development Web UI at `/_webui`, with schema-aware payload controls and PDF
  preview.
- `typrest init --agents` writes `AGENTS.md`, `CLAUDE.md`, and a `typrest` Agent Skill for Claude
  Code, Codex, and OpenCode. The skill can also be installed with `npx skills add talis-fb/typrest`.
- One-line install for Linux and WSL: `curl -fsSL https://typrest.talison.dev/install.sh | sh`.
  It checks the SHA-256, installs into `~/.local/bin`, and accepts `TYPREST_VERSION` and
  `TYPREST_INSTALL_DIR`.
- Release artifacts: a static `x86_64-unknown-linux-musl` archive
  (`typrest-v0.1.0-x86_64-linux.tar.gz`, plus the unversioned `typrest-x86_64-linux.tar.gz` that the
  install script downloads) with `.sha256` files, and a `linux/amd64` container image at
  `ghcr.io/talis-fb/typrest`.
- Example projects under `examples/`, and the public website with a user guide at
  <https://typrest.talison.dev>.

### Changed

- `typrest serve` binds to `127.0.0.1` by default. The container image and `docker-compose.yml` pass
  `--hostname 0.0.0.0` explicitly.

[Unreleased]: https://github.com/talis-fb/typrest/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/talis-fb/typrest/releases/tag/v0.1.0
