import { reactive } from 'vue'

export interface ConfirmOptions {
  title?: string
  confirmLabel?: string
  cancelLabel?: string
  /** `danger` destaca a ação e deixa o foco inicial no botão de cancelar. */
  tone?: 'default' | 'danger'
}

export const confirmState = reactive({
  open: false,
  message: '',
  title: '',
  confirmLabel: '',
  cancelLabel: '',
  tone: 'default' as 'default' | 'danger',
})

let resolver: ((value: boolean) => void) | null = null

/** Abre o modal de confirmação do Admin. Resolve `true` ao confirmar e `false` ao cancelar. */
export function confirmDialog(message: string, options: ConfirmOptions = {}): Promise<boolean> {
  resolver?.(false)
  Object.assign(confirmState, {
    open: true,
    message,
    title: options.title ?? '',
    confirmLabel: options.confirmLabel ?? '',
    cancelLabel: options.cancelLabel ?? '',
    tone: options.tone ?? 'default',
  })
  return new Promise<boolean>((resolve) => {
    resolver = resolve
  })
}

/** Confirmação de uma ação destrutiva ou que não dá para desfazer. */
export function confirmDanger(message: string, options: ConfirmOptions = {}): Promise<boolean> {
  return confirmDialog(message, { ...options, tone: 'danger' })
}

export function settleConfirm(value: boolean) {
  confirmState.open = false
  const done = resolver
  resolver = null
  done?.(value)
}
