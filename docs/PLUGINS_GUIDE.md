# Guia de Plugins WebAssembly (`.oxid`)

O **OxidStore** permite estender pagamentos, cálculo de frete e armazenamento de mídia sem alterar ou recompilar o core em Rust. Cada plugin roda isolado em sandbox **Extism (WebAssembly)** e pode ser escrito em qualquer linguagem que compile para Wasm com SDK Extism (Rust, Go, TypeScript, Zig, etc.).

Veja um exemplo completo e funcional em [`examples/plugin-s3-storage/`](../examples/plugin-s3-storage/).

---

## 1. Estrutura de um pacote `.oxid`

Um arquivo `.oxid` é um `.zip` padrão contendo dois arquivos na raiz:

```text
meu-plugin.oxid (ZIP)
├── manifest.json
└── plugin.wasm
```

### Exemplo de `manifest.json`

```json
{
  "slug": "s3-storage",
  "name": "S3 / R2 / MinIO Storage",
  "version": "0.1.0",
  "plugin_type": "storage",
  "description": "Armazena mídias em qualquer bucket S3 compatível (AWS, Cloudflare R2, MinIO, RustFS).",
  "allowed_hosts": ["s3.amazonaws.com"],
  "config_schema": [
    { "key": "endpoint", "label": "Endpoint S3", "type": "text", "required": true },
    { "key": "bucket", "label": "Bucket", "type": "text", "required": true },
    { "key": "region", "label": "Região", "type": "text", "required": true },
    { "key": "access_key_id", "label": "Access Key ID", "type": "text", "required": true },
    { "key": "secret_access_key", "label": "Secret Access Key", "type": "secret", "required": true },
    { "key": "public_base_url", "label": "URL Pública Base", "type": "text", "required": true }
  ]
}
```

> **Segurança:** Todos os valores salvos na configuração do plugin são criptografados em repouso no PostgreSQL com **AES-256-GCM**.
> Para plugins do tipo `storage`, o host informado em `config.endpoint` é adicionado automaticamente à lista `allowed_hosts` do sandbox, facilitando uso com MinIO/RustFS self-hosted.

---

## 2. Tipos de Plugin (`plugin_type`)

### `storage` — Armazenamento de Mídia
Funções Wasm exportadas:
- `upload(input_json) -> output_json`
  - **Input:** `{ "key": "products/...", "mime_type": "image/webp", "data_base64": "...", "config": { ... } }`
  - **Output:** `{ "key": "...", "url": "https://cdn.exemplo.com/..." }`
- `delete(input_json) -> output_json`
  - **Input:** `{ "key": "...", "config": { ... } }`
  - **Output:** `{ "deleted": true }`

### `payment` — Gateways de Pagamento
Funções Wasm exportadas:
- `create_payment(input_json) -> output_json` — cria cobrança (ex.: Pix, cartão, boleto) e retorna `external_id`, `status` e `payload` exibido no checkout.
- `handle_webhook(input_json) -> output_json` — valida e traduz notificações recebidas em `POST /api/v1/webhooks/plugins/{slug}` para eventos de status de pedido (`paid`, `canceled`, etc.).

### `shipping` — Cálculo de Frete
Funções Wasm exportadas:
- `quote_shipping(input_json) -> output_json` — recebe CEP/endereço de destino, dimensões/peso dos itens e `config`, retornando lista de opções com preço em centavos (`price_cents`) e prazo estimado.

---

## 3. Compilando o plugin de exemplo (Rust + Docker)

Você pode compilar [`examples/plugin-s3-storage/`](../examples/plugin-s3-storage/) sem instalar Rust na máquina host:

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

## 4. Instalando no Admin

1. Acesse **Admin → Plugins** (`/admin/plugins`).
2. Clique em **Enviar Plugin (`.oxid`)** e selecione o arquivo gerado.
3. Preencha os campos de configuração gerados a partir do `config_schema`.
4. Ative o plugin no toggle — ele passa a atuar em tempo real sem reiniciar o servidor.
