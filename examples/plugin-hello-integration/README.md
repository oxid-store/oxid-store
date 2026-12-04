# Wasm plugin: `hello-integration`

Example of the `integration` type: `on_event`, `on_webhook` and `on_schedule`.

```bash
docker run --rm -v "$(pwd):/work" -w /work rust:1-slim bash -c "
  rustup target add wasm32-unknown-unknown &&
  cargo build --release --target wasm32-unknown-unknown"
cp target/wasm32-unknown-unknown/release/plugin_hello_integration.wasm plugin.wasm
zip -j hello-integration.oxid manifest.json plugin.wasm
```

Upload the `.oxid` in **Admin → Plugins**, set a webhook secret and activate it. Paid orders get a
shipment. To mark it as sent:

```bash
curl -X POST https://yourstore.com/api/v1/webhooks/plugins/hello-integration \
  -H "x-hello-secret: <secret>" \
  -d '{"order_id":"<uuid>","order_number":"<number>","status":"shipped"}'
```
