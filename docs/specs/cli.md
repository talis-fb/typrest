# CLI specification

- **Status:** Current
- **Scope:** The `typrest` command line: project discovery, `init`, `check`, `render`, `serve`, and
  global options, implemented in `crates/typrest/src/commands/`.

## Purpose

The Typrest CLI manages filesystem-mode projects. It creates a project with `typrest init`, validates
all templates with `typrest check`, renders one template to a file with `typrest render`, and starts
the HTTP server with `typrest serve`.

## Requirements

### Command summary

```text
typrest [--log-format <pretty|json>] [--color <auto|always|never>] <command>
typrest --version

typrest init [path] [--agents]
typrest check
typrest render <TEMPLATE_ID> --output <PATH> [--payload <JSON> | --payload-file <PATH|->]
typrest serve [--port <port>] [--hostname <ipv4>] [--watch]
```

- **REQ-CLI-001:** The CLI MUST provide the commands `init`, `check`, `render`, and `serve` and no
  others.
- **REQ-CLI-002:** Global options MAY appear before or after the subcommand.
- **REQ-CLI-003:** The process MUST exit successfully only when the selected command completes
  successfully. A `serve` stopped by `SIGTERM` or `SIGINT` that drains in time completes
  successfully.
- **REQ-CLI-004:** CLI errors MUST be emitted as structured tracing events, not ad hoc panic text.
- **REQ-CLI-005:** `typrest --version` MUST print `typrest <version>` using the package version and
  exit successfully.

### Project model and discovery

A Typrest project contains a `typrest.toml` at its root and a templates directory selected by
`templates_root`:

```text
project/
  typrest.toml
  .typrest/                 # generated package cache, when needed
    packages/
  templates/
    financial/
      invoice/
        main.typ
        schema.yml
    _shared/
      brand.typ
```

- **REQ-CLI-010:** `check`, `render`, and `serve` MUST walk upward from the current working
  directory and use the nearest ancestor containing `typrest.toml`. A missing file MUST fail the
  command.
- **REQ-CLI-011:** `templates_root` MUST be resolved relative to that project root. Path and validation
  rules are in the [`typrest.toml` specification](typrest-toml.md).
- **REQ-CLI-012:** Template discovery MUST follow the [template layout](templates.md).

### `typrest init`

```text
typrest init [path] [--agents]
```

- **REQ-CLI-020:** With no path, the current directory MUST be the target. A relative path MUST resolve
  from the current directory; an absolute path MUST be used directly.
- **REQ-CLI-021:** The command MUST create `typrest.toml` (see `REQ-CFG-040`) and a `templates/hello-world`
  template containing `main.typ` and `schema.yml`:

  ```text
  typrest.toml
  templates/
    hello-world/
      main.typ
      schema.yml
  ```

- **REQ-CLI-022:** The generated `main.typ` MUST be:

  ```typst
  #let data = json(bytes(sys.inputs.data))

  = Hello #data.name
  ```

- **REQ-CLI-023:** The generated `schema.yml` MUST be:

  ```yaml
  schemaVersion: v1
  request:
    body:
      type: object
      properties:
        name:
          type: string
          default: World
  ```

- **REQ-CLI-024:** The command MUST fail without overwriting when the target exists as a
  non-directory, when `typrest.toml` already exists in the target, or when `templates/` already
  exists in the target.
- **REQ-CLI-025:** With `--agents`, the command MUST also write these four items in the target:
  `AGENTS.md`, with the Docker image tag of the binary's major.minor version; `CLAUDE.md`,
  containing only `@AGENTS.md`; and two byte-identical copies of the `typrest` agent skill,
  `.agents/skills/typrest/` and `.claude/skills/typrest/`. Without the flag, the command MUST NOT
  write any of them.
- **REQ-CLI-026:** Each of the four items that already exists MUST be kept unchanged, without
  failing the command, and reported by an `INFO` `project.init.agent_file.skipped` event whose
  message says what to do by hand. Any other I/O error MUST fail the command.
- **REQ-CLI-027:** The command MUST find which of the four items exist before it writes anything,
  so an error found then leaves the target unchanged. When writing an item fails after the project
  was created, the error MUST say that the project was created, and a partly written skill folder
  MUST be removed.

### `typrest check`

- **REQ-CLI-030:** After project discovery, `check` MUST list, load, prepare, warm-compile, and
  PDF-export every template using the same registry build as server startup.
- **REQ-CLI-031:** Failures MUST be collected and reported in deterministic template-ID order.
- **REQ-CLI-032:** Literal, fully versioned `@preview` imports MUST be downloaded when absent from the
  project-local `.typrest/packages` cache. Package resolution failures MUST make the check fail.
  See [Template layout](templates.md) (`REQ-TPL-060` to `REQ-TPL-064`).
- **REQ-CLI-033:** Warnings MUST be displayed and MUST return exit status `0`. Configuration, load,
  schema, compilation, or export failure MUST return exit status `1`.
- **REQ-CLI-034:** `check` MUST write timestamped lifecycle events to stdout: each template reports when
  compilation starts and completes, and a successful check reports `templates ready: <count>`.
  Missing packages report installation start and completion. Package cache hits use `DEBUG` and are
  hidden by the default filter. Warnings and errors also use stdout.

### `typrest render`

```text
typrest render <TEMPLATE_ID> --output <PATH> [--payload <JSON> | --payload-file <PATH|->]
```

| Argument | Default | Behavior |
|---|---|---|
| `<TEMPLATE_ID>` | required | Template ID, with the grammar of the HTTP path (`REQ-TPL-001` to `REQ-TPL-003`) |
| `-o, --output <PATH>` | required | PDF file to write |
| `--payload <JSON>` | none | JSON payload given inline |
| `--payload-file <PATH>` | none | File containing the JSON payload; `-` reads stdin to end of file |

- **REQ-CLI-060:** `render` MUST render one template to a PDF file without starting a server. The
  PDF MUST NOT be written to stdout.
- **REQ-CLI-061:** A missing or empty `--output`, `--output -`, or the use of both `--payload` and
  `--payload-file` MUST be a usage error with exit status `2`.
- **REQ-CLI-062:** Without a payload option, and for an empty payload file or stream, the payload
  MUST be `{}`. An empty `--payload` value is invalid JSON. `[server].max_body_bytes` MUST NOT
  apply.
- **REQ-CLI-063:** Relative `--output` and `--payload-file` paths MUST resolve from the current
  directory, not the project root.
- **REQ-CLI-064:** The output's parent MUST be an existing directory and is not created.
- **REQ-CLI-065:** The template ID MUST be one that template discovery lists (`REQ-CLI-012`). The
  error SHOULD suggest up to three close template IDs.
- **REQ-CLI-066:** `render` MUST load and prepare only the selected template, including `_shared/`,
  so a broken unrelated template does not block it. Packages resolve as in `REQ-CLI-032`.
- **REQ-CLI-067:** `render` MUST NOT warm-compile the template. It therefore does not prove that
  `serve` would start; `check` does.
- **REQ-CLI-068:** Schema validation, defaults, and compilation MUST behave as on the HTTP render
  route (`REQ-HTTP-020` to `REQ-HTTP-025`).
- **REQ-CLI-069:** The output file MUST be written only after a successful render. A failure MUST
  leave an existing file unchanged.
- **REQ-CLI-070:** `render` MUST exit with status `0` on success, warnings included, and `1` on any
  failure other than a usage error.
- **REQ-CLI-071:** A failure other than a project configuration failure MUST end with one `ERROR`
  `render.failed` event. Its `error_kind` MUST be the matching `REQ-HTTP-041` code,
  `pdf_export_failed`, or one of `payload_read_failed`, `output_write_failed`,
  `template_load_failed`, and `template_prepare_failed`.

### `typrest serve`

| Option | Default | Behavior |
|---|---|---|
| `--port <port>` | `8080` | TCP port to bind |
| `--hostname <ipv4>` | `127.0.0.1` | IPv4 bind address; hostnames and IPv6 are not accepted |
| `--watch` | disabled | Reload changed templates while keeping last known good entries |

- **REQ-CLI-040:** `serve` MUST build and warm-compile the registry before binding its socket.
- **REQ-CLI-041:** `serve` MUST fail before listening when project configuration is missing or invalid,
  the templates root is invalid, or any startup template fails.
- **REQ-CLI-042:** Startup MUST use the same package, template-compilation, warning, error, and
  ready-count events as `check`, followed by an ordinary `server.starting` tracing event. Every
  process event MUST use stdout.
- **REQ-CLI-043:** With `--watch`, a successful full rebuild MUST log a new ready count, and a
  single-template reload MUST log that template's lifecycle and reload outcome.
  Watch behavior is defined in [Template lifecycle](../architecture/template-lifecycle.md).

- **REQ-CLI-044:** `serve` MUST report the effective `max_concurrent_renders`,
  `max_queued_renders`, and `max_body_bytes` as structured fields of the `server.starting` event.

#### Shutdown

The drain deadline is `[server].shutdown_timeout_seconds` in
[`typrest.toml`](typrest-toml.md#server) (`REQ-CFG-056`); `serve` has no flag for it.

- **REQ-CLI-045:** On the first `SIGTERM` or `SIGINT`, `serve` MUST stop watch mode, stop accepting
  new connections, close idle connections, and let in-flight requests complete for at most the
  shutdown timeout.
- **REQ-CLI-046:** `serve` MUST exit with status `0` when all in-flight requests finish within the
  shutdown timeout, and with status `1` when the deadline elapses first or a second signal arrives.
  A second `SIGTERM` or `SIGINT` MUST cause immediate exit. A signal received before the server
  binds, during project loading or warm compilation, MUST abort startup with status `1`.
- **REQ-CLI-047:** Shutdown MUST log `server.shutdown.started` (field `signal`, plus
  `context = "startup"` when it aborts startup), then `server.shutdown.completed` (field
  `duration_ms`) or `server.shutdown.timed_out` (field `timeout_ms`), on stdout like every process
  event (`REQ-LOG-010`). A second signal logs `server.shutdown.forced` before exiting.
- **REQ-CLI-048:** After the drain completes or its deadline elapses, the process MUST exit without
  waiting for detached compilations.
- **REQ-CLI-052:** `serve` MUST bind to loopback by default because the server has no authentication.
  Exposing it on other interfaces requires an explicit `--hostname`, such as `--hostname 0.0.0.0` in
  a container.

### Diagnostic options

| Option | Default | Behavior |
|---|---|---|
| `--log-format pretty\|json` | `pretty` | Human diagnostics or JSON Lines |
| `--color auto\|always\|never` | `auto` | ANSI policy for pretty output |
| `RUST_LOG` | `typrest=info` | Tracing event filtering |

- **REQ-CLI-050:** JSON output MUST NOT contain ANSI codes.
- **REQ-CLI-051:** The CLI MUST NOT expose a `--verbose` option. Lifecycle output is classified
  centrally so a future option can enable verbose details without changing package or
  compilation behavior.

See [Compiler diagnostics](diagnostics.md) and [Logging and process output](logging.md).

## Examples

None. The generated project in REQ-CLI-021 to REQ-CLI-023 is the canonical example.

## Non-goals

Writing the PDF to stdout, formats other than PDF, batch rendering, Store commands, publishing,
remote registries, and environment-variable configuration overrides are not part of this
specification.

## Related documents

- [`typrest.toml` specification](typrest-toml.md)
- [Template layout](templates.md)
- [Compiler diagnostics](diagnostics.md)
- [Logging and process output](logging.md)
- [Template lifecycle](../architecture/template-lifecycle.md)
