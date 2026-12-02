<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { apiRequest, formatCents, type MediaAsset, type Paginated, type ProductDetail } from '../lib/api'
import { t } from '../lib/i18n'
import MediaPickerModal from '../components/MediaPickerModal.vue'

const products = ref<ProductDetail[]>([])
const loading = ref(true)
const error = ref('')
const feedback = ref('')
const pickerProductId = ref<string | null>(null)

const newProduct = reactive({
  title: '',
  description: '',
  status: 'active' as 'draft' | 'active' | 'archived',
})

const variantForms = reactive<Record<string, { sku: string; title: string; priceBrl: string; stock: number }>>({})

async function loadProducts() {
  loading.value = true
  error.value = ''
  try {
    const res = await apiRequest<Paginated<ProductDetail>>('/api/v1/admin/products?per_page=50')
    products.value = res.items
    for (const p of res.items) {
      if (!variantForms[p.id]) {
        variantForms[p.id] = { sku: '', title: '', priceBrl: '99.90', stock: 10 }
      }
    }
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function createProduct() {
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest('/api/v1/admin/products', {
      method: 'POST',
      body: JSON.stringify({
        title: newProduct.title,
        description: newProduct.description || null,
        status: newProduct.status,
      }),
    })
    newProduct.title = ''
    newProduct.description = ''
    feedback.value = t('prod.created')
    await loadProducts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function createVariant(productId: string) {
  const form = variantForms[productId]
  if (!form) return
  error.value = ''
  feedback.value = ''
  const priceCents = Math.round(Number(form.priceBrl.replace(',', '.')) * 100)
  try {
    await apiRequest(`/api/v1/admin/products/${productId}/variants`, {
      method: 'POST',
      body: JSON.stringify({
        sku: form.sku,
        title: form.title,
        price_cents: priceCents,
        stock_quantity: Number(form.stock),
      }),
    })
    form.sku = ''
    form.title = ''
    feedback.value = t('prod.skuAdded')
    await loadProducts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function handleMediaSelected(asset: MediaAsset) {
  const productId = pickerProductId.value
  pickerProductId.value = null
  if (!productId) return

  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/products/${productId}/images/attach`, {
      method: 'POST',
      body: JSON.stringify({ media_id: asset.id }),
    })
    feedback.value = t('media.attached')
    await loadProducts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function deleteImage(productId: string, imageId: string) {
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest(`/api/v1/admin/products/${productId}/images/${imageId}`, { method: 'DELETE' })
    await loadProducts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function deleteProduct(productId: string) {
  if (!confirm(t('prod.confirmDelete'))) return
  try {
    await apiRequest(`/api/v1/admin/products/${productId}`, { method: 'DELETE' })
    feedback.value = t('prod.deleted')
    await loadProducts()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadProducts)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">{{ t('prod.eyebrow') }}</div>
        <h1 class="display display--md">{{ t('prod.title') }}</h1>
      </div>
      <span class="label mono">{{ products.length }} {{ t('common.items') }}</span>
    </header>

    <div v-if="error" class="toast">
      <span class="toast__key">{{ t('common.error') }}</span>
      <span>{{ error }}</span>
    </div>
    <div v-if="feedback" class="toast">
      <span class="toast__key">{{ t('common.sync') }}</span>
      <span>{{ feedback }}</span>
    </div>

    <section class="card">
      <div class="card__head"><span>{{ t('prod.newCard') }}</span><span>01</span></div>
      <form class="ob-grid-4" style="align-items: end" @submit.prevent="createProduct">
        <div class="field-wrap" style="grid-column: span 2">
          <label class="label" for="prod-title">{{ t('prod.fieldTitle') }}</label>
          <input
            id="prod-title"
            v-model="newProduct.title"
            required
            :placeholder="t('prod.placeholderTitle')"
            class="field"
          />
        </div>

        <div class="field-wrap">
          <label class="label" for="prod-status">{{ t('prod.fieldStatus') }}</label>
          <select id="prod-status" v-model="newProduct.status" class="field">
            <option value="active">active</option>
            <option value="draft">draft</option>
            <option value="archived">archived</option>
          </select>
        </div>

        <button type="submit" class="btn btn--primary">{{ t('prod.createBtn') }}</button>
      </form>
    </section>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <template v-else>
      <section v-for="(product, idx) in products" :key="product.id" class="card">
        <div class="card__head">
          <div class="ob-row">
            <span class="mono">{{ String(idx + 1).padStart(2, '0') }}</span>
            <span class="status" :class="{ 'status--on': product.status === 'active' }">
              {{ product.status }}
            </span>
            <span class="tag">{{ product.slug }}</span>
          </div>

          <div class="ob-row">
            <router-link :to="`/products/${product.id}`" class="btn btn--sm">
              Editar →
            </router-link>
            <button type="button" class="btn btn--sm" @click="pickerProductId = product.id">
              {{ t('prod.addImage') }}
            </button>
            <button type="button" class="btn btn--ghost btn--sm" @click="deleteProduct(product.id)">
              {{ t('common.delete') }}
            </button>
          </div>
        </div>

        <h2 style="margin: 0 0 14px; font-size: 22px; font-weight: 500">{{ product.title }}</h2>

        <div v-if="product.images.length > 0" class="ob-row" style="margin-bottom: 18px">
          <div v-for="img in product.images" :key="img.id" style="position: relative; display: inline-block">
            <img :src="img.url" alt="" class="ob-thumb" />
            <button
              type="button"
              :title="t('common.delete')"
              style="
                position: absolute;
                top: -6px;
                right: -6px;
                width: 20px;
                height: 20px;
                border: 1px solid var(--color-hairline-strong);
                background: var(--color-canvas);
                color: var(--color-white);
                font: 11px var(--font-mono);
                cursor: pointer;
                display: grid;
                place-items: center;
              "
              @click="deleteImage(product.id, img.id)"
            >
              ×
            </button>
          </div>
        </div>

        <table class="table" style="margin-bottom: 20px">
          <thead>
            <tr>
              <th>{{ t('prod.colSku') }}</th>
              <th>{{ t('prod.colVariant') }}</th>
              <th class="num">{{ t('prod.colPrice') }}</th>
              <th class="num">{{ t('prod.colStock') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="v in product.variants" :key="v.id">
              <td class="mono">{{ v.sku }}</td>
              <td>{{ v.title }}</td>
              <td class="num">{{ formatCents(v.price_cents) }}</td>
              <td class="num muted">
                {{ v.stock_quantity }} ({{ v.available_stock }} / {{ v.reserved_quantity }})
              </td>
            </tr>
            <tr v-if="product.variants.length === 0">
              <td colspan="4" class="muted">{{ t('prod.noVariants') }}</td>
            </tr>
          </tbody>
        </table>

        <form
          v-if="variantForms[product.id]"
          class="ob-grid-5"
          @submit.prevent="createVariant(product.id)"
        >
          <input v-model="variantForms[product.id].sku" required :placeholder="t('prod.placeholderSku')" class="field" />
          <input v-model="variantForms[product.id].title" required :placeholder="t('prod.placeholderVariant')" class="field" />
          <input v-model="variantForms[product.id].priceBrl" required :placeholder="t('prod.placeholderPrice')" class="field" />
          <input v-model.number="variantForms[product.id].stock" type="number" min="0" required :placeholder="t('prod.placeholderStock')" class="field" />
          <button type="submit" class="btn">{{ t('prod.addSku') }}</button>
        </form>
      </section>
    </template>

    <div class="cross">+ + + + + + + + + + + +</div>

    <MediaPickerModal
      v-if="pickerProductId"
      @select="handleMediaSelected"
      @close="pickerProductId = null"
    />
  </div>
</template>
