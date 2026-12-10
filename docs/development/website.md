# Website development guide

- **Status:** Current
- **Scope:** The public site in `website/`: landing pages, the examples gallery, and the docs at
  `/docs`, served at `https://typrest.talison.dev`. The brand rules it follows are in
  [`brand/README.md`](../../brand/README.md).

## Overview

`website/` is a static [Astro](https://astro.build/) project. The landing pages (`/`,
`/examples/`, and the 404 page) are adapted from the AstroWind template and live in
`website/src/pages/`. [Starlight](https://starlight.astro.build/) serves everything under `/docs`
from `website/src/content/docs/docs/`. Both use daisyUI 5 with the brand kit's `light` and `dark`
themes.

| Path | Holds |
|---|---|
| `website/src/config.ts` | Site URL, repository URL, the release that install commands point at, analytics token, and the `SITE_INDEXABLE` flag |
| `website/astro.config.mjs` | Astro and Starlight configuration, head tags, and the docs sidebar |
| `website/src/pages/` | Landing pages; `robots.txt` is generated from `SITE_INDEXABLE` |
| `website/src/content/docs/docs/` | The docs pages, hand-written as `.mdx`; their folders make the sidebar |
| `website/src/lib/examples.ts` | Builds the examples gallery from `examples/README.md` |
| `website/scripts/` | `sync-brand.mjs` and `capture-webui.mjs` |
| `website/public/install.sh` | The one-line install script, served at `/install.sh`; the only copy |
| `website/public/examples/` | Rendered example PDFs, committed |
| `website/src/assets/` | Example previews, their `manifest.json`, and the Web UI screenshot, committed |

Parts of the layouts, widgets, and `landing.css` are adapted from AstroWind; its MIT license is in
`website/ASTROWIND-LICENSE`.

## Running the site

The site needs Node.js 22.23.4 or newer and no Rust toolchain.

```bash
cd website
npm ci
npm run dev       # http://localhost:4321
npm run check     # astro check
npm run build     # dist/, with link validation and the search index
npm run preview   # serves dist/
```

`dev`, `check`, and `build` first run `npm run sync`, which runs the brand sync below. The build
fails when a link in a docs page is broken (`starlight-links-validator`). The validator does not
see the landing pages, so check links to `/docs/...` in `website/src/pages/`,
`website/src/components/`, and `website/src/navigation.ts` by hand when a docs page moves.

Three build warnings are expected: astro-icon finds no local `src/icons/` folder (the site uses
Tabler icons only), Starlight's optional `i18n` collection is empty, and Vite reports chunks over
500 kB. Those chunks are Mermaid's, which only pages with a [diagram](#diagrams) load.

## Docs pages

The docs at `/docs` are a user guide, written by hand for people who use Typrest. They are not a
copy of `docs/`: the specifications, architecture documents, and ADRs in this repository stay the
contract for contributors and are not published.

The folders under `website/src/content/docs/docs/` are the docs tree. A page's URL follows its
path (`start-here/install.mdx` is `/docs/start-here/install/`, `using/templates.mdx` is
`/docs/using/templates/`), and each folder is a sidebar group. The `sidebar` in
`website/astro.config.mjs` lists the groups, their labels, and extra links; Starlight fills each
group from its folder, so adding a page to a folder is adding a file. A new folder needs its own
group there, and a page at the top level, such as `index.mdx`, appears only when listed there by
name.

Within a group, pages with `sidebar.order` in their frontmatter come first, lowest number first,
then the rest alphabetically by file name:

```yaml
---
title: Validate the data
sidebar:
  order: 2
---
```

The sidebar label of a page is its `title`, or `sidebar.label` when set. Moving a page changes its
URL: update links to it, and propose the matching `README.md` change to the maintainer (see the
[README policy](../README.md#readme-policy)).

Rules for these pages:

- Write for a user, in the second person, task first, with one runnable example per idea. Do not
  use `REQ-*` IDs or `MUST`/`SHOULD`.
- The pages restate behavior that the specifications define, so a change to observable behavior
  updates the matching page in the same change. A reference page may link to its specification on
  GitHub for the exact contract.
- Take install commands from the constants in `website/src/config.ts` (`TYPREST_VERSION`,
  `DOCKER_IMAGE`, `RELEASE_ARCHIVE`, `releaseAsset`, `INSTALL_SCRIPT_URL`, `INSTALL_COMMAND`), and
  bump `TYPREST_VERSION` at each release.
- Run every command and code sample before publishing it. A template sample must compile with the
  startup sample payload, so it needs a schema when it reads fields.
- `roadmap.mdx` summarizes [`ROADMAP.md`](../../ROADMAP.md); update it when scope changes.

### Diagrams

A `mermaid` code fence in a docs page renders as a diagram. `astro-mermaid` turns the fence into a
`<pre class="mermaid">` at build time, and Mermaid draws it in the browser; the library loads only
on pages that have a diagram.

````md
```mermaid
flowchart TB
  data["JSON data"] --> route["POST /invoice"] --> pdf["PDF"]
```
````

- Keep diagrams small. Prefer `flowchart TB` over `LR` when the chart is more than three boxes
  wide: Mermaid scales a diagram down to the content width, so a wide one has unreadable text on a
  phone.
- The text around a diagram must make sense on its own. `llms-full.txt`, and readers without
  JavaScript, see the diagram source, not the picture.
- Check a new diagram with `npm run dev` in the light and dark theme and at phone width.

Colors and fonts come from the Starlight tokens in `brand/starlight/typrest.css`.
`website/src/lib/mermaid.ts` holds the Mermaid configuration: Mermaid cannot compute shades from
`var()` colors, so the tokens are set in `themeCSS` instead of `themeVariables`, and they follow
`data-theme` without a separate dark theme. `global.css` replaces the integration's tinted box with
a plain frame.

## Brand sync

`website/scripts/sync-brand.mjs` copies the favicons, touch and manifest icons, and the social
card from `brand/` into `website/public/`. The copies are gitignored; `brand/` is the only source.
The logos and stylesheets are imported from `brand/` directly. `vite.server.fs.allow` includes
`../brand` so these imports work in `astro dev`.

## How the site applies the brand

The rules themselves are in [`brand/README.md`](../../brand/README.md). The site implements them
this way.

### Stylesheets

| File | Loaded by | Contents |
|---|---|---|
| `website/src/styles/fonts.css` | Every page, first | Fontsource Fraunces (the `opsz` entry, with optical size and weight axes), IBM Plex Sans 400, 400 italic, 500, 600, and IBM Plex Mono 400 |
| `website/src/styles/global.css` | Every page | Tailwind theme and utilities, `@astrojs/starlight-tailwind`, daisyUI, `brand/daisyui/typrest-themes.css`, the `dark` variant, and the Mermaid diagram frame |
| `website/src/styles/landing.css` | Landing pages | Tailwind Preflight, then `global.css`, then AstroWind's utilities and the `type-dot` utility |
| `brand/starlight/typrest.css` | Docs pages, last | Every Starlight color, the display font on headings, and the sidebar type-dot |

Starlight's `customCss` loads `fonts.css`, `global.css`, and `typrest.css` in that order.
`typrest.css` is unlayered, so its colors win over the layered `starlight-tailwind` defaults.

`global.css` follows the `@astrojs/starlight-tailwind` layout: it has no Preflight, which would
reset Starlight's lists and headings, and declares `@layer base, starlight, theme, components,
utilities`. It also excludes `src/content/` from Tailwind's class detection. Without that, words in
the docs such as "card" or "collapse" would generate daisyUI components that also match Starlight
markup. To check for leaks, build once with `global.css` removed from `customCss` and compare docs
pages: they should render identically.

AstroWind's `--aw-*` variables, set in `website/src/components/CustomStyles.astro`, point at
daisyUI tokens and the brand fonts. AstroWind's own `btn` utilities are removed, and the landing
pages use daisyUI buttons: `btn-primary` (ink) for the main action and `btn-outline` or
`btn-ghost` for others.

### Dark mode

Every page uses one mechanism: `data-theme="light"` or `"dark"` on `<html>`, which both daisyUI
and Starlight read. The choice is stored under Starlight's `localStorage` key, `starlight-theme`,
as `light`, `dark`, or an empty string for auto.

- On docs pages, Starlight's own theme provider and select handle it.
- On landing pages, `website/src/components/common/ThemeScript.astro` sets `data-theme` inline in
  `<head>` before first paint, falling back to `prefers-color-scheme`. The header toggle
  (`ToggleTheme.astro`) cycles auto, light, and dark, and writes the same key.

A choice made on `/` therefore carries over to `/docs` and back.

### Shared head tags

`website/src/lib/head.ts` lists the icon, manifest, `theme-color`, and social card tags. The
landing layout renders them, and Starlight receives the same list through its `head` option.
`website/src/components/Robots.astro` and `Analytics.astro` are rendered by both the landing
layout and the Starlight `Head` override (`website/src/components/starlight/Head.astro`).

## Example previews and the Web UI screenshot

The examples gallery reads its list and descriptions from the table in
[`examples/README.md`](../../examples/README.md), which stays the only index of examples. The
previews come from `scripts/render-website-examples.sh`, run by hand:

```bash
scripts/render-website-examples.sh
```

For each example project with a `templates/**/payload.json`, the script starts `typrest serve`,
waits on `/_healthz`, posts each payload, and writes the PDF to `website/public/examples/`, a
first-page PNG to `website/src/assets/examples/`, and `manifest.json`. When Chrome or Chromium is
installed, it also serves the invoice example and captures `website/src/assets/webui.png` with
`website/scripts/capture-webui.mjs`. It needs `curl`, `pdftoppm` and `pdfinfo` (poppler), `python3`,
and `node`, and builds `target/release/typrest` if missing. `packages` and `ticket` download Typst
packages on their first run; `clients` has no templates and is skipped.

The output is committed so site builds need no Rust toolchain. Previews can therefore drift from
the templates: rerun the script and commit the result when a template, payload, or the Web UI
changes. The script reuses an existing `target/release/typrest`, which embeds `webui/dist`, so
rebuild it first after a Web UI change.

## Deployment

The site is deployed to Cloudflare Workers static assets. `website/wrangler.jsonc` serves `dist/`
with the custom domain `typrest.talison.dev` and Astro's `404.html` for unknown paths.

Deployment is manual; no workflow deploys the site. Build and deploy from a clean checkout of
`main`:

```bash
cd website
npm ci
npm run build
npx wrangler deploy
```

`wrangler` asks to log in on first use. Without a login, it reads `CLOUDFLARE_API_TOKEN` and
`CLOUDFLARE_ACCOUNT_ID` from the environment; the token must be able to deploy Workers and manage
the `talison.dev` custom domain. `npx wrangler deploy --dry-run` checks the configuration without
deploying. Redeploy after a change to `website/`, `brand/`, or `examples/README.md`, because the
site reads all of them. A change to `website/public/install.sh` reaches users only through a
redeploy: run `scripts/check-install-script.sh` against a published release first.

The CI `website` job (`.github/workflows/ci.yml`) only validates the site: it runs `npm ci`,
`npm run check`, and `npm run build` on every pull request and push to `main`, and never deploys.
It also runs `shellcheck --shell=sh` on `public/install.sh`.
`.dockerignore` excludes `website/` and `brand/`, so the site never enters the container build
context.

## Search engines

`SITE_INDEXABLE` in `website/src/config.ts` is `false` until the repository is public. While it is
false, every page carries `<meta name="robots" content="noindex, nofollow">` and `robots.txt`
disallows everything. Set it to `true` and redeploy at launch; `robots.txt` then allows crawling
and points to the sitemap.

The same flag turns on `starlight-llms-txt`, which writes `/llms.txt` and `/llms-full.txt` from the
rendered docs pages for AI agents, and the link to them on the "Use with AI agents" page.

## Analytics

The site uses Cloudflare Web Analytics. `website/src/components/Analytics.astro` renders the
beacon only in production builds and only when `ANALYTICS_TOKEN` is set in
`website/src/config.ts`. The token is public by design. In the Cloudflare dashboard, the hostname
is set to manual snippet installation, so automatic injection does not count visits twice.

### Limitation: no click tracking

Cloudflare Web Analytics reports visits, page paths, referrers, and countries, but it does not
support custom events. Internal navigation appears only as page views, and clicks on outbound links
such as GitHub are invisible. Ad blockers also block the beacon, which undercounts a developer
audience; Cloudflare's edge request metrics are not blocked and serve as a rough cross-check.
Because analytics lives in one component, moving to a tool with events, such as Umami, changes
only `Analytics.astro` and `config.ts`.

## Why it is built this way

| Choice | Reason |
|---|---|
| Astro with AstroWind for the landing pages and Starlight for the docs | Ready-made sections, plus docs with search, with little custom CSS |
| daisyUI 5 with the brand themes on every page | The brand kit's themes target daisyUI, and the Web UI uses it too, so the site and the Web UI share one set of tokens |
| `brand/` at the repository root as the only copy of the brand kit | One source for the site, the Web UI, and Typst templates |
| One dark-mode mechanism (`data-theme` and the `starlight-theme` key) | The brand themes key on `data-theme`, and a choice made on `/` must carry over to `/docs` |
| Self-hosted fonts through Fontsource | Brand typefaces under the OFL, with no third-party font requests |
| Cloudflare Workers static assets | `talison.dev` DNS is already on Cloudflare, static requests are free, and Cloudflare recommends Workers over Pages for new projects. GitHub Pages on GitHub Free needs a public repository |
| Manual deploy with wrangler, CI validates only | The maintainer controls when the site changes, and no Cloudflare credentials live in GitHub |
| Cloudflare Web Analytics | Free and built into the host |
| `astro-mermaid` for diagrams, rendered in the browser | Diagrams stay text in the page. `rehype-mermaid` renders at build time but needs Playwright and Chromium in every build, including CI; a hand-drawn SVG is harder to change |
| Docs written by hand as a user guide | Specifications are requirement lists for contributors; users need task-oriented pages. The cost is a second text to keep in step with behavior |
| Pre-rendered example PDFs and a Web UI screenshot, no live demo | A static site has no server to render with, and the Web UI needs a running Typrest |

No ADR records these choices. A static site is portable, so it does not meet the costly-to-reverse
test in the [ADR policy](../adr/README.md), although issue #7 suggested one.
