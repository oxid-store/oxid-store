<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  apiRequest,
  formatCents,
  type CollectionModel,
  type MediaAsset,
  type ProductDetail,
  type VariantDto,
} from '../lib/api'
import { t } from '../lib/i18n'
import MediaPickerModal from '../components/MediaPickerModal.vue'

const route = useRoute()
const router = useRouter()

const product = ref<ProductDetail | null>(null)
const allCollections = ref<CollectionModel[]>([])
const activeTab = ref<'general' | 'variants' | 'media'>('general')
const loading = ref(true)
const saving = ref(false)
const error = ref('')
const feedback = ref('')
const pickerTarget = ref<{ kind: 'product' } | { kind: 'variant'; variantId: string } | null>(null)

const form = reactive({
  title: '',
  slug: '',
  brand: '',
  status: 'draft' as 'draft' | 'active' | 'archived',
  description: '',
  seo_title: '',
  seo_description: '',
  collection_ids: [] as string[],
})

const variantEdits = reactive<
  Record<
    string,
    {
      sku: string
      title: string
      priceBrl: string
      compareBrl: string
      stock: number
      weight_grams: number
      length_cm: number
      width_cm: number
      height_cm: number
    }
  >
>({})

const newVariant = reactive({
  sku: '',
  title: '',
  priceBrl: '99.90',
  compareBrl: '',
  stock: 10,
  weight_grams: 300,
  length_cm: 20,
  width_cm: 15,
  height_cm: 5,
})

function centsToInput(cents: number | null | undefined): string {
  if (!cents) return ''
  return (cents / 100).toFixed(2)
}

function inputToCents(raw: string): number {
  const num = Number(raw.replace(',', '.'))
  return Number.isFinite(num) ? Math.round(num * 100) : 0
}

function hydrateVariantForms(variants: VariantDto[]) {
  for (const v of variants) {
    variantEdits[v.id] = {
      sku: v.sku,
      title: v.title,
      priceBrl: centsToInput(v.price_cents),
      compareBrl: centsToInput(v.compare_at_price_cents),
      stock: v.stock_quantity,
      weight_grams: v.weight_grams,
      length_cm: v.length_cm,
      width_cm: v.width_cm,
      height_cm: v.height_cm,
    }
  }
}

async function loadData() {
  loading.value = true
  error.value = ''
  try {
    const id = String(route.params.id)
    const [p, cols] = await Promise.all([
      apiRequest<ProductDetail>(`/api/v1/admin/products/${id}`),
      apiRequest<CollectionModel[]>('/api/v1/admin/collections'),
    ])
    product.value = p
    allCollections.value = cols
    form.title = p.title
    form.slug = p.slug
    form.brand = p.brand || ''
    form.status = p.status
    form.description = p.description || ''
    form.seo_title = p.seo_title || ''
    form.seo_description = p.seo_description || ''
    form.collection_ids = [...p.collection_ids]
    hydrateVariantForms(p.variants)
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

function toggleCollection(id: string) {
  const idx = form.collection_ids.indexOf(id)
  if (idx >= 0) form.collection_ids.splice(idx, 1)
  else form.collection_ids.push(id)
}

async function saveProduct() {
  if (!product.value) return
  saving.value = true
  error.value = ''
  feedback.value = ''
  try {
    const updated = await apiRequest<ProductDetail>(`/api/v1/admin/products/${product.value.id}`, {
      method: 'PUT',
      body: JSON.stringify({
        title: form.title,
        slug: form.slug,
        brand: form.brand,
        status: form.status,
        description: form.description,
        seo_title: form.seo_title,
        seo_description: form.seo_description,
        collection_ids: form.collection_ids,
      }),
    })
    product.value = updated
    feedback.value = 'Produto salvo com sucesso.'
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    saving.value = false
  }
}

async function saveVariant(variantId: string) {
  if (!product.value) return
  const v = variantEdits[variantId]
  if (!v) return
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/products/${product.value.id}/variants/${variantId}`, {
      method: 'PUT',
      body: JSON.stringify({
        sku: v.sku,
        title: v.title,
        price_cents: inputToCents(v.priceBrl),
        compare_at_price_cents: v.compareBrl ? inputToCents(v.compareBrl) : 0,
        stock_quantity: Number(v.stock),
        weight_grams: Number(v.weight_grams),
        length_cm: Number(v.length_cm),
        width_cm: Number(v.width_cm),
        height_cm: Number(v.height_cm),
      }),
    })
    feedback.value = `SKU ${v.sku} atualizado.`
    await loadData()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function addVariant() {
  if (!product.value) return
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/products/${product.value.id}/variants`, {
      method: 'POST',
      body: JSON.stringify({
        sku: newVariant.sku,
        title: newVariant.title,
        price_cents: inputToCents(newVariant.priceBrl),
        compare_at_price_cents: newVariant.compareBrl ? inputToCents(newVariant.compareBrl) : null,
        stock_quantity: Number(newVariant.stock),
        weight_grams: Number(newVariant.weight_grams),
        length_cm: Number(newVariant.length_cm),
        width_cm: Number(newVariant.width_cm),
        height_cm: Number(newVariant.height_cm),
      }),
    })
    newVariant.sku = ''
    newVariant.title = ''
    newVariant.compareBrl = ''
    feedback.value = 'Novo SKU criado.'
    await loadData()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function deleteVariant(variantId: string) {
  if (!product.value || !confirm('Excluir este SKU?')) return
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/products/${product.value.id}/variants/${variantId}`, {
      method: 'DELETE',
    })
    feedback.value = 'SKU excluído.'
    await loadData()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function handleMediaSelected(asset: MediaAsset) {
  const target = pickerTarget.value
  pickerTarget.value = null
  if (!product.value || !target) return
  error.value = ''
  feedback.value = ''
  try {
    if (target.kind === 'product') {
      await apiRequest(`/api/v1/admin/products/${product.value.id}/images/attach`, {
        method: 'POST',
        body: JSON.stringify({
          media_id: asset.id,
          position: product.value.images.length,
        }),
      })
      feedback.value = 'Foto vinculada ao produto.'
    } else {
      await apiRequest(
        `/api/v1/admin/products/${product.value.id}/variants/${target.variantId}`,
        {
          method: 'PUT',
          body: JSON.stringify({ image_url: asset.url }),
        },
      )
      feedback.value = 'Foto da variação atualizada.'
    }
    await loadData()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function clearVariantImage(variantId: string) {
  if (!product.value) return
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/products/${product.value.id}/variants/${variantId}`, {
      method: 'PUT',
      body: JSON.stringify({ image_url: '' }),
    })
    feedback.value = 'Foto da variação removida.'
    await loadData()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function moveImage(index: number, delta: number) {
  if (!product.value) return
  const target = index + delta
  if (target < 0 || target >= product.value.images.length) return
  const ids = product.value.images.map((i) => i.id)
  const [moved] = ids.splice(index, 1)
  ids.splice(target, 0, moved)
  try {
    await apiRequest(`/api/v1/admin/products/${product.value.id}/images/reorder`, {
      method: 'PUT',
      body: JSON.stringify({ image_ids: ids }),
    })
    await loadData()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function deleteImage(imageId: string) {
  if (!product.value) return
  try {
    await apiRequest(`/api/v1/admin/products/${product.value.id}/images/${imageId}`, {
      method: 'DELETE',
    })
    await loadData()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function deleteProduct() {
  if (!product.value || !confirm(t('prod.confirmDelete'))) return
  try {
    await apiRequest(`/api/v1/admin/products/${product.value.id}`, { method: 'DELETE' })
    router.push('/products')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadData)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="ob-row" style="margin-bottom: 10px">
          <router-link to="/products" class="btn btn--ghost btn--sm" style="padding-left: 0">
            {{ t('common.back') }}
          </router-link>
          <span class="label">02 / EDITAR PRODUTO</span>
        </div>
        <h1 class="display display--md">{{ product ? product.title : '...' }}</h1>
      </div>

      <div v-if="product" class="ob-row">
        <span class="status" :class="{ 'status--on': product.status === 'active' }">
          {{ product.status }}
        </span>
        <button type="button" class="btn btn--ghost btn--sm" @click="deleteProduct">
          {{ t('common.delete') }}
        </button>
      </div>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">{{ t('common.sync') }}</span>
      <span>{{ feedback }}</span>
    </div>

    <div class="tabs" role="tablist">
      <button type="button" class="tab" :aria-selected="activeTab === 'general'" @click="activeTab = 'general'">
        Geral &amp; SEO
      </button>
      <button type="button" class="tab" :aria-selected="activeTab === 'variants'" @click="activeTab = 'variants'">
        Variações / SKUs ({{ product?.variants.length ?? 0 }})
      </button>
      <button type="button" class="tab" :aria-selected="activeTab === 'media'" @click="activeTab = 'media'">
        Fotos / Galeria ({{ product?.images.length ?? 0 }})
      </button>
    </div>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <!-- ABA 1: GERAL, SEO & COLEÇÕES -->
    <form v-else-if="product && activeTab === 'general'" class="bento" @submit.prevent="saveProduct">
      <section class="card col-8" style="display: grid; gap: 18px">
        <div class="card__head"><span>DADOS DO PRODUTO</span><span>01</span></div>

        <div class="ob-grid-2">
          <div class="field-wrap">
            <label class="label">Título</label>
            <input v-model="form.title" required class="field" />
          </div>
          <div class="field-wrap">
            <label class="label">Slug (URL)</label>
            <input v-model="form.slug" required class="field mono" />
          </div>
        </div>

        <div class="ob-grid-2">
          <div class="field-wrap">
            <label class="label">Marca (Brand)</label>
            <input v-model="form.brand" placeholder="Ex.: OxidStore" class="field" />
          </div>
          <div class="field-wrap">
            <label class="label">Status</label>
            <select v-model="form.status" class="field">
              <option value="active">active</option>
              <option value="draft">draft</option>
              <option value="archived">archived</option>
            </select>
          </div>
        </div>

        <div class="field-wrap">
          <label class="label">Descrição</label>
          <textarea
            v-model="form.description"
            rows="4"
            class="field"
            style="height: auto; padding: 12px 14px"
          ></textarea>
        </div>

        <div class="ob-grid-2" style="padding-top: 12px; border-top: 1px solid var(--color-hairline)">
          <div class="field-wrap">
            <label class="label">SEO Title</label>
            <input v-model="form.seo_title" class="field" />
          </div>
          <div class="field-wrap">
            <label class="label">SEO Description</label>
            <input v-model="form.seo_description" class="field" />
          </div>
        </div>

        <div>
          <button type="submit" :disabled="saving" class="btn btn--primary">
            {{ saving ? 'Salvando...' : 'Salvar Alterações' }}
          </button>
        </div>
      </section>

      <section class="card col-4" style="display: flex; flex-direction: column; gap: 14px">
        <div class="card__head"><span>COLEÇÕES / CATEGORIAS</span><span>02</span></div>
        <p v-if="allCollections.length === 0" class="muted" style="font-size: 13px">
          Nenhuma coleção criada. Crie em <router-link to="/collections" style="color: var(--color-white)">Coleções</router-link>.
        </p>
        <div v-else class="ob-row" style="flex-direction: column; align-items: stretch; gap: 8px">
          <button
            v-for="col in allCollections"
            :key="col.id"
            type="button"
            class="btn btn--sm"
            :class="{ 'btn--primary': form.collection_ids.includes(col.id) }"
            style="justify-content: space-between"
            @click="toggleCollection(col.id)"
          >
            <span>{{ col.name }}</span>
            <span class="mono">{{ form.collection_ids.includes(col.id) ? '✓' : '+' }}</span>
          </button>
        </div>
      </section>
    </form>

    <!-- ABA 2: VARIAÇÕES / SKUS -->
    <div v-else-if="product && activeTab === 'variants'" class="ob-page">
      <section v-for="v in product.variants" :key="v.id" class="card" style="display: grid; gap: 16px">
        <div class="card__head">
          <div class="ob-row">
            <div v-if="v.image_url" style="position: relative; display: inline-block">
              <img :src="v.image_url" alt="" class="ob-thumb" style="width: 44px; height: 44px" />
              <button
                type="button"
                title="Remover foto da variação"
                style="
                  position: absolute;
                  top: -6px;
                  right: -6px;
                  width: 18px;
                  height: 18px;
                  border: 1px solid var(--color-hairline-strong);
                  background: var(--color-canvas);
                  color: var(--color-white);
                  font: 10px var(--font-mono);
                  cursor: pointer;
                  display: grid;
                  place-items: center;
                "
                @click="clearVariantImage(v.id)"
              >
                ×
              </button>
            </div>
            <span class="mono" style="color: var(--color-white)">{{ v.sku }}</span>
            <span class="tag">{{ formatCents(v.price_cents) }}</span>
            <span v-if="v.compare_at_price_cents" class="muted" style="text-decoration: line-through; font-size: 13px">
              {{ formatCents(v.compare_at_price_cents) }}
            </span>
          </div>
          <div class="ob-row">
            <span class="label">DISP: {{ v.available_stock }} · RES: {{ v.reserved_quantity }}</span>
            <button
              type="button"
              class="btn btn--sm"
              @click="pickerTarget = { kind: 'variant', variantId: v.id }"
            >
              {{ v.image_url ? 'Trocar Foto' : '+ Foto SKU' }}
            </button>
            <button type="button" class="btn btn--ghost btn--sm" @click="deleteVariant(v.id)">
              Excluir SKU
            </button>
          </div>
        </div>

        <form v-if="variantEdits[v.id]" style="display: grid; gap: 12px" @submit.prevent="saveVariant(v.id)">
          <div class="ob-grid-5">
            <div class="field-wrap">
              <label class="label">SKU</label>
              <input v-model="variantEdits[v.id].sku" required class="field mono" />
            </div>
            <div class="field-wrap">
              <label class="label">Título</label>
              <input v-model="variantEdits[v.id].title" required class="field" />
            </div>
            <div class="field-wrap">
              <label class="label">Preço (R$)</label>
              <input v-model="variantEdits[v.id].priceBrl" required class="field mono" />
            </div>
            <div class="field-wrap">
              <label class="label">Preço "De" (R$)</label>
              <input v-model="variantEdits[v.id].compareBrl" placeholder="Opcional" class="field mono" />
            </div>
            <div class="field-wrap">
              <label class="label">Estoque Total</label>
              <input v-model.number="variantEdits[v.id].stock" type="number" min="0" required class="field mono" />
            </div>
          </div>

          <div class="ob-grid-5" style="align-items: end">
            <div class="field-wrap">
              <label class="label">Peso (g)</label>
              <input v-model.number="variantEdits[v.id].weight_grams" type="number" min="0" class="field mono" />
            </div>
            <div class="field-wrap">
              <label class="label">Comp (cm)</label>
              <input v-model.number="variantEdits[v.id].length_cm" type="number" min="0" class="field mono" />
            </div>
            <div class="field-wrap">
              <label class="label">Larg (cm)</label>
              <input v-model.number="variantEdits[v.id].width_cm" type="number" min="0" class="field mono" />
            </div>
            <div class="field-wrap">
              <label class="label">Alt (cm)</label>
              <input v-model.number="variantEdits[v.id].height_cm" type="number" min="0" class="field mono" />
            </div>
            <button type="submit" class="btn">Salvar SKU</button>
          </div>
        </form>
      </section>

      <section class="card">
        <div class="card__head"><span>ADICIONAR NOVO SKU</span><span>+</span></div>
        <form style="display: grid; gap: 12px" @submit.prevent="addVariant">
          <div class="ob-grid-5">
            <input v-model="newVariant.sku" required placeholder="SKU (OXID-G)" class="field mono" />
            <input v-model="newVariant.title" required placeholder="Título (Preta G)" class="field" />
            <input v-model="newVariant.priceBrl" required placeholder="Preço R$ (129.90)" class="field mono" />
            <input v-model="newVariant.compareBrl" placeholder="Preço De R$" class="field mono" />
            <input v-model.number="newVariant.stock" type="number" min="0" required placeholder="Estoque" class="field mono" />
          </div>
          <div class="ob-grid-5">
            <input v-model.number="newVariant.weight_grams" type="number" min="0" placeholder="Peso (g)" class="field mono" />
            <input v-model.number="newVariant.length_cm" type="number" min="0" placeholder="Comp (cm)" class="field mono" />
            <input v-model.number="newVariant.width_cm" type="number" min="0" placeholder="Larg (cm)" class="field mono" />
            <input v-model.number="newVariant.height_cm" type="number" min="0" placeholder="Alt (cm)" class="field mono" />
            <button type="submit" class="btn btn--primary">+ Adicionar SKU</button>
          </div>
        </form>
      </section>
    </div>

    <!-- ABA 3: FOTOS & REORDENAÇÃO -->
    <div v-else-if="product && activeTab === 'media'" class="ob-page">
      <div class="ob-row" style="justify-content: space-between">
        <span class="muted">A primeira foto da lista é usada como capa na vitrine.</span>
        <button type="button" class="btn btn--primary" @click="pickerTarget = { kind: 'product' }">
          + Adicionar Foto da Galeria
        </button>
      </div>

      <section v-if="product.images.length === 0" class="card ob-ma">
        <span class="label">NENHUMA FOTO VINCULADA</span>
      </section>

      <div v-else class="bento">
        <article
          v-for="(img, idx) in product.images"
          :key="img.id"
          class="card col-4"
          style="padding: 16px; display: grid; gap: 12px"
        >
          <div style="aspect-ratio: 4 / 3; overflow: hidden; border: 1px solid var(--color-hairline); background: var(--color-surface2)">
            <img :src="img.url" alt="" style="width: 100%; height: 100%; object-fit: cover" />
          </div>
          <div class="ob-row" style="justify-content: space-between">
            <span class="tag" :class="{ 'tag--primary': idx === 0 }">
              {{ idx === 0 ? 'CAPA' : `#${idx + 1}` }}
            </span>
            <div class="ob-row" style="gap: 6px">
              <button type="button" class="btn btn--sm" :disabled="idx === 0" @click="moveImage(idx, -1)">←</button>
              <button type="button" class="btn btn--sm" :disabled="idx === product.images.length - 1" @click="moveImage(idx, 1)">→</button>
              <button type="button" class="btn btn--ghost btn--sm" @click="deleteImage(img.id)">×</button>
            </div>
          </div>
        </article>
      </div>
    </div>

    <MediaPickerModal
      v-if="pickerTarget"
      @select="handleMediaSelected"
      @close="pickerTarget = null"
    />
  </div>
</template>
