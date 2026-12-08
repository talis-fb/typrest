# Plan: AI Agent Context for Typrest Users

- **Status:** Draft
- **Owner:** Talison Fabio

## Objective

People who build Typrest projects with an AI coding agent (Claude Code, Codex, Cursor, Copilot,
Gemini CLI) should get correct templates, schemas, and client code on the first try. Today an agent
has never seen Typrest: it guesses at the project layout, writes JSON Schema instead of the
Typrest schema dialect, reads request data the wrong way in Typst, and does not know that
`typrest check` is its feedback loop.

This plan compares the ways to give agents that context and proposes an order. It is about the
agent context for Typrest *users*. The repository's own [`AGENTS.md`](../../AGENTS.md) is for
contributors and stays as it is.

## Current behavior

- [`typrest init`](../specs/cli.md) creates `typrest.toml` and a `hello-world` template only
  (`REQ-CLI-021`). Nothing in a new project tells an agent what Typrest is.
- The user guide lives on the website (`website/src/content/docs/docs/`, about 8,000 words, roughly
  11,000 tokens). No machine-oriented version is published.
- Docker is the main install path ([public release plan](public-release.md)), so in many projects
  the agent has no `typrest` binary on `PATH` and must call it through `docker run`.

### What an agent needs to know

Whichever channel is chosen, the content is the same short list. It is derived from the
specifications, not a new source of truth:

1. Project layout: `typrest.toml`, `templates_root`, folder-derived template IDs, `main.typ`,
   `_shared/`, assets and fonts ([templates](../specs/templates.md)).
2. Reading data in Typst: `#let data = json(bytes(sys.inputs.data))`, and that defaults from the
   schema are already applied.
3. The schema dialect in `schema.yml`: `schemaVersion: v1`, `request.body`, the supported keywords,
   and that it is *not* JSON Schema ([schema v1](../specs/schema-v1.md)).
4. Packages: only literal, fully versioned `@preview` imports.
5. The feedback loop: `typrest check` for every template, `typrest render` for one template with a
   payload (both take `--log-format json` for machine-readable diagnostics), `typrest serve --watch`,
   and the render route with an example `curl`.
6. HTTP integration: routes, the error envelope, status codes, and `Retry-After` on `503`
   ([HTTP API](../specs/http-api.md)).
7. What Typrest does not do (no auth, no store mode), so the agent does not invent it.

## Options

| Option | How it reaches the agent | Agents covered | Version match | Discovery | Cost to build and maintain |
|---|---|---|---|---|---|
| A. Agent Skill | `SKILL.md` plus reference files, loaded on demand when the task mentions Typrest | Claude Code, Codex, Cursor, Copilot, Gemini CLI, others that read the Agent Skills format | Follows the repository, not the installed binary | User installs it once per machine or project | Low: Markdown in the repository |
| B. `typrest init` writes `AGENTS.md` | Always in context in the project root; `CLAUDE.md` imports it with `@AGENTS.md` | Every agent that reads `AGENTS.md` or `CLAUDE.md` | Exact: embedded in the binary that created the project | Automatic for new projects | Low, but changes `REQ-CLI-021` and `REQ-CLI-024` |
| C. `llms.txt` on the website | Agent or user fetches `/llms.txt` or `/llms-full.txt` | Any agent with web access | Follows the deployed site | User must point the agent at the URL | Low: generated during the Astro build |
| D. MCP server | Tools such as `check`, `render`, `list_templates`, and docs as resources | MCP clients, including chat apps without a shell | Exact, if built into the binary | User configures the server | High: a new long-running interface, a new public contract, and an ADR |

### Trade-offs

**A. Agent Skill.** Agent Skills are the one format most coding agents now read, and skills load
progressively: only the name and description sit in context until the task needs Typrest, then the
agent reads `SKILL.md` and, when needed, the reference files. That keeps a detailed guide cheap.
The repository can also be a Claude Code plugin marketplace, so installation is
`/plugin marketplace add talis-fb/typrest` followed by `/plugin install typrest@typrest`; other
agents install by copying the folder or with a skills installer. The weakness is drift: the skill
follows `main`, while the user may run an older binary. The skill should state the Typrest
version it describes and tell the agent to run `typrest --version`.

**B. `AGENTS.md` from `typrest init`.** This needs no installation and always matches the
binary, which makes it the most reliable channel. It reaches only projects created after the
change, and it spends context on every turn, so it must stay short (around 100 lines) and point to
the skill or the website for depth. It writes files the user did not ask for, so `init` must not
overwrite an existing `AGENTS.md` or `CLAUDE.md`. Existing projects need a way to get the file:
either documentation that says "copy this file", or a new command, which changes `REQ-CLI-001`.

**C. `llms.txt`.** Cheap and vendor-neutral, and `llms-full.txt` fits in one context window.
Agents rarely discover it on their own, so it helps mostly when the user says "read
typrest.talison.dev/llms-full.txt". The site is `noindex` until launch, which does not block
direct fetches.

**D. MCP server.** Useful only where the agent has no shell, because coding agents already run
`typrest check` and `curl`. It adds a process, a protocol, and a contract to maintain, and it is
outside the [product vision](../product/vision.md). Not recommended now.

Agents verify their work by rendering. The one-shot
`typrest render <template> --payload-file <file> --output <pdf>`
([CLI specification](../specs/cli.md#typrest-render)) is their feedback loop that includes a
payload, with no running server, so the agent context must teach it.

## Intended change

Recommended order, each step shippable on its own:

1. **One canonical content source**: a skill folder, `skills/typrest/`, with a short `SKILL.md`
   (workflow and rules) and `references/` files for templates, schema, HTTP, and CLI. These files
   summarize and link to the website guide; they do not copy the specifications.
2. **Skill distribution**: `.claude-plugin/marketplace.json` and a plugin manifest at the
   repository root, and an "Use with AI agents" page in the user guide with install commands for
   each agent.
3. **`typrest init` writes `AGENTS.md` and `CLAUDE.md`**: a short, version-matched `AGENTS.md`
   embedded with `include_str!`, and a one-line `CLAUDE.md` containing `@AGENTS.md`. Skip either
   file if it already exists.
4. **`llms.txt` and `llms-full.txt`**: generated from the user guide during the website build.

MCP is not part of this plan.

## Out of scope

- An MCP server.
- Changes to the contributor `AGENTS.md`.
- A Typst language tutorial; the skill links to the Typst documentation instead.

## Steps

1. Write `skills/typrest/SKILL.md` and its references. Check: in a fresh directory, an agent with
   only the skill creates a template with a schema from a one-sentence request, and
   `typrest check` passes without manual fixes. Repeat with three of the existing
   [examples](../../examples/README.md) as targets.
2. Add the plugin marketplace manifest and the user guide page. Check: installing the plugin from a
   local path in Claude Code makes the skill appear; `npm run check` and `npm run build` pass in
   `website/`.
3. Extend `typrest init`. Check: CLI tests for the new files and for the skip-if-exists rule;
   `REQ-CLI-021` and `REQ-CLI-024` updated; the CLI user guide page updated.
4. Generate `llms.txt` and `llms-full.txt`. Check: both files exist in `website/dist` and contain
   every user guide page.

## Open questions

- Which channels to ship, and in which order? This plan recommends A, then B, then C.
- Should `init` write `AGENTS.md` by default, or only behind a flag such as `--agents`?
- Should existing projects get `AGENTS.md` through a new command, which changes `REQ-CLI-001`, or
  only through documentation?
- How to keep `AGENTS.md` (embedded in the binary) and the skill from drifting: generate one from
  the other, or test that both mention the same key facts?
- Should `.claude/` or `.agents/` skill folders also be written by `init`, so the skill is
  project-local without installation?

## Documents to update on completion

- [CLI specification](../specs/cli.md) and the CLI user guide page, if `init` changes.
- A new user guide page under `website/src/content/docs/docs/` and the sidebar in
  `website/astro.config.mjs`.
- [`docs/development/website.md`](../development/website.md), if `llms.txt` generation lands.
- [`ROADMAP.md`](../../ROADMAP.md).
- [`docs/README.md`](../README.md) index, if a new canonical document appears.
