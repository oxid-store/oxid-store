<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue'
import { apiRequest, type CollectionModel } from '../lib/api'
import { t } from '../lib/i18n'

const collections = ref<CollectionModel[]>([])
const loading = ref(true)
const error = ref('')
const feedback = ref('')

const form = reactive({
  name: '',
  description: '',
  position: 0,
})

async function loadCollections() {
  loading.value = true
  error.value = ''
  try {
    collections.value = await apiRequest<CollectionModel[]>('/api/v1/admin/collections')
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  } finally {
    loading.value = false
  }
}

async function createCollection() {
  error.value = ''
  feedback.value = ''
  try {
    await apiRequest('/api/v1/admin/collections', {
      method: 'POST',
      body: JSON.stringify({
        name: form.name,
        description: form.description || null,
        position: Number(form.position),
      }),
    })
    form.name = ''
    form.description = ''
    feedback.value = 'Coleção criada com sucesso.'
    await loadCollections()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

async function removeCollection(col: CollectionModel) {
  if (!confirm(`Excluir coleção "${col.name}"?`)) return
  try {
    await apiRequest(`/api/v1/admin/collections/${col.id}`, { method: 'DELETE' })
    feedback.value = 'Coleção excluída.'
    await loadCollections()
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Error'
  }
}

onMounted(loadCollections)
</script>

<template>
  <div class="ob-page enter">
    <header class="ob-header">
      <div>
        <div class="label" style="margin-bottom: 8px">03 / CATEGORIAS &amp; COLEÇÕES</div>
        <h1 class="display display--md">{{ t('nav.collections') }}</h1>
      </div>
      <span class="label mono">{{ collections.length }} {{ t('common.items') }}</span>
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
      <div class="card__head"><span>NOVA COLEÇÃO</span><span>01</span></div>
      <form class="ob-grid-4" style="align-items: end" @submit.prevent="createCollection">
        <div class="field-wrap">
          <label class="label">Nome</label>
          <input v-model="form.name" required placeholder="Ex.: Camisetas" class="field" />
        </div>
        <div class="field-wrap">
          <label class="label">Descrição</label>
          <input v-model="form.description" placeholder="Opcional" class="field" />
        </div>
        <div class="field-wrap">
          <label class="label">Posição</label>
          <input v-model.number="form.position" type="number" class="field mono" />
        </div>
        <button type="submit" class="btn btn--primary">+ Criar Coleção</button>
      </form>
    </section>

    <div v-if="loading" class="card">
      <div class="loader"><i></i><i></i><i></i><i></i><i></i><i></i></div>
    </div>

    <section v-else class="card">
      <div class="card__head"><span>COLEÇÕES CADASTRADAS</span><span>02</span></div>
      <p v-if="collections.length === 0" class="muted">Nenhuma coleção cadastrada ainda.</p>
      <table v-else class="table">
        <thead>
          <tr>
            <th>Nome</th>
            <th>Slug</th>
            <th>Descrição</th>
            <th class="num">Ações</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="col in collections" :key="col.id">
            <td>{{ col.name }}</td>
            <td class="mono muted">{{ col.slug }}</td>
            <td class="muted">{{ col.description || '—' }}</td>
            <td class="num">
              <button type="button" class="btn btn--ghost btn--sm" @click="removeCollection(col)">
                {{ t('common.delete') }}
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </section>

    <div class="cross">+ + + + + + + + + + + +</div>
  </div>
</template>
