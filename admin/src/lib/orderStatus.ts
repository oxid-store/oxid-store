import type { OrderDetail } from './api'
import { statusLabel, t } from './i18n'
import { confirmDanger } from './confirm'

export const ORDER_STATUSES = ['pending_payment', 'paid', 'processing', 'shipped', 'delivered', 'returned', 'canceled'] as const
/** The core sets `returned` itself when the last item is back in the store; it cannot be chosen. */
export const SETTABLE_STATUSES = ORDER_STATUSES.filter((s) => s !== 'returned')

/** Order returned by the admin API (customer fields were added by the core). */
export type AdminOrder = OrderDetail & {
  customer_name?: string | null
  customer_email?: string | null
}

export type SortOrder = 'asc' | 'desc'

/**
 * Ask for confirmation when the change cancels the order or moves it
 * backwards in the fulfilment flow. Resolves true when it is OK to proceed.
 */
export async function confirmStatusChange(from: string, to: string): Promise<boolean> {
  if (from === to) return false
  const params = { from: statusLabel(from), to: statusLabel(to) }
  // Canceling a paid order before preparation also gives the money back through the payment.
  if (to === 'canceled' && from === 'paid') {
    return await confirmDanger(t('orders.confirmCancelRefund', params), { confirmLabel: t('orders.cancelAndRefund') })
  }
  if (to === 'canceled') return await confirmDanger(t('orders.confirmCancel', params))
  const a = ORDER_STATUSES.indexOf(from as (typeof ORDER_STATUSES)[number])
  const b = ORDER_STATUSES.indexOf(to as (typeof ORDER_STATUSES)[number])
  if (a >= 0 && b >= 0 && b < a && from !== 'canceled') return await confirmDanger(t('orders.confirmBackward', params))
  if (from === 'canceled') return await confirmDanger(t('orders.confirmReopen', params))
  return true
}

export function orderCustomer(order: AdminOrder): { name: string; email: string } {
  const addr = (order.shipping_address || {}) as Record<string, unknown>
  const pick = (v: unknown) => (typeof v === 'string' ? v : '')
  return {
    name: order.customer_name || pick(addr.name) || pick(addr.full_name) || '',
    email: order.customer_email || pick(addr.email) || '',
  }
}
