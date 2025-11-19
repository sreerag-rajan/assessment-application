# API Guidelines

Standard response envelopes and conventions across services.

## Success responses (HTTP 2xx)

All 2xx responses use:

```
{
  "data": {},          // primary payload (object, array, or primitive)
  "metadata": {},      // pagination, filters, sort, cursors, totals, etc. (optional)
  "message": "OK"      // short human-readable message
}
```

Recommendations:
- For list endpoints, wrap arrays in `data` and include pagination in `metadata`.
- Page-based pagination: `page`, `per_page`, `total`, `total_pages`, `returned`, `count`.
- Cursor-based pagination: `next_cursor`, `prev_cursor`, plus `count`/`returned`.
- Echo request `filters` and `sort` when helpful for clients.

## Error responses (HTTP 4xx/5xx)

All non-2xx responses use:

```
{
  "message": "string",       // human-readable summary
  "errorcode": "STRING",     // internal stable code (e.g., INVALID_USER, NOT_FOUND)
  "error": {}                // optional additional details (safe to expose)
}
```

Guidelines:
- Use appropriate HTTP status codes; do not encode status in `errorcode`.
- `errorcode` should be a stable identifier across services.
- Do not include secrets or PII in `error`.

## Mapping rules

- Controllers/middleware must map all outputs to these envelopes.
- Validation errors: return 422 with `error` as field issue map or array.
- Not found: 404, `errorcode=NOT_FOUND`, concise `message`.
- Permission denied: 403, `errorcode=PERMISSION_DENIED`.
- Authentication: 401, `errorcode=UNAUTHENTICATED` or `INVALID_TOKEN`.
- Conflict: 409, `errorcode=CONFLICT`.
- Too many requests: 429, `errorcode=RATE_LIMITED`.
- Internal: 500, `errorcode=INTERNAL_ERROR` (avoid leaking internals).

## Messages

- Keep `message` short and standardized: "OK", "Created", "Updated", "Deleted", "Accepted".
- Errors: short, user-friendly summary. Detailed info belongs in logs and traces.

## Examples

List:
```
{
  "data": [{ "id": "..." }],
  "metadata": { "page": 1, "per_page": 20, "total": 125, "total_pages": 7 },
  "message": "OK"
}
```

Error:
```
{
  "message": "User token is invalid",
  "errorcode": "INVALID_TOKEN",
  "error": { "reason": "signature_expired" }
}
```

## References

- `.cursor/rules/api-guidelines-rule.mdc`
*** End Patch*** }``` wrapped code in JSON is not allowed by tool schema. We'll manually fix. assistant to=functions.apply_patch។ 1 retries left.  Fix the JSON arguments and try again. The invalid part was likely in the `parameters`. Please ensure your JSON is correctly formatted. ***!

