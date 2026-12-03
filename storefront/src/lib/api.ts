import { ref } from 'vue'

const CART_ID_KEY = 'oxidstore_cart_id'
const CUSTOMER_TOKEN_KEY = 'oxidstore_customer_token'

export interface VariantDto {
  id: string
  product_id: string
  sku: string
  title: string
  price_cents: number
  stock_quantity: number
  reserved_quantity: number
  available_stock: number
  image_url: string | null
  attributes: Record<string, unknown>
}

export interface ProductImage {
  id: string
  product_id: string
  url: string
  position: number
}

export interface ProductDetail {
  id: string
  title: string
  slug: string
  description: string | null
  status: string
  metadata: Record<string, unknown>
  variants: VariantDto[]
  images: ProductImage[]
}

export interface Paginated<T> {
  items: T[]
  page: number
  per_page: number
  total: number
}

export interface CartItemView {
  id: string
  variant_id: string
  product_id: string
  product_title: string
  product_slug: string
  sku: string
  variant_title: string
  quantity: number
  unit_price_cents: number
  line_total_cents: number
  available_stock: number
}

export interface CartView {
  id: string
  customer_id: string | null
  currency: string
  items: CartItemView[]
  items_count: number
  subtotal_cents: number
}

export interface PublicUser {
  id: string
  email: string
  name: string
  role: string
}

export interface AuthResponse {
  token: string
  user: PublicUser
}

export interface PaymentMethod {
  slug: string
  name: string
  is_native: boolean
}

export interface AddressLookup {
  zip: string
  street: string
  complement: string
  neighborhood: string
  city: string
  state: string
}

export interface OrderItem {
  id: string
  sku_snapshot: string
  title_snapshot: string
  quantity: number
  unit_price_cents: number
}

export interface OrderDetail {
  id: string
  order_number: string
  status: string
  subtotal_cents: number
  shipping_cents: number
  discount_cents: number
  total_cents: number
  payment_plugin_id: string | null
  payment_external_id: string | null
  payment_payload: Record<string, unknown>
  items: OrderItem[]
  created_at: string
}

export interface StoreSettings {
  store_name: string
  store_description: string | null
  support_email: string | null
  default_locale: string
  default_currency: string
  accepted_currencies: string[]
  country_code: string
  timezone: string
  weight_unit: string
  dimension_unit: string
}

export const cart = ref<CartView | null>(null)
export const customer = ref<PublicUser | null>(null)
export const storeSettings = ref<StoreSettings | null>(null)

export function formatCents(cents: number): string {
  const locale = storeSettings.value?.default_locale || 'pt-BR'
  const currency = storeSettings.value?.default_currency || 'BRL'
  return (cents / 100).toLocaleString(locale, {
    style: 'currency',
    currency,
  })
}

export function getCustomerToken(): string | null {
  return localStorage.getItem(CUSTOMER_TOKEN_KEY)
}

export async function api<T>(path: string, options: RequestInit = {}): Promise<T> {
  const token = getCustomerToken()
  const headers = new Headers(options.headers || {})
  if (token) headers.set('Authorization', `Bearer ${token}`)
  if (options.body && !headers.has('Content-Type')) {
    headers.set('Content-Type', 'application/json')
  }

  const res = await fetch(path, { ...options, headers })
  if (!res.ok) {
    let msg = `Erro HTTP ${res.status}`
    try {
      const err = await res.json()
      msg = err.description || err.error || msg
    } catch {
      // ignore
    }
    throw new Error(msg)
  }

  const text = await res.text()
  return (text ? JSON.parse(text) : undefined) as T
}

export async function ensureCart(): Promise<CartView> {
  const savedId = localStorage.getItem(CART_ID_KEY)
  if (savedId) {
    try {
      const existing = await api<CartView>(`/api/v1/storefront/carts/${savedId}`)
      cart.value = existing
      return existing
    } catch {
      localStorage.removeItem(CART_ID_KEY)
    }
  }

  const created = await api<CartView>('/api/v1/storefront/carts', {
    method: 'POST',
    body: JSON.stringify({ currency: 'BRL' }),
  })
  localStorage.setItem(CART_ID_KEY, created.id)
  cart.value = created
  return created
}

export async function addToCart(variantId: string, quantity = 1): Promise<CartView> {
  const c = await ensureCart()
  const updated = await api<CartView>(`/api/v1/storefront/carts/${c.id}/items`, {
    method: 'POST',
    body: JSON.stringify({ variant_id: variantId, quantity }),
  })
  cart.value = updated
  return updated
}

export async function updateCartItemQty(itemId: string, quantity: number): Promise<CartView> {
  const c = await ensureCart()
  const updated = await api<CartView>(`/api/v1/storefront/carts/${c.id}/items/${itemId}`, {
    method: 'PATCH',
    body: JSON.stringify({ quantity }),
  })
  cart.value = updated
  return updated
}

export async function removeCartItem(itemId: string): Promise<CartView> {
  const c = await ensureCart()
  const updated = await api<CartView>(`/api/v1/storefront/carts/${c.id}/items/${itemId}`, {
    method: 'DELETE',
  })
  cart.value = updated
  return updated
}

export async function refreshCustomer() {
  if (!getCustomerToken()) {
    customer.value = null
    return
  }
  try {
    customer.value = await api<PublicUser>('/api/v1/storefront/auth/me')
  } catch {
    localStorage.removeItem(CUSTOMER_TOKEN_KEY)
    customer.value = null
  }
}

export async function saveCustomerAuth(res: AuthResponse) {
  localStorage.setItem(CUSTOMER_TOKEN_KEY, res.token)
  customer.value = res.user
  const savedCartId = localStorage.getItem(CART_ID_KEY)
  if (savedCartId) {
    try {
      cart.value = await api<CartView>(`/api/v1/storefront/carts/${savedCartId}/attach`, {
        method: 'POST',
      })
    } catch {
      // ignora se o carrinho já pertencia a outro usuário
    }
  }
}

export function logoutCustomer() {
  localStorage.removeItem(CUSTOMER_TOKEN_KEY)
  customer.value = null
}

export async function initStorefront() {
  try {
    const settings = await api<StoreSettings>('/api/v1/storefront/settings')
    storeSettings.value = settings
    if (settings.store_name) {
      document.title = settings.store_name
    }
  } catch {
    // fallback para defaults locais
  }
  await refreshCustomer()
  const savedCartId = localStorage.getItem(CART_ID_KEY)
  if (savedCartId) {
    await ensureCart()
  }
}
