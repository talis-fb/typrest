# HTTP integration

## Routes

| Route | Purpose |
|---|---|
| `POST /<template_id>` | Render with the JSON body as payload |
| `GET /<template_id>` | Render with `{}` |
| `GET /_healthz` | `200 {"status":"ok"}`, also while busy |
| `GET /_api/templates` | List templates. Internal and unversioned: do not build on it |

Paths whose first segment starts with `_` are reserved. There is no `/render/` prefix.

`POST` needs `Content-Type: application/json`. Success is `200` with
`Content-Type: application/pdf` and the PDF bytes: read the response as bytes, not text.

## Errors

Every error is JSON with `error` (a stable code to test) and `message`.

| Status | `error` | Extra |
|---|---|---|
| `400` | `invalid_template_id`, `invalid_json` | |
| `404` | `template_not_found` | |
| `413` | `payload_too_large` | Limit: `max_body_bytes`, 2 MiB by default |
| `422` | `schema_validation_failed` | `violations`: `[{"field":"$.name","issue":"…"}]` |
| `500` | `compilation_failed` | `diagnostics`, sometimes `line`, `hints`, `trace` |
| `500` | `render_execution_failed` | |
| `503` | `render_capacity_exceeded` | Header `Retry-After: 1` |

Retry only `503`, after the `Retry-After` delay, a few times at most.

## Client

Plain HTTP; there is no SDK.

```js
async function renderPdf(url, payload, attempts = 3) {
  for (let attempt = 1; ; attempt++) {
    const response = await fetch(url, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
      signal: AbortSignal.timeout(30_000),
    });
    if (response.ok) return Buffer.from(await response.arrayBuffer());
    if (response.status !== 503 || attempt === attempts) {
      const problem = await response.json();
      throw new Error(`${response.status} ${problem.error}: ${problem.message}`);
    }
    const seconds = Number(response.headers.get('Retry-After') ?? 1);
    await new Promise((resolve) => setTimeout(resolve, seconds * 1000));
  }
}
```

## Deployment

Typrest has **no authentication**. Keep it on loopback or a private network, and set
`web_ui = false` on shared servers. Templates load once at startup, so restart to deploy changes.
