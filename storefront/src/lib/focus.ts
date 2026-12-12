import { nextTick, onBeforeUnmount, watch, type Ref } from 'vue'

const FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'

/**
 * Keeps keyboard focus inside a dialog while it is open: moves focus in when it opens, wraps Tab
 * at the ends and gives focus back to the element that opened it when it closes.
 */
export function useFocusTrap(open: Ref<boolean>, container: Ref<HTMLElement | null>) {
  let opener: HTMLElement | null = null

  function onKey(e: KeyboardEvent) {
    if (e.key !== 'Tab' || !container.value) return
    const items = Array.from(container.value.querySelectorAll<HTMLElement>(FOCUSABLE)).filter((el) => el.offsetParent !== null)
    if (!items.length) return
    const first = items[0]
    const last = items[items.length - 1]
    if (e.shiftKey && (document.activeElement === first || !container.value.contains(document.activeElement))) {
      e.preventDefault()
      last.focus()
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault()
      first.focus()
    }
  }

  watch(open, async (isOpen) => {
    if (isOpen) {
      opener = document.activeElement as HTMLElement | null
      document.addEventListener('keydown', onKey)
      await nextTick()
      const target = container.value?.querySelector<HTMLElement>('[data-autofocus]') ?? container.value?.querySelector<HTMLElement>(FOCUSABLE)
      target?.focus()
    } else {
      document.removeEventListener('keydown', onKey)
      opener?.focus?.()
      opener = null
    }
  })

  onBeforeUnmount(() => document.removeEventListener('keydown', onKey))
}
