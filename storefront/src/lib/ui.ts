import { ref } from 'vue'
import { ApiError } from './api'

export interface ToastItem {
  id: number
  message: string
  title?: string
  tone: 'default' | 'success' | 'error'
  /** Tempo em ms até sumir. Erros ficam mais tempo para dar para ler. */
  duration: number
}

export interface ToastOptions {
  title?: string
  duration?: number
}

export const cartDrawerOpen = ref(false)
export const searchOpen = ref(false)
export const mobileMenuOpen = ref(false)
export const toasts = ref<ToastItem[]>([])

let nextToastId = 1

export interface ConfirmOptions {
  title: string
  message?: string
  confirmLabel?: string
  cancelLabel?: string
  /** Ação que não tem volta: o botão fica vermelho. */
  danger?: boolean
}

export const confirmState = ref<(ConfirmOptions & { resolve: (ok: boolean) => void }) | null>(null)

/** Pergunta antes de uma ação. Troca o `window.confirm`; devolve `true` se a pessoa confirmou. */
export function askConfirm(options: ConfirmOptions): Promise<boolean> {
  confirmState.value?.resolve(false)
  return new Promise((resolve) => {
    confirmState.value = { ...options, resolve }
  })
}

export function answerConfirm(ok: boolean) {
  const current = confirmState.value
  confirmState.value = null
  current?.resolve(ok)
}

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

export function notify(
  message: string,
  tone: ToastItem['tone'] = 'default',
  options: ToastOptions = {},
) {
  const id = nextToastId++
  const duration = options.duration ?? (tone === 'error' ? 7000 : 3600)
  toasts.value = [...toasts.value.slice(-2), { id, message, tone, duration, title: options.title }]
}

export function dismissToast(id: number) {
  toasts.value = toasts.value.filter((t) => t.id !== id)
}

/** Troca a resposta crua da API por uma frase que a pessoa entende. */
export function friendlyMessage(err: unknown, fallback: string): string {
  if (err instanceof ApiError) {
    if (err.status === 401) return 'E-mail ou senha incorretos. Confira os dados e tente de novo.'
    if (err.status === 403) return 'Você não tem permissão para fazer isso.'
    if (err.status === 429) return 'Muitas tentativas seguidas. Aguarde alguns minutos e tente de novo.'
    if (err.status >= 500) return 'A loja não respondeu agora. Tente de novo em instantes.'
    return err.message || fallback
  }
  if (err instanceof TypeError) return 'Sem conexão com a loja. Verifique sua internet e tente de novo.'
  return err instanceof Error && err.message ? err.message : fallback
}

/** Mostra um erro de ação como toast, com título que diz o que não funcionou. */
export function notifyError(err: unknown, title: string, fallback = 'Tente de novo.') {
  notify(friendlyMessage(err, fallback), 'error', { title })
}
