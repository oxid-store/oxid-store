# WebAssembly Plugins Guide (`.oxid`)

**OxidStore** lets you extend payments, shipping rate calculation, and media storage without modifying or recompiling the Rust core. Each plugin runs inside an isolated **Extism (WebAssembly)** sandbox and can be authored in any language that compiles to Wasm with an Extism PDK (Rust, Go, TypeScript, Zig, etc.).

See a complete, production-ready example in [`examples/plugin-s3-storage/`](https://github.com/oxid-store/oxid-store/tree/main/examples/plugin-s3-storage).

---

## 1. Anatomy of an `.oxid` Package

An `.oxid` file is a standard `.zip` archive containing two files at its root:

```text
my-plugin.oxid (ZIP)
├── manifest.json
└── plugin.wasm
```

### Example `manifest.json`

```json
{
  "slug": "s3-storage",
  "name": "S3 / R2 / MinIO Storage",
  "version": "0.1.0",
  "plugin_type": "storage",
  "description": "Stores media assets in any S3-compatible bucket (AWS S3, Cloudflare R2, MinIO, RustFS).",
  "allowed_hosts": ["s3.amazonaws.com"],
  "config_schema": [
    { "key": "endpoint", "label": "S3 Endpoint", "type": "text", "required": true },
    { "key": "bucket", "label": "Bucket", "type": "text", "required": true },
    { "key": "region", "label": "Region", "type": "text", "required": true },
    { "key": "access_key_id", "label": "Access Key ID", "type": "text", "required": true },
    { "key": "secret_access_key", "label": "Secret Access Key", "type": "secret", "required": true },
    { "key": "public_base_url", "label": "Public Base URL", "type": "text", "required": true }
  ]
}
```

> **Security:** Every saved plugin configuration is encrypted at rest in PostgreSQL using **AES-256-GCM**.
> For `storage` plugins, the host extracted from `config.endpoint` is automatically added to the Extism sandbox `allowed_hosts` so self-hosted MinIO/RustFS endpoints work seamlessly.

---

## 2. Plugin Types (`plugin_type`)

### `storage` — Media Storage
Exported Wasm functions:
- `upload(input_json) -> output_json`
  - **Input:** `{ "key": "products/...", "mime_type": "image/webp", "data_base64": "...", "config": { ... } }`
  - **Output:** `{ "key": "...", "url": "https://cdn.example.com/..." }`
- `delete(input_json) -> output_json`
  - **Input:** `{ "key": "...", "config": { ... } }`
  - **Output:** `{ "deleted": true }`

### `payment` — Payment Gateways
Exported Wasm functions:
- `create_payment(input_json) -> output_json` — creates a charge and returns `external_id`, `status`, and the `payload` rendered on the checkout screen.
- `handle_webhook(input_json) -> output_json` — validates and translates incoming webhooks at `POST /api/v1/webhooks/plugins/{slug}` into order status events (`paid`, `canceled`, etc.).

### `shipping` — Shipping Rates
Exported Wasm functions:
- `quote_shipping(input_json) -> output_json` — receives origin/destination ZIP, item dimensions/weights, and `config`, returning available shipping options priced in integer cents (`price_cents`) with delivery estimates.

---

## 3. Compiling the Example Plugin (Rust + Docker)

You can compile `examples/plugin-s3-storage/` without installing Rust on your host:

```bash
docker run --rm \
  -v "$(pwd)/examples/plugin-s3-storage:/work" \
  -w /work \
  rust:1.85-slim bash -c "
    rustup target add wasm32-unknown-unknown &&
    cargo build --release --target wasm32-unknown-unknown
  "

cd examples/plugin-s3-storage
cp target/wasm32-unknown-unknown/release/plugin_s3_storage.wasm plugin.wasm
zip -j s3-storage.oxid manifest.json plugin.wasm
```

## 4. Installing via Admin

1. Open **Admin → Plugins** (`/admin/plugins`).
2. Upload your `.oxid` package.
3. Fill in the generated configuration form from `config_schema`.
4. Toggle the plugin active — it takes effect immediately without restarting the server.
