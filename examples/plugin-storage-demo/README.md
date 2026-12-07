# Wasm plugin: `storage-demo`

Example of the plugin storage (`capabilities.storage`) in an `integration` plugin. The webhook runs
one scenario per call, so you can watch each behavior. The plugin never touches the database: it
asks the core with `store_get`, `store_set`, `store_delete` and `store_list`.

```bash
docker run --rm -v "$(pwd):/work" -w /work rust:1-slim bash -c "
  rustup target add wasm32-unknown-unknown &&
  cargo build --release --target wasm32-unknown-unknown"
cp target/wasm32-unknown-unknown/release/plugin_storage_demo.wasm plugin.wasm
zip -j storage-demo.oxid manifest.json plugin.wasm
```

Upload the `.oxid` in **Admin → Plugins**. The review lists "own storage (256 KB)". Set a webhook
secret and activate it. Then call a scenario:

```bash
curl -X POST http://localhost:5150/api/v1/webhooks/plugins/storage-demo \
  -H "x-demo-secret: <secret>" -d '{"op":"basic"}'
```

| `op` | What it shows |
| :--- | :--- |
| `basic` | Write, read, list by prefix, delete, and a key the core refuses |
| `big` | A value over 64 KB is refused |
| `quota` | Fills the 256 KB quota and shows the refusal |
| `flood` | The 500 calls per run limit |
| `clean` | Deletes everything this plugin stored |

Each run that writes adds one `plugin_data.write` line to the Audit Log. The data is deleted when
the plugin is removed. See the "Plugin Storage" section of `docs/PLUGINS_GUIDE.md`.
