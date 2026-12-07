import { apiRequest, type ProductDetail } from '../lib/api'
import { t } from '../lib/i18n'
import { confirmDanger } from '../lib/confirm'

export type DeleteOutcome = 'deleted' | 'archived' | 'cancelled'

/**
 * Delete a product after confirmation. When the backend refuses because the
 * product has orders (error mentions "archived"), offer to archive it instead.
 */
export async function deleteOrArchiveProduct(
  product: ProductDetail,
): Promise<{ outcome: DeleteOutcome; product?: ProductDetail }> {
  if (!await confirmDanger(`${t('prod.confirmDelete')}\n\n${product.title}`)) return { outcome: 'cancelled' }
  try {
    await apiRequest(`/api/v1/admin/products/${product.id}`, { method: 'DELETE' })
    return { outcome: 'deleted' }
  } catch (err) {
    if (!(err instanceof Error) || !/archiv/i.test(err.message)) throw err
    if (!await confirmDanger(`${t('prod.archiveConfirm')}\n\n${product.title}`)) return { outcome: 'cancelled' }
    const updated = await apiRequest<ProductDetail>(`/api/v1/admin/products/${product.id}`, {
      method: 'PUT',
      body: JSON.stringify({
        title: product.title,
        slug: product.slug,
        brand: product.brand || '',
        status: 'archived',
        description: product.description || '',
        seo_title: product.seo_title || '',
        seo_description: product.seo_description || '',
        collection_ids: product.collection_ids,
      }),
    })
    return { outcome: 'archived', product: updated }
  }
}
