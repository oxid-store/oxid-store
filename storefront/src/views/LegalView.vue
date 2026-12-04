<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import TextBlocks from '../components/TextBlocks.vue'
import { legalPage, textBlocks, type LegalPage } from '../lib/privacy'

const route = useRoute()
const page = ref<LegalPage | null>(null)
const loading = ref(true)
const blocks = computed(() => textBlocks(page.value?.content ?? ''))

watch(
  () => route.name,
  async (name) => {
    loading.value = true
    page.value = await legalPage(String(name)).catch(() => null)
    loading.value = false
  },
  { immediate: true },
)
</script>

<template>
  <article class="max-w-3xl mx-auto space-y-5 text-stone-700">
    <p v-if="loading" class="text-sm">Carregando...</p>
    <template v-else-if="page">
      <h1 class="text-3xl font-bold tracking-tight text-stone-900">{{ page.title }}</h1>
      <TextBlocks :blocks="blocks" />
    </template>
    <p v-else class="text-sm">Esta página ainda não foi publicada pela loja.</p>
  </article>
</template>
