# Plan: AI Agent Context for Typrest Users

- **Status:** In progress. Steps 1 to 3 are implemented; their remaining checks are in
  [`ROADMAP.md`](../../ROADMAP.md). Step 4 waits for `SITE_INDEXABLE`.
- **Owner:** Talison Fabio

## Objective

People who build Typrest projects with an AI coding agent should get correct templates, schemas, and
client code on the first try. The supported agents are Claude Code, Codex, and OpenCode. Other
agents that read the Agent Skills format may work, but they are not tested.

Today an agent has never seen Typrest. It guesses the project layout, writes JSON Schema instead of
the Typrest schema dialect, reads request data the wrong way in Typst, and does not know that
`typrest check` and `typrest render` are its feedback loop.

This plan compares the ways to give agents that context and sets an order. It covers agent context
for Typrest *users*. The repository's own [`AGENTS.md`](../../AGENTS.md) is for contributors and is
not part of it.

## Current behavior

- [`typrest init`](../specs/cli.md#typrest-init) creates `typrest.toml` and a `hello-world`
  template only (`REQ-CLI-021`) and takes no options. Nothing in a new project tells an agent what
  Typrest is.
- The user guide lives on the website (`website/src/content/docs/docs/`, about 8,200 words, roughly
  11,000 tokens). No machine-oriented version is published.
- Docker is the main install path ([public release plan](public-release.md)), so in many projects
  the agent has no `typrest` binary on `PATH` and must call it through `docker run`.
- The website is public but not indexable: `SITE_INDEXABLE` is `false` in
  [`website/src/config.ts`](../../website/src/config.ts), so `robots.txt` is `Disallow: /`. Agent
  fetchers that honor `robots.txt` refuse every page, including a future `/llms.txt`.

### Dependencies

- `typrest render` ([`REQ-CLI-060`](../specs/cli.md#typrest-render) onward) lands with the
  `feat/render-command` branch. The agent context teaches it, so that branch merges first.
- The repository is public, so the skill can be installed from GitHub now with
  `npx skills add talis-fb/typrest`. No release exists yet: until v0.1.0 ships there is no
  `ghcr.io/talis-fb/typrest:0.1` image, release binary, or tag to pin the skill to. Until then, test
  the Docker commands in the agent context against a local `docker build`.

### Where each agent looks

| Agent | Instructions file | Project skills folder |
|---|---|---|
| Claude Code | `CLAUDE.md`, which can import `AGENTS.md` with `@AGENTS.md` | `.claude/skills/` |
| Codex | `AGENTS.md`, read from the repository root down to the working directory | `.agents/skills/`, read from the working directory up to the repository root |
| OpenCode | `AGENTS.md`, which wins over `CLAUDE.md` in the same directory | `.opencode/skills/`, `.claude/skills/`, and `.agents/skills/`, searched upward from the working directory; with duplicate names the `.agents/skills/` copy wins over `.claude/skills/` |

### What an agent needs to know

Every channel carries the same list, derived from the specifications rather than becoming a new
source of truth:

1. Project layout: `typrest.toml`, `templates_root`, folder-derived template IDs, `main.typ`,
   `_shared/`, assets, and fonts ([templates](../specs/templates.md)). Directories starting with `_`
   are skipped and reserved (`REQ-TPL-003`, `REQ-TPL-012`). `.typrest/` is generated and is not
   committed (`REQ-TPL-064`).
2. Reading data in Typst: `#let data = json(bytes(sys.inputs.data))` (`REQ-TPL-050`). Schema defaults
   are already applied (`REQ-SCH-080`).
3. The schema dialect in `schema.yml`: `schemaVersion: v1`, `request.body`, the supported keywords,
   and that it is *not* JSON Schema ([schema v1](../specs/schema-v1.md)). The file name is
   `schema.yml`, never `schema.yaml` (`REQ-TPL-031`).
4. Traps that break a template:
   - Typrest loads no system fonts (`REQ-TPL-041`). Bundle `.ttf` or `.otf` files in the template.
   - Template sources are self-contained: nothing outside the template directory and `_shared/`
     can be read (`REQ-TPL-024`).
   - Packages are literal, fully versioned `@preview` imports only (`REQ-TPL-060`, `REQ-TPL-061`).
5. The feedback loop, with no running server:
   - `typrest check` warm-compiles every template and is the gate before `serve` (`REQ-CLI-030`).
   - `typrest render <template> --payload-file <file> --output <pdf>` renders one template with a
     payload ([CLI specification](../specs/cli.md#typrest-render)). It does not warm-compile
     (`REQ-CLI-067`), so it does not replace `check`.
   - With the global `--log-format json`, a failed render ends with one `render.failed` event whose
     `error_kind` names the failure (`REQ-CLI-071`).
   - `typrest serve --watch`, then the render route with an example `curl`.
6. Running through Docker when `typrest` is not on `PATH`. Run from the project root:
   `docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/project" <image> typrest <command>`.
   - Add `-i` when using `--payload-file -`.
   - Payload and output paths must be inside the mount.
   - For `serve`, add `-p 127.0.0.1:8080:8080` and pass `--hostname 0.0.0.0`. The image's default
     command sets that hostname, but a command given to `docker run` replaces it, so a plain
     `typrest serve --watch` listens on the container's loopback and `curl` from the host fails.

   This matches the user guide's install page. Until v0.1.0 ships, no image exists to pull, so the
   Docker path works only with a local `docker build`.
7. HTTP integration ([HTTP API](../specs/http-api.md)):
   - the render route, `/_api/templates`, and `/_healthz` (`REQ-HTTP-001`);
   - the error envelope and status codes;
   - `Retry-After` on `503`.
8. What Typrest does not do (no authentication, no Store mode), so the agent does not invent it.

## Options

| Option | How it reaches the agent | Agents covered | Version match | Discovery | Cost to build and maintain |
|---|---|---|---|---|---|
| A. Agent Skill | `npx skills add talis-fb/typrest` installs `SKILL.md` plus reference files, loaded on demand when the task mentions Typrest | Claude Code, Codex, OpenCode, and the other agents the `skills` CLI supports | Follows the repository, or a pinned release tag | One command per machine (`-g`) or per project | Low: Markdown in the repository and one manifest |
| B. `typrest init --agents` | Writes `AGENTS.md` and `CLAUDE.md` (always in context) and the skill in `.agents/skills/typrest/` and `.claude/skills/typrest/` | Claude Code, Codex, OpenCode | Exact: all files are embedded in the binary that created the project | User passes `--agents` to `init` | Low: a flag, embedded files, and new CLI requirements |
| C. `llms.txt` on the website | Agent or user fetches `/llms.txt` or `/llms-full.txt` | Any agent with web access | Follows the deployed site | User must point the agent at the URL | Low: generated during the Astro build |

### Trade-offs

**A. Agent Skill.** Agent Skills are the one format most coding agents now read, and they load
progressively. Only the name and description sit in context until the task needs Typrest. Then the
agent reads `SKILL.md` and, when needed, the reference files. That keeps a detailed guide cheap.

The [`skills` CLI](https://github.com/vercel-labs/skills) installs the skill for every supported
agent with one command:

- `npx skills add talis-fb/typrest` installs into the current project; `-g` installs for the user.
- `-a claude-code -a codex -a opencode` picks the agents without the interactive prompt.
- In a project, the Claude Code copy lands in `.claude/skills/typrest/`; Codex and OpenCode share
  `.agents/skills/typrest/`. With `-g` they do not share: Codex uses `~/.agents/skills/` and
  OpenCode `~/.config/opencode/skills/`.
- By default the CLI symlinks each agent folder to one canonical copy. The guide page keeps the
  short command, without `-a` or `--copy`; `init --agents` is the channel that writes copies.
- The CLI searches standard folders such as `skills/` and `.agents/skills/`. The skill lives in
  `crates/typrest/agents/skills/`, so a root `skills.sh.json` adds that folder to its `paths`.

The weakness is drift: the skill follows the repository, while the user may run an older binary.
The skill describes released behavior, not unreleased work on `main`. Before v0.1.0, that means what
v0.1.0 will contain, `render` included. Once releases exist, the guide page recommends
`npx skills add talis-fb/typrest@v<version>`, pinned to the installed binary's version. `@` after
the repository can also name a skill, so before v0.1.0 check that the CLI reads `@v<version>` as a
tag; if it does not, the page adds `--skill typrest` back.
The skill also states the Typrest version it describes and tells the agent to run
`typrest --version`, and `typrest <command> --help` when unsure.

**B. `typrest init --agents`.** This needs no separate installation, and every file matches the
binary exactly, which makes it the most reliable channel. The Docker image tag in `AGENTS.md` comes
from the binary's version, filled in when the file is written.

- **Opt-in.** Nothing is written without `--agents`, so `init` adds no files the user did not ask
  for. The cost is that users must know about the flag, so the quick-start and CLI guide pages
  mention it.
- **One flag, three agents.** `--agents` always writes all four items, following
  [where each agent looks](#where-each-agent-looks):
  - `AGENTS.md`, read by Codex and OpenCode;
  - `CLAUDE.md`, holding only `@AGENTS.md`, for Claude Code. Claude Code reads `AGENTS.md` on
    its own only when no `CLAUDE.md` exists in the folder or above it, which is common in nested
    projects, so the import is still needed;
  - `.agents/skills/typrest/`, read by Codex and OpenCode;
  - `.claude/skills/typrest/`, read by Claude Code.
- **Two copies of the skill.** The skill folders are copies, not symlinks, because symlinks are
  unreliable on Windows and in Git. Both come from the same embedded files. OpenCode sees both and
  loads the `.agents/skills/` copy, which is identical. It reads `AGENTS.md` instead of `CLAUDE.md`,
  so nothing loads twice.
- **AGENTS.md stays short.** It spends context on every turn, so it is around 100 lines and points
  to the skill for depth.
- **Nested projects.** When a project is created inside an application repository
  (`typrest init pdf`), every file is scoped to that folder, so it says "this directory is a
  Typrest project". An agent started at the application root may not find `pdf/AGENTS.md` or
  `pdf/.agents/` until it works inside `pdf/`: Codex reads `AGENTS.md` only down to the working
  directory and skills only upward from it, and OpenCode also searches upward. Claude Code is less
  affected: it loads a subfolder's `CLAUDE.md` and `.claude/skills/` once it reads or edits a file
  there. A user-wide install with `npx skills add -g` (option A) covers the remaining cases.
- **Exact only at creation.** After the user upgrades the binary, the committed files go stale, and
  `init` cannot be run again in the project (`REQ-CLI-024`). See the open questions.

**C. `llms.txt`.** Cheap and vendor-neutral, and `llms-full.txt` fits in one context window.

- **Discovery.** Agents rarely find it on their own, so it helps mostly when the user says "read
  typrest.talison.dev/llms-full.txt".
- **Must be built from rendered pages.** The guide pages are MDX: they use `<Code>` components with
  values such as `${DOCKER_IMAGE}` from `website/src/config.ts`, which raw concatenation would leave
  unresolved. The files must therefore come from the rendered pages, for example through the
  `starlight-llms-txt` package.
- **Blocked until indexing is on.** C is useful only once `SITE_INDEXABLE` is `true`, because
  `robots.txt` blocks fetchers until then.

## Intended change

Ship in this order. Each step can ship on its own:

1. **One canonical content source, inside the crate.** `init --agents` embeds the skill, so its
   files live under `crates/typrest/`. An `include_str!` from outside the crate would block
   publishing to crates.io, which is the same problem `webui/dist` has today. The folder is
   `crates/typrest/agents/`, embedded with `rust-embed` (already a dependency, see
   [`webui.rs`](../../crates/typrest/src/http/handlers/webui.rs)) so a new reference file needs no
   code change. It holds:
   - `AGENTS.md.tmpl`, the short project file, written as `AGENTS.md` by `init`. A file named
     `AGENTS.md` inside the repository would be loaded as live instructions by Codex and OpenCode
     when a contributor works in that folder;
   - `skills/typrest/SKILL.md`, with the workflow and rules;
   - `skills/typrest/references/`, with files for templates, schema, HTTP, CLI, and Docker.

   Rules for the content:
   - **Self-sufficient.** These files summarize the website guide; they do not copy the
     specifications. Links to the website are for humans: while `robots.txt` blocks fetchers,
     an agent cannot follow them, so the skill must not depend on them.
   - **Discoverable.** Only the `description` sits in context until the skill loads, so it names
     the triggers: Typrest, `typrest.toml`, `schema.yml`, and Typst templates rendered to PDF over
     HTTP. `SKILL.md` stays short (under about 500 lines) and points to the references.
   - **Image tag.** `npx skills` ships the skill unchanged and `init` copies it byte for byte, so
     the skill cannot hold a filled-in tag. It writes `ghcr.io/talis-fb/typrest:<major.minor>`
     and tells the agent to take the version from `typrest --version` or the project's
     `AGENTS.md`. Only `AGENTS.md.tmpl` has a placeholder that `init` fills in.
2. **Skill distribution with `npx skills`.** A root `skills.sh.json` lists
   `./crates/typrest/agents/skills` in `paths`, so `npx skills add talis-fb/typrest` and `init`
   ship the same copy. A new "Use with AI agents" user guide page gives the install command, with a
   note for each of Claude Code, Codex, and OpenCode.
3. **`typrest init [path] --agents`.** It writes `AGENTS.md`, `CLAUDE.md`, `.agents/skills/typrest/`,
   and `.claude/skills/typrest/` into the new project. It skips each one on its own, with an `INFO`
   event, when it already exists; a skip never fails `init`. The event says what to add by hand,
   for example `@AGENTS.md` in an existing `CLAUDE.md`, because otherwise Claude Code never sees
   the new `AGENTS.md`. Any other I/O error fails `init`. `init` cannot run again once
   `typrest.toml` exists, so it inspects the four items before writing anything: an error found
   then leaves the target unchanged. A write that fails after the project exists says so, and a
   partly written skill folder is removed, since a later install would keep it. Without the flag,
   `init` is unchanged.
4. **`llms.txt` and `llms-full.txt`.** Generated from the rendered user guide during the website
   build, once `SITE_INDEXABLE` is `true`.

The agent context must not drift from the product:
- `AGENTS.md.tmpl` and the skill are kept consistent by manual review: a change to either one
  reviews the other. Keeping them in the same folder makes this easy.
- A change to a specification or user guide page that the skill summarizes also updates
  `crates/typrest/agents/`. The contributor `AGENTS.md` states this rule.
- A test catches the drift review misses: the skill's example `schema.yml` and `main.typ` live as
  a small project under `references/`, and CI runs `typrest check` on it.

## Out of scope

- Getting the agent files into existing projects. `init` already refuses a folder that holds
  `typrest.toml` (`REQ-CLI-024`).
- Agent files from `init --agents` for agents other than Claude Code, Codex, and OpenCode. Other
  agents install the skill with `npx skills add`.
- Changes to the contributor `AGENTS.md`, beyond listing the new agent-context folder.
- A Typst language tutorial. The skill links to the Typst documentation instead.

## Steps

1. Write `crates/typrest/agents/` with `AGENTS.md.tmpl`, `SKILL.md`, the references, and the
   example project with its CI `check`. Check with a fixed set of three prompts stored in
   [`scripts/agent-evals/`](../../scripts/agent-evals/README.md) and run by hand, one aimed at each of these [examples](../../examples/README.md): `minimal`, `invoice`,
   and `packages`. Each prompt describes the document and includes the example's payload, so the
   agent's schema must accept it. For each prompt, an agent with only the skill works in a fresh
   directory. A run passes, without manual fixes, when:
   - `typrest check` exits `0`;
   - `typrest render` with the example's payload exits `0`, and the PDF text (from `pdftotext`)
     contains chosen payload values;
   - `render` with a payload that breaks the schema exits `1` with `error_kind`
     `schema_validation_failed` (`REQ-CLI-071`).

   Run the prompts once without the skill as a baseline.
2. Add `skills.sh.json` and the user guide page. Check:
   - `npx skills add talis-fb/typrest -l` lists exactly one skill, `typrest`;
   - an install with `-a claude-code -a codex -a opencode` fills `.claude/skills/typrest/` and
     `.agents/skills/typrest/`, and each of the three agents lists the skill;
   - `npm run check` and `npm run build` pass in `website/`.
3. Add `init --agents`. Check with CLI tests:
   - the flag writes `AGENTS.md`, `CLAUDE.md`, and both skill folders, and the two skill copies are
     byte-identical;
   - plain `init` writes none of them;
   - each existing item is kept on its own while the others are written, and the skip event names
     what to add by hand;
   - the written `AGENTS.md` contains the binary's image tag and no unfilled placeholder.

   Update the CLI specification: the command summary, plus new requirements `REQ-CLI-025` (the flag
   writes all four items), `REQ-CLI-026` (skip each if it exists, never fail), and `REQ-CLI-027`
   (inspect before writing, and report a failure after the project exists). `REQ-CLI-001`,
   `REQ-CLI-021`, and `REQ-CLI-024` do not change. Check that Claude Code, Codex, and OpenCode each
   load the instructions and the skill in a project created by `init`, and record which files each
   agent reads on the guide page.
4. Generate `llms.txt` and `llms-full.txt`. Check:
   - both files exist in `website/dist` and cover every user guide page;
   - a Docker command in `llms-full.txt` shows the real image tag.

## Open questions

- Which of the three agents run the step 1 prompts, and whether they later become a repeatable
  eval in CI. For now they live in `scripts/agent-evals/` and run by hand.
- How a project created with `init --agents` gets updated agent files after a binary upgrade:
  `npx skills update`, a later `typrest` command, or documented manual steps.

## Documents to update on completion

- [CLI specification](../specs/cli.md), the CLI and quick-start user guide pages, and
  [`CHANGELOG.md`](../../CHANGELOG.md), for `init --agents`.
- A new user guide page under `website/src/content/docs/docs/` and the sidebar in
  `website/astro.config.mjs`.
- [`docs/development/website.md`](../development/website.md), if `llms.txt` generation lands.
- The contributor [`AGENTS.md`](../../AGENTS.md) folder list, a note there that `AGENTS.md.tmpl`
  and the skill in `crates/typrest/agents/` are reviewed together, and a "Documentation Updates"
  rule that a change to a specification or user guide page the skill summarizes updates the skill.
- [`ROADMAP.md`](../../ROADMAP.md).
- [`docs/README.md`](../README.md) index, if a new canonical document appears.
- `README.md` install instructions only with the maintainer's approval.
