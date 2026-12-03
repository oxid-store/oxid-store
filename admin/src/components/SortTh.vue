<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../lib/i18n'

const props = defineProps<{
  label: string
  column: string
  sort: string
  order: 'asc' | 'desc'
  num?: boolean
}>()
defineEmits<{ (e: 'sort', column: string): void }>()

const active = computed(() => props.sort === props.column)
const ariaSort = computed(() => (active.value ? (props.order === 'asc' ? 'ascending' : 'descending') : 'none'))
</script>

<template>
  <th :aria-sort="ariaSort" :class="{ num }">
    <button type="button" class="sorth" :class="{ 'sorth--on': active }" :title="t('sort.by', { column: label })" @click="$emit('sort', column)">
      <span>{{ label }}</span>
      <span class="sorth__ind" aria-hidden="true">{{ active ? (order === 'asc' ? '▲' : '▼') : '↕' }}</span>
    </button>
  </th>
</template>

<style scoped>
.sorth { all: unset; display: inline-flex; align-items: center; gap: 6px; cursor: pointer; color: inherit; font: inherit; letter-spacing: inherit; text-transform: inherit; }
.sorth:hover, .sorth--on { color: var(--color-white); }
.sorth:focus-visible { outline: 2px solid var(--color-primary); outline-offset: 2px; }
.sorth__ind { font-size: 10px; opacity: 0.45; }
.sorth--on .sorth__ind { opacity: 1; color: var(--color-primary); }
</style>
