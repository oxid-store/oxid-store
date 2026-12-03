import { ref } from 'vue'
import { apiRequest, type ConversationPage } from '../lib/api'

/** Conversas aguardando resposta; alimenta o contador do menu. */
export const awaitingCount = ref(0)

export async function refreshAwaitingCount() {
  try {
    const page = await apiRequest<ConversationPage>('/api/v1/admin/messages?per_page=1')
    awaitingCount.value = page.awaiting_total
  } catch {
    // o contador é auxiliar: a próxima atualização tenta de novo
  }
}
