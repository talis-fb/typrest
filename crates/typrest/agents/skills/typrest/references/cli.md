# Command line

```text
typrest [--log-format <pretty|json>] [--color <auto|always|never>] <command>

typrest init [PATH] [--agents]
typrest check
typrest render <TEMPLATE_ID> --output <PATH> [--payload <JSON> | --payload-file <PATH|->]
typrest serve [--port <PORT>] [--hostname <IPV4>] [--watch]
typrest --version
```

`check`, `render`, and `serve` find `typrest.toml` in the current folder or the nearest folder
above it. All output, errors included, goes to stdout.

## `init`

Creates `typrest.toml` and a `hello-world` template. It refuses a folder that already has
`typrest.toml` or `templates/`. `--agents` also writes instructions for AI coding agents.

## `check`

Compiles and exports every template with schema-derived sample data, without a server. Exit `0`
when all work, warnings included; `1` otherwise. Run it before `serve`, in CI, and before
finishing any change.

## `render`

Renders one template to a file, without a server.

```bash
typrest render hello-world --output hello.pdf --payload '{"name":"Ada"}'
typrest render invoice --payload-file payload.json -o invoice.pdf
typrest --log-format json render invoice --payload-file payload.json -o invoice.pdf
```

- `--output` is required; its folder must exist; stdout (`-`) is not supported.
- Without a payload option, the payload is `{}`.
- The output is written only on success, so an old PDF can remain after a failure. Check the exit
  status.
- Only the named template is loaded, and it is not compiled with sample data. Use `check` for
  that.
- Exit `0` on success, `1` on failure, `2` on wrong arguments.

With `--log-format json`, a failed render ends with one `render.failed` event whose `error_kind`
says what happened (a broken `typrest.toml` is reported without this event):

| `error_kind` | Meaning |
|---|---|
| `invalid_template_id`, `template_not_found` | Wrong template ID |
| `invalid_json` | The payload is not JSON |
| `payload_read_failed` | The payload file cannot be read |
| `schema_validation_failed` | The payload breaks the schema; earlier events list the fields |
| `template_load_failed` | Files or `schema.yml` cannot be loaded |
| `template_prepare_failed` | Package or preparation problem |
| `compilation_failed`, `render_execution_failed`, `pdf_export_failed` | The template failed |
| `output_write_failed` | The PDF cannot be written |

## `serve`

Compiles every template, then listens (`127.0.0.1:8080` by default). It exits with `1` without
opening the port when any template is broken. `--hostname` takes an IPv4 address, not a name.
`--watch` reloads templates on change and keeps the last working version when an edit breaks one.
Changes to `typrest.toml` need a restart.

```bash
typrest serve --watch
curl -X POST http://127.0.0.1:8080/hello-world \
  -H 'Content-Type: application/json' \
  --data '{"name":"Ada"}' --output hello.pdf
```

`serve` runs until stopped, so start it in the background if you need the terminal.
