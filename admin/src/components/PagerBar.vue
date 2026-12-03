<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../lib/i18n'

const props = defineProps<{ page: number; perPage: number; total: number }>()
const emit = defineEmits<{ (e: 'update:page', page: number): void }>()

const pages = computed(() => Math.max(1, Math.ceil(props.total / props.perPage)))
const from = computed(() => (props.total === 0 ? 0 : (props.page - 1) * props.perPage + 1))
const to = computed(() => Math.min(props.total, props.page * props.perPage))
</script>

<template>
  <nav v-if="total > 0" class="pager" :aria-label="t('pager.aria')">
    <span class="muted mono pager__range">{{ t('pager.range', { from, to, total }) }}</span>
    <div class="pager__ctrl">
      <button type="button" class="btn btn--sm" :disabled="page <= 1" @click="emit('update:page', page - 1)">
        {{ t('pager.prev') }}
      </button>
      <span class="mono pager__page" aria-current="page">{{ page }} / {{ pages }}</span>
      <button type="button" class="btn btn--sm" :disabled="page >= pages" @click="emit('update:page', page + 1)">
        {{ t('pager.next') }}
      </button>
    </div>
  </nav>
</template>

<style scoped>
.pager { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px; margin-top: 16px; }
.pager__ctrl { display: flex; align-items: center; gap: 12px; }
.pager__range, .pager__page { font-size: 12px; }
</style>
