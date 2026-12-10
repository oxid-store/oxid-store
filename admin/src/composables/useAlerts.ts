import { ref } from 'vue'
import { apiRequest, type StoreAlert, type StoreHealth } from '../lib/api'

/** Alerts and stock, shared by the bell and the dashboard. */
export const health = ref<StoreHealth | null>(null)
let fetchedAt = 0

/** At most once a minute unless forced: it is asked on every page change. */
export async function refreshAlerts(force = false) {
  if (!force && Date.now() - fetchedAt < 60_000) return
  fetchedAt = Date.now()
  try {
    health.value = await apiRequest<StoreHealth>('/api/v1/admin/dashboard/health')
  } catch {
    fetchedAt = 0
  }
}

export async function dismissAlert(alert: StoreAlert) {
  await apiRequest('/api/v1/admin/dashboard/alerts/dismiss', {
    method: 'POST',
    body: JSON.stringify({ kind: alert.kind, keys: alert.keys }),
  })
  if (health.value) health.value.alerts = health.value.alerts.filter((a) => a.kind !== alert.kind)
}
