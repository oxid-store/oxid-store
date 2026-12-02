# Plugin de Exemplo: `hello-payment` (Extism / WebAssembly)

Este diretório demonstra a estrutura mínima de um plugin OxidStore compatível com o sandbox **Extism**:

- `manifest.json`: metadados (`slug`, `type`), `permissions` (domínios HTTP permitidos) e `config_schema` (renderizado automaticamente no Painel Admin em `/admin/plugins`).
- `src/index.ts`: implementação das funções exportadas `create_payment` e `handle_webhook` para o Extism JS PDK (`extism-js`).

## Como empacotar um `.oxid`

Com `plugin.wasm` compilado (a partir de TypeScript via `extism-js`, Rust via `extism-pdk`, Go ou Python):

```bash
zip -j hello-payment.oxid manifest.json plugin.wasm
```

Depois, basta subir o arquivo `hello-payment.oxid` no Painel Admin em **`/admin/plugins`**, configurar os campos gerados automaticamente e clicar em **Ativar** — sem reiniciar o servidor!
