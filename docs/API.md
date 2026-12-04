# HTTP API Reference

Every running store publishes an [OpenAPI 3.0](https://www.openapis.org/) description of its own
version at:

```
GET /api/openapi.json
```

```bash
curl http://localhost:5150/api/openapi.json -o openapi.json
```

Load the file in any OpenAPI viewer or client generator.

| Part | Base path | Sign-in |
| :--- | :--- | :--- |
| Storefront | `/api/v1/storefront` | None, or a customer token from `/auth/login` |
| Admin | `/api/v1/admin` | Token from `/api/v1/admin/auth/login`; some routes need the `admin` role |
| AI (MCP) | `/api/v1/mcp` | Token created in the Admin; see the [AI guide](./AI_MCP_GUIDE.md) |
| Plugin webhooks | `/api/v1/webhooks/plugins/{slug}` | Verified by the plugin |

The Admin sign-in may answer with `verification_required`; send the e-mailed code to
`/api/v1/admin/auth/verify`.

## What It Covers

Paths, methods, who may call them, path and query parameters and request bodies. Response bodies are
not described yet. Money is always an integer in cents.

## For Contributors

The reference is built in `core/src/services/openapi.rs`. A test fails when a route is added or
removed without updating it. Request types derive `schemars::JsonSchema`.
