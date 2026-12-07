<script setup lang="ts">
import { computed } from 'vue'
import { favorites, toggleFavorite } from '../lib/saved'

const props = defineProps<{ slug: string; title: string }>()
const saved = computed(() => favorites.value.includes(props.slug))
</script>

<template>
  <button
    type="button"
    class="w-9 h-9 shrink-0 rounded-full border bg-white/95 flex items-center justify-center cursor-pointer transition-colors"
    :class="saved ? 'border-red-700 text-red-700' : 'border-stone-200 text-stone-500 hover:text-stone-900 hover:border-stone-400'"
    :aria-pressed="saved"
    :aria-label="saved ? `Remover ${title} dos favoritos` : `Salvar ${title} nos favoritos`"
    @click.prevent.stop="toggleFavorite(slug)"
  >
    <svg class="w-4 h-4" viewBox="0 0 24 24" :fill="saved ? 'currentColor' : 'none'" stroke="currentColor" stroke-width="2" aria-hidden="true">
      <path d="M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.500 3c-1.8 0-3 .5-4.500 2-1.500-1.500-2.700-2-4.500-2A5.500 5.500 0 0 0 2 8.500c0 2.300 1.500 4 3 5.500l7 7Z" />
    </svg>
  </button>
</template>
