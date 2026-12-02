# OxidStore — Storefront Development Guide (Headless API)

Este guia documenta todas as regras, contratos e boas práticas para construir uma Storefront customizada (Vue, React, Next.js, Nuxt, Astro, Mobile) consumindo a API Headless do **OxidStore**.

---

## 1. Regras de Ouro (Obrigatórias)
1. **Valores monetários sempre em centavos (`i64`):** todos os campos `*_cents` (`price_cents`, `compare_at_price_cents`, `subtotal_cents`, `shipping_cents`, `discount_cents`, `total_cents`) são inteiros em centavos. Nunca envie `float` para a API.
   - Exemplo: `R$ 129,90` = `12990`.
2. **Estoque disponível real:** use sempre `variant.available_stock` (`stock_quantity - reserved_quantity`) para habilitar/desabilitar o botão de compra.
3. **Carrinho anônimo por UUID:** persista `cart.id` no `localStorage` (ou cookie). Quando o cliente fizer login ou cadastro, chame `POST /api/v1/storefront/carts/{id}/attach` com o JWT do cliente para migrar o carrinho anônimo para a conta dele.
4. **CORS:** já vem habilitado no Core (`development.yaml` e `production.yaml`). Em desenvolvimento local a API responde em `http://localhost:5150`.
5. **Mídia / Imagens:** as URLs retornadas em `product.images[].url` podem ser relativas (`/media/...` quando `local-storage` está ativo) ou absolutas (`https://cdn.../bucket/...` quando um plugin Wasm `s3-storage` está ativo). Trate ambos os casos na `<img :src>`.

---

## 2. Endpoints Públicos da Storefront (`/api/v1/storefront`)

### Catálogo & Coleções
- `GET /api/v1/storefront/collections`
  - Lista todas as coleções/categorias ordenadas por `position`.
- `GET /api/v1/storefront/products?search=&collection=&page=1&per_page=20`
  - Retorna apenas produtos com `status = "active"`, já hidratados com `variants`, `images` e `collections`.
- `GET /api/v1/storefront/products/{slug}`
  - Retorna o detalhe completo do produto ativo pelo `slug`.

### Carrinho & Cupons
- `POST /api/v1/storefront/carts`
  - Body opcional: `{ "currency": "BRL" }`. Aceita header `Authorization: Bearer <customer_jwt>` opcional.
- `GET /api/v1/storefront/carts/{id}`
  - Retorna `items`, `items_count`, `subtotal_cents`, `discount_code`, `discount_cents` e `total_cents`.
- `POST /api/v1/storefront/carts/{id}/items`
  - Body: `{ "variant_id": "<uuid>", "quantity": 1 }`. Valida produto ativo e `available_stock`.
- `PATCH /api/v1/storefront/carts/{id}/items/{item_id}`
  - Body: `{ "quantity": 2 }` (`quantity <= 0` remove o item).
- `DELETE /api/v1/storefront/carts/{id}/items/{item_id}`
- `POST /api/v1/storefront/carts/{id}/coupon`
  - Body: `{ "code": "BEMVINDO10" }`. Valida elegibilidade, validade, limite de usos e pedido mínimo.
- `DELETE /api/v1/storefront/carts/{id}/coupon`
- `POST /api/v1/storefront/carts/{id}/attach` *(Requer JWT de cliente)*

### Autenticação de Clientes
- `POST /api/v1/storefront/auth/register` — `{ "name", "email", "password" }` (mínimo 8 caracteres)
- `POST /api/v1/storefront/auth/login` — `{ "email", "password" }`
- `GET /api/v1/storefront/auth/me` *(Header `Authorization: Bearer <token>`)*

### Pagamento, Frete, Checkout & Pedidos
- `GET /api/v1/storefront/payment-methods`
  - Lista gateways ativos (`pix-mock` nativo + plugins Wasm `payment` ativos).
- `POST /api/v1/storefront/shipping/rates`
  - Body: `{ "origin_zip": "01310-100", "dest_zip": "20040-002", "items": [{ "sku": "...", "quantity": 1, "weight_grams": 300 }] }`.
- `POST /api/v1/storefront/checkout`
  - Body:
    ```json
    {
      "cart_id": "<uuid>",
      "payment_plugin_id": "pix-mock",
      "customer_email": "cliente@exemplo.com",
      "shipping_cents": 1500,
      "shipping_address": {
        "street": "Av. Paulista",
        "number": "1000",
        "city": "São Paulo",
        "state": "SP",
        "zip": "01310-100"
      }
    }
    ```
  - Executa transação ACID com `SELECT ... FOR UPDATE` nos SKUs e no cupom, reserva estoque por 30 minutos e retorna `payment_payload` (ex.: `copy_paste` do Pix).
- `GET /api/v1/storefront/orders` e `GET /api/v1/storefront/orders/{id}` *(Requer JWT de cliente)*
- `POST /api/v1/webhooks/plugins/{slug}`
  - Para testes locais com `pix-mock`, envie `{ "external_id": "<order.payment_external_id>", "event": "payment.paid" }`.

---

## 3. Referência Viva no Repositório
Consulte a implementação completa de referência em `storefront/` (Vue 3 + TypeScript + Tailwind CSS).
