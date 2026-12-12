import { ref } from 'vue'
import { apiRequest, type ReviewPage } from '../lib/api'

/** Avaliações aguardando aprovação; alimenta o contador do menu. */
export const pendingReviews = ref(0)

export async function refreshPendingReviews() {
  try {
    const page = await apiRequest<ReviewPage>('/api/v1/admin/reviews?status=pending&per_page=1')
    pendingReviews.value = page.counts.pending
  } catch {
    // o contador é auxiliar: a próxima atualização tenta de novo
  }
}
