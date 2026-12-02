// Exemplo de plugin de pagamento OxidStore em TypeScript (Extism JS PDK).
// Compile com: extism-js dist/index.js -i src/plugin.d.ts -o plugin.wasm
// Empacote com: zip -j hello-payment.oxid manifest.json plugin.wasm

declare const Host: {
  inputString(): string
  outputString(s: string): void
}

interface CreatePaymentInput {
  order: {
    order_id: string
    order_number: string
    total_cents: number
    currency: string
    customer_email?: string | null
  }
  config: {
    merchant_name?: string
    api_token?: string
    sandbox_mode?: boolean
  }
}

interface HandleWebhookInput {
  headers: Record<string, string>
  body: string
  config: Record<string, unknown>
}

export function create_payment(): number {
  const input: CreatePaymentInput = JSON.parse(Host.inputString())
  const externalId = `hello_wasm_${input.order.order_number}`
  const merchant = input.config.merchant_name || 'OxidStore'

  const intent = {
    external_id: externalId,
    status: 'pending_payment',
    payload: {
      provider: 'hello-payment',
      merchant_name: merchant,
      sandbox: Boolean(input.config.sandbox_mode ?? true),
      checkout_url: `https://api.example.com/pay/${externalId}`,
      amount_cents: input.order.total_cents,
    },
  }

  Host.outputString(JSON.stringify(intent))
  return 0
}

export function handle_webhook(): number {
  const input: HandleWebhookInput = JSON.parse(Host.inputString())
  const parsed = JSON.parse(input.body) as { external_id: string; status?: string }

  const action =
    parsed.status === 'approved'
      ? 'mark_paid'
      : parsed.status === 'canceled'
        ? 'mark_canceled'
        : 'ignore'

  Host.outputString(
    JSON.stringify({
      external_id: parsed.external_id,
      action,
    }),
  )
  return 0
}
