# Agent context prompts

Three prompts that measure whether the `typrest` skill in `crates/typrest/agents/skills/typrest/`
gets an agent to a working project. Run them by hand after a substantial change to the skill. They
are not part of CI, and they are not shipped to users.

| Prompt | Modeled on |
|---|---|
| `minimal.md` | `examples/minimal` |
| `invoice.md` | `examples/invoice` |
| `packages.md` | `examples/packages` (needs network for the package download) |

## Run one

From the repository root, with `typrest` built from the same checkout on `PATH`:

```bash
prompt=minimal
run=$(mktemp -d)                      # outside the repository, so no contributor files apply
mkdir -p "$run/.claude/skills" "$run/.agents/skills"
cp -r crates/typrest/agents/skills/typrest "$run/.claude/skills/"
cp -r crates/typrest/agents/skills/typrest "$run/.agents/skills/"
```

Start the agent in `$run`, give it the text of `scripts/agent-evals/$prompt.md`, and let it
finish without helping. Then:

```bash
scripts/agent-evals/check.sh "$prompt" "$run"
```

For the baseline, repeat with an empty directory and no skill. Disable user-wide Typrest skills for
both runs.

## Pass criteria

`check.sh` passes a run when `typrest check` exits `0`, `render` with the example payload exits `0`
and the PDF text holds the expected values, and `render` with a schema-breaking payload exits `1`
with `error_kind` `schema_validation_failed`.
