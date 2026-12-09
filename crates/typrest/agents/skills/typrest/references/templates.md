# Templates

## Identity and discovery

- Any folder under `templates_root` that contains `main.typ` is a template. Its ID is its path
  relative to `templates_root`, and its route is `POST /<id>`.
- Folders without `main.typ` only group templates. Nothing below a template folder is another
  template.
- Each path segment uses ASCII letters, digits, `-`, and `_`, and must not start with `_`. Any
  other folder name fails discovery.
- Folders starting with `_` are skipped and reserved. `main.typ` directly in `templates_root` is
  an error.

## `typrest.toml`

```toml
schema_version = "v1"        # required
templates_root = "templates" # required, relative, inside the project
web_ui = true                # development UI at /_webui/; default false

[server]                     # optional, used by serve only
max_concurrent_renders = 4
max_queued_renders = 8
max_body_bytes = 2097152
shutdown_timeout_seconds = 25
```

Ports and hostnames are `serve` options, not configuration.

## Reading data

```typst
#let data = json(bytes(sys.inputs.data))

= Invoice #data.number
```

`data` is an ordinary Typst value: dictionaries, arrays, strings, numbers, booleans, `none`.
Strings are inserted as text, never as markup.

The schema applies defaults before compilation. A property with no default that the caller omits
is absent: give it a default, or read it with `data.at("note", default: "")`. The properties of an
optional object are defaulted only when the caller sends that object, so guard it:

```typst
#let discount = if "discount" in data { data.discount.percent } else { 0 }
```

## The startup sample

`check` and `serve` render each template once with sample data from its schema: defaults, else the
first enum value, else `""`, `0`, `false`, `null`, with declared object properties filled in and
every array empty. Write templates that accept it:

```typst
#let total = data.items.map(item => item.price).sum(default: 0)
#if data.series.len() > 0 [ /* charts fail on no data */ ]
#if data.date != "" [ /* parse the date only when there is one */ ]
```

Also guard division by a number that may be `0`. A template without a schema is rendered with
`{}`, so it cannot read any field.

## Shared code, assets, and fonts

- `templates/_shared/` is added to every template: `#import "/_shared/theme.typ": *`. A shared
  file wins over a template file with the same path.
- In a shared file, a relative path resolves from `_shared/` and a `/` path from the template
  being rendered. A shared function that opens a path string it was given looks in `_shared/`:
  pass `path("assets/x.svg")` or `image("assets/x.svg")` instead of the bare string.
- A template reads files in its own folder with paths relative to `main.typ`:
  `#image("assets/logo.svg", width: 3cm)`. Longer templates can be split into several `.typ`
  files.
- Nothing else is readable. Paths that leave the template folder fail to compile.
- Lowercase `.ttf` and `.otf` files anywhere in a template folder are fonts for that template;
  those in `_shared/` are for all. System fonts are never loaded. An unknown font produces a
  warning and falls back, so read the warnings.

## Packages

```typst
#import "@preview/cetz:0.4.2": canvas
```

Only literal, fully versioned `@preview` imports work. `check`, `serve`, and `render` download
missing packages into `<project>/.typrest/packages`, so the first run needs network access.
Requests never use the network. Add `.typrest/` to `.gitignore`.
