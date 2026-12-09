# Plan: One-Line Install Script

- **Status:** In progress: steps 1 to 6 are implemented. Step 1 still needs an `-rc` tag to show
  the new assets, and step 7 waits for the `v0.1.0` release
- **Owner:** Talison Fabio

## Objective

Let a curious Linux or WSL user install Typrest with one command they can copy from the website or
an announcement post:

```bash
curl -fsSL https://typrest.talison.dev/install.sh | sh
```

The static binary already exists. Only the last step changes: a short `sh` script that downloads it,
checks it, and installs it replaces the five manual commands. Linux x86_64 stays the only binary
target.

This reverses the "Install script: Not planned" row in the
[public release plan](public-release.md#intended-change). The five-command manual install stays
documented for people who prefer not to pipe a script into `sh`.

## Current behavior

- [`release.yml`](../../.github/workflows/release.yml) builds a static
  `x86_64-unknown-linux-musl` binary and uploads `typrest-<tag>-x86_64-linux.tar.gz` and its
  `.sha256` to the GitHub release; see the [releasing guide](../development/releasing.md#artifacts).
- The asset name contains the tag, so a stable "latest" download URL doesn't exist. GitHub's
  `releases/latest` also skips prereleases, and the only release so far is `v0.1.0-rc.1`.
- The install page (`website/src/content/docs/docs/start-here/install.mdx`) and the landing page's
  first step (`website/src/pages/index.astro`) show the manual commands, built from
  `RELEASE_ARCHIVE` and `releaseAsset` in `website/src/config.ts`.
- The site is static, on Cloudflare Workers, and deployed by hand; files in `website/public/` are
  served as is. See [Deployment](../development/website.md#deployment).

## Intended change

### The script

One file, `website/public/install.sh`, served at `https://typrest.talison.dev/install.sh`. It is the
only copy. The script:

- Is POSIX `sh` (it runs with dash and BusyBox `ash`), uses `set -eu`, and keeps all its logic in a
  function called on the last line, so a partly downloaded script runs nothing.
- Requires Linux and `x86_64`/`amd64`. Any other system or architecture exits with a clear message
  that points to the Docker and Cargo options on the install page.
- Downloads with `curl` (HTTPS only), or `wget` when `curl` is missing. It also needs `tar`, `gzip`,
  and `sha256sum` (or `shasum -a 256`), and names any that are missing.
- Without `TYPREST_VERSION`, downloads
  `releases/latest/download/typrest-x86_64-linux.tar.gz` and its `.sha256`. With
  `TYPREST_VERSION=0.1.0` (or `0.1.0-rc.1`), downloads the versioned asset from
  `releases/download/v<version>/`, so a pinned or prerelease version also works.
- Downloads into a `mktemp -d` folder that is removed on exit, compares the SHA-256 value itself (so
  it doesn't depend on the file name inside the `.sha256` file), and stops if they differ.
- Installs `typrest` with mode `755` into `TYPREST_INSTALL_DIR`, which defaults to `~/.local/bin`, or
  `/usr/local/bin` when run as root (for example in a container). It creates the folder if needed and
  overwrites an existing `typrest`, so running it again upgrades.
- Prints the installed `typrest --version`. If the folder isn't on `PATH`, it prints the line to add;
  it then links to the quick start.
- Never calls `sudo`, never edits shell profile files, and sends nothing besides the downloads.

### The release workflow

`release.yml` also uploads `typrest-x86_64-linux.tar.gz`, the same bytes as the versioned archive,
plus a `.sha256` for it. The versioned assets stay, so the manual commands and pinned installs keep
working. The unversioned name becomes a contract that `install.sh` relies on; the releasing guide
says so.

### The website

- `website/src/config.ts` gets `INSTALL_SCRIPT_URL` and `INSTALL_COMMAND` constants, so the
  command is written in one place.
- The install page opens with the one-line command for Linux and WSL, including how to pin a
  version and change the install folder. Next comes a "read it first" variant (download the script,
  read it, run `sh install.sh`), then the manual download as a "Manual download" tab, then Docker,
  Cargo, and source. A sentence notes that WSL users run the command inside WSL and that
  `localhost:8080` works from Windows.
- The landing page's "Install Typrest" step shows the one-line command.

## Out of scope

- macOS, Windows, and aarch64 binaries, which remain post-v0.1.0 work in the
  [public release plan](public-release.md#after-v010). The script's architecture check is where
  aarch64 would be added later.
- An uninstall command or `typrest self-update`. Uninstalling is `rm ~/.local/bin/typrest`;
  upgrading is running the script again.
- Homebrew, npm, crates.io, and distribution packages.
- Signing the binary or the script beyond the published SHA-256.

## Steps

1. Change `release.yml` to also build and upload the unversioned archive and its `.sha256`. Done
   when an `-rc` tag produces a release that has both the versioned and the unversioned assets.
2. Write `website/public/install.sh`. Done when `shellcheck --shell=sh` passes with no warnings.
3. Add a `shellcheck` step to the `website` job in [`ci.yml`](../../.github/workflows/ci.yml)
   (ShellCheck is preinstalled on `ubuntu-latest`). Done when CI runs it.
4. Add `scripts/check-install-script.sh`. It runs `install.sh` from the working tree with
   `TYPREST_VERSION` set to a published release, inside clean `debian:stable-slim` (with `curl`
   added) and `alpine` (BusyBox `wget` only) containers, as root and as a normal user, then runs
   `typrest --version`. It also checks that a tampered checksum stops the install. Done when it
   passes against the release candidate from step 1.
5. Update the website: the `config.ts` constants, the install page, and the landing page step.
   Done when `npm run check` and `npm run build` pass in `website/`.
6. Update the [releasing guide](../development/releasing.md): the extra assets in the artifacts
   table, `scripts/check-install-script.sh` in the candidate checks, and, after the final tag, the
   anonymous one-line install without `TYPREST_VERSION`.
7. Release `v0.1.0` and deploy the website as the public release plan describes. Done when
   `curl -fsSL https://typrest.talison.dev/install.sh | sh` installs `typrest 0.1.0` on a clean
   machine with no login.

Steps 1 to 6 can land before `v0.1.0`. Until a stable release has the unversioned asset, the
command without `TYPREST_VERSION` fails, so the website must not be deployed with the new install
page before the `v0.1.0` tag.

## Open questions

- Should "latest" come from the unversioned asset (this plan) or from following the
  `releases/latest` redirect to read the tag, which needs no workflow change but is harder with
  `wget` and depends on GitHub's redirect behavior? This plan prefers the asset.
- Should each release also attach `install.sh`, so
  `releases/latest/download/install.sh` works if the website is down? This plan says no, to keep
  one copy.
- `README.md` points to the install guide. Adding the one-line command there needs the maintainer's
  approval; propose the wording with step 5.

## Documents to update on completion

- [`docs/development/releasing.md`](../development/releasing.md) (step 6)
- [`docs/development/website.md`](../development/website.md): add `public/install.sh` to the file
  table and note that a change to it needs a site redeploy
- [`public-release.md`](public-release.md): the install script row in the channel table
- [`ROADMAP.md`](../../ROADMAP.md) and [`CHANGELOG.md`](../../CHANGELOG.md) under `Unreleased`
- `crates/typrest/agents/`: checked, and neither the skill nor `AGENTS.md.tmpl` mentions installing,
  so no change is expected
- This file: delete it when the work lands, and update the [plans index](README.md)
