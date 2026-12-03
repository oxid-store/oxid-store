import { onScopeDispose, ref } from 'vue'

const SUCCESS_MS = 4000

/**
 * Shared error/success state for views. Errors stay until cleared or the next
 * action; success messages dismiss themselves after a few seconds.
 */
export function useFeedback() {
  const error = ref('')
  const feedback = ref('')
  let timer: ReturnType<typeof setTimeout> | null = null

  function stopTimer() {
    if (timer) clearTimeout(timer)
    timer = null
  }

  function clear() {
    stopTimer()
    error.value = ''
    feedback.value = ''
  }

  function showError(err: unknown) {
    stopTimer()
    feedback.value = ''
    error.value = err instanceof Error ? err.message : String(err || 'Error')
  }

  function showSuccess(message: string) {
    stopTimer()
    error.value = ''
    feedback.value = message
    timer = setTimeout(() => {
      feedback.value = ''
      timer = null
    }, SUCCESS_MS)
  }

  onScopeDispose(stopTimer)

  return { error, feedback, showError, showSuccess, clear }
}
