<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import TextBlocks from '../components/TextBlocks.vue'
import { storeSettings } from '../lib/api'
import { textBlocks } from '../lib/privacy'
import { loadThemePages, themePages } from '../lib/theme'
import NotFoundView from './NotFoundView.vue'

const route = useRoute()
const loading = ref(true)
const originalTitle = document.title

const page = computed(() => themePages.value.find((p) => p.path === route.path.replace(/\/$/, '')))
const blocks = computed(() => textBlocks(page.value?.content ?? ''))

/** Cada `## ` abre uma seção; o que vem antes do primeiro é a introdução. */
const sections = computed(() => {
  const intro: ReturnType<typeof textBlocks> = []
  const list: { title: string; blocks: ReturnType<typeof textBlocks> }[] = []
  for (const block of blocks.value) {
    if (block.kind === 'heading') list.push({ title: block.lines[0] ?? '', blocks: [] })
    else (list[list.length - 1]?.blocks ?? intro).push(block)
  }
  return { intro, list }
})

watch(
  () => route.path,
  async () => {
    await loadThemePages()
    loading.value = false
  },
  { immediate: true },
)

watch(page, (value) => {
  document.title = value ? `${value.title} · ${storeSettings.value?.store_name ?? ''}` : originalTitle
})
onBeforeUnmount(() => (document.title = originalTitle))
</script>

<template>
  <p v-if="loading" class="text-sm text-stone-500">Carregando...</p>
  <NotFoundView v-else-if="!page" />

  <article v-else-if="page.layout === 'story'" class="space-y-16">
    <header class="relative rounded-3xl overflow-hidden bg-stone-900 text-stone-900 min-h-[360px] flex items-end">
      <img src="/banners/editorial-curation.jpg" alt="" class="absolute inset-0 w-full h-full object-cover opacity-70" />
      <div class="absolute inset-0 bg-gradient-to-t from-stone-950/90 to-transparent" />
      <div class="relative p-8 sm:p-12 max-w-2xl space-y-4">
        <h1 class="text-4xl sm:text-6xl font-bold tracking-tight">{{ page.title }}</h1>
        <TextBlocks :blocks="sections.intro" class="text-stone-200 text-lg" />
      </div>
    </header>
    <section v-for="section in sections.list" :key="section.title" class="grid md:grid-cols-12 gap-4 md:gap-10 border-t border-stone-200 pt-8">
      <h2 class="md:col-span-4 text-2xl font-bold tracking-tight text-stone-900">{{ section.title }}</h2>
      <TextBlocks :blocks="section.blocks" class="md:col-span-8 max-w-2xl text-stone-700" />
    </section>
    <router-link to="/catalog" class="inline-block rounded-xl bg-red-700 text-on-primary px-6 py-3 text-sm font-semibold">Ver o catálogo</router-link>
  </article>

  <article v-else class="max-w-3xl mx-auto space-y-6 text-stone-700">
    <h1 class="text-3xl sm:text-4xl font-bold tracking-tight text-stone-900">{{ page.title }}</h1>

    <template v-if="page.layout === 'faq'">
      <TextBlocks :blocks="sections.intro" />
      <div class="rounded-2xl bg-white border border-stone-200 divide-y divide-stone-100">
        <details v-for="section in sections.list" :key="section.title" class="p-5">
          <summary class="cursor-pointer font-semibold text-stone-900">{{ section.title }}</summary>
          <TextBlocks :blocks="section.blocks" class="pt-3" />
        </details>
      </div>
    </template>

    <TextBlocks v-else :blocks="blocks" />

    <div v-if="page.layout === 'contact'" class="grid sm:grid-cols-2 gap-4">
      <div v-if="storeSettings?.support_email" class="rounded-2xl bg-white border border-stone-200 p-6 space-y-2">
        <h2 class="font-semibold text-stone-900">E-mail</h2>
        <a :href="`mailto:${storeSettings.support_email}`" class="text-sm underline underline-offset-4 break-all">{{ storeSettings.support_email }}</a>
      </div>
      <div class="rounded-2xl bg-white border border-stone-200 p-6 space-y-2">
        <h2 class="font-semibold text-stone-900">Sobre um pedido</h2>
        <router-link to="/account" class="text-sm underline underline-offset-4">Abrir meus pedidos</router-link>
      </div>
    </div>
  </article>
</template>
