import { ref } from 'vue'

export interface ToastItem {
  id: number
  message: string
  tone: 'default' | 'success' | 'error'
}

export const cartDrawerOpen = ref(false)
export const searchOpen = ref(false)
export const mobileMenuOpen = ref(false)
export const toasts = ref<ToastItem[]>([])

let nextToastId = 1

export function openCartDrawer() {
  searchOpen.value = false
  mobileMenuOpen.value = false
  cartDrawerOpen.value = true
}

export function closeCartDrawer() {
  cartDrawerOpen.value = false
}

export function openSearch() {
  cartDrawerOpen.value = false
  mobileMenuOpen.value = false
  searchOpen.value = true
}

export function closeSearch() {
  searchOpen.value = false
}

export function closeAllOverlays() {
  cartDrawerOpen.value = false
  searchOpen.value = false
  mobileMenuOpen.value = false
}

export function notify(message: string, tone: ToastItem['tone'] = 'default') {
  const id = nextToastId++
  toasts.value = [...toasts.value.slice(-3), { id, message, tone }]
  window.setTimeout(() => {
    toasts.value = toasts.value.filter((t) => t.id !== id)
  }, 3200)
}
