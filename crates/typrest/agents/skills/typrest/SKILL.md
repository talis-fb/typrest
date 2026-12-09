---
name: typrest
description: Build and debug Typrest projects, where Typst templates are rendered to PDF over HTTP. Use when a task mentions Typrest, the typrest command, a typrest.toml file, a Typrest schema.yml, generating PDFs from Typst templates through an HTTP service, or calling such a service from application code.
---

# Typrest

Typrest is an HTTP service. A client posts JSON to a route; Typrest validates it against the
template's `schema.yml`, compiles a [Typst](https://typst.app/docs/) template with it, and returns
the PDF bytes. Templates are files in the project. There is no database.

This skill describes **Typrest 0.1**. Run `typrest --version` to see what the project uses, and
`typrest <command> --help` when unsure about an option. If `typrest` is not on `PATH`, use Docker:
read [references/docker.md](references/docker.md).

## Project layout

```text
typrest.toml                 # schema_version = "v1", templates_root = "templates"
templates/
  _shared/theme.typ          # importable by every template as "/_shared/theme.typ"
  receipt/                   # template ID "receipt", route POST /receipt
    main.typ                 # entrypoint; its folder is a template
    schema.yml               # payload schema, exactly this name
  letters/welcome/main.typ   # template ID "letters/welcome"
.typrest/                    # generated package cache; add to .gitignore
```

Create a new project with `typrest init [path]`. A complete working project is in
[references/example/](references/example/).

## Workflow

1. Run `typrest --version`, then look for `typrest.toml` and the existing templates.
2. Write `schema.yml` first, then `main.typ`. Keep a realistic `payload.json` beside them.
3. Render the template and read the errors:
   `typrest render receipt --payload-file templates/receipt/payload.json --output receipt.pdf`
4. Run `typrest check`. It must exit `0` before you call the work done. `render` does not replace
   it: only `check` compiles every template with the empty sample data that `serve` uses at
   startup.
5. Check what the PDF shows, for example with `pdftotext receipt.pdf -` if it is installed.
6. Read the warnings. An unknown font is only a warning, and `check` still exits `0`.

Neither `check` nor `render` needs a running server.

## Rules that break templates when ignored

1. **Read the payload exactly like this.** Schema defaults are already applied.

   ```typst
   #let data = json(bytes(sys.inputs.data))
   ```

2. **`schema.yml` is not JSON Schema.** It starts with `schemaVersion: v1` and `request.body`.
   `required` is a boolean on each property, never a list. Types are `string`, `number`,
   `boolean`, `object`, `array`, `null`; there is no `integer`. The file is never `schema.yaml`.
   Read [references/schema.md](references/schema.md) before writing one.
3. **A template that reads fields needs a schema.** At startup Typrest renders every template with
   sample data built from the schema: the default, else the first enum value, else `""`, `0`,
   `false`, `null`, with declared object properties filled in and every array empty. The template
   must compile with empty strings, zeros, and empty arrays.
4. **Give optional properties a `default`.** Without one, a request that omits the property has no
   such key, and `data.note` fails. `check` does not catch this, because its sample data includes
   every declared property.
5. **No system fonts.** Only Typst's embedded fonts (such as Libertinus Serif and New Computer
   Modern) and `.ttf`/`.otf` files bundled in the template folder or `_shared/` exist.
6. **Templates are self-contained.** Nothing outside the template folder and `_shared/` can be
   read, and there is no network or filesystem access.
7. **Packages are literal, exact `@preview` imports**, such as
   `#import "@preview/cetz:0.4.2": canvas`. No other namespace, version range, or computed path.

## What Typrest does not do

Do not invent these; they do not exist: authentication or API keys, uploading or publishing
templates over HTTP, template versions or tags, a database or object storage, an SDK, output
formats other than PDF, batch rendering, and environment variables that override `typrest.toml`.

## References

- [references/templates.md](references/templates.md): layout, data, `_shared/`, assets, fonts,
  packages, and `typrest.toml`.
- [references/schema.md](references/schema.md): the schema dialect.
- [references/cli.md](references/cli.md): `init`, `check`, `render`, `serve`, and their errors.
- [references/http.md](references/http.md): routes, errors, and client code.
- [references/docker.md](references/docker.md): running every command through Docker.
- [Typst documentation](https://typst.app/docs/) for the template language itself.
