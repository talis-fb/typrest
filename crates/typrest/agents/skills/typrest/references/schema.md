# `schema.yml`

This is Typrest's own format. It is **not** JSON Schema or OpenAPI.

```yaml
schemaVersion: v1            # required, exactly "v1"
request:                     # required
  body:                      # required, a field
    type: object
    properties:
      number:
        type: string
        required: true       # a boolean on the property itself
      status:
        type: string
        enum: [draft, sent]
        default: sent
      customer:
        type: object
        required: true
        properties:
          name:
            type: string
            required: true
      items:
        type: array
        required: true
        items:               # one field for every element
          type: object
          properties:
            name:
              type: string
              required: true
            quantity:
              type: number
              default: 1
```

## Keywords

Every field accepts only these. All are optional; `{}` accepts any value.

| Keyword | Meaning |
|---|---|
| `type` | One of `string`, `number`, `boolean`, `object`, `array`, `null`. One type only |
| `required` | `true` when the property must be present. Default `false` |
| `default` | Used when an optional property is missing. Must match `type` |
| `enum` | Allowed values, all of one type, matching `type` |
| `properties` | Only with `type: object` |
| `items` | Only with `type: array` |

**Not supported:** `integer`, union types, `required: [a, b]`, `$ref`, `additionalProperties`,
`format`, `pattern`, `minimum`, `maximum`, `minLength`, `maxItems`, `oneOf`, `nullable`,
`description`-driven behavior, and the like. Unknown keys are ignored **silently**, so a
constraint written with one of them is not enforced.

## Behavior

- The file is `schema.yml` (YAML). `schema.yaml` fails to load. The schema is optional; without it
  any JSON is accepted.
- `required` checks presence, not content: `""` passes. A required property stays required even
  with a default.
- A default never replaces a value that was sent, including `null`. An explicit `null` must still
  match `type`.
- Defaults apply at any depth, including inside array items.
- Properties you do not declare are passed to the template untouched.
- Validation covers the request body only.

## Violations

An invalid payload gets `422` over HTTP, or `error_kind` `schema_validation_failed` from
`typrest render`, with one entry per problem:

```json
{ "field": "$.items[0].quantity", "issue": "expected type number, got string" }
```
