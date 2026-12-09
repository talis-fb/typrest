# Running through Docker

Use this when `typrest` is not on `PATH`. The image is `ghcr.io/talis-fb/typrest:<major.minor>`.
Take the version from the image named in the project's `AGENTS.md`, or from
`typrest --version` where a binary exists. Without either, use the version this skill describes
(see `SKILL.md`).

Run from the project root (the folder with `typrest.toml`):

```bash
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/project" \
  ghcr.io/talis-fb/typrest:<major.minor> typrest check
```

Every command works the same way; replace `typrest check`. `--user` makes written files belong to
you.

- The command after the image starts with `typrest`.
- Payload and output paths must be inside the mounted folder. A host path such as `/tmp/a.pdf`
  does not reach the host.
- Add `-i` to read a payload from stdin (`--payload-file -`).
- For `serve`, publish the port **and** pass `--hostname 0.0.0.0`:

  ```bash
  docker run --rm -p 127.0.0.1:8080:8080 \
    --user "$(id -u):$(id -g)" -v "$PWD:/project" \
    ghcr.io/talis-fb/typrest:<major.minor> typrest serve --hostname 0.0.0.0 --watch
  ```

  The image's default command sets that hostname, but a command given to `docker run` replaces it.
  A plain `typrest serve` listens on the container's loopback, and `curl` from the host fails.

## Templates in your own image

```dockerfile
FROM ghcr.io/talis-fb/typrest:<major.minor>
WORKDIR /documents
COPY --chown=typrest:typrest . .
RUN typrest check
CMD ["typrest", "serve", "--hostname", "0.0.0.0"]
```
