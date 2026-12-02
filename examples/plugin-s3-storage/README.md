# Plugin Wasm: `s3-storage` (AWS S3 / Cloudflare R2 / MinIO)

Plugin real de armazenamento de mídia em **WebAssembly (Extism PDK)** com assinatura **AWS Signature V4** em Rust puro.

## Como testar 100% local com MinIO via Docker
1. Suba o stack dev com o perfil `s3`:
   ```bash
   docker compose -f docker-compose.dev.yml --profile s3 up -d
   ```
   - API S3 local: `http://localhost:9000` (dentro do Docker: `http://minio:9000`)
   - Console MinIO: `http://localhost:9001` (`minioadmin` / `minioadmin`)
   - O bucket público `oxidstore` é criado automaticamente pelo serviço `minio-init`.
2. Faça upload do pacote `s3-storage.oxid` em **`/admin/plugins`**, salve a configuração e clique no toggle para **Ativar**.
3. Vá em **`/admin/media`** (ou **`/admin/products`**) e suba uma imagem — ela será enviada via Wasm para o MinIO e servida em `http://localhost:9000/oxidstore/...`!
