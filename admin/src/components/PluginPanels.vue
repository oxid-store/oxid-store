<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { apiRequest } from '../lib/api'
import { t } from '../lib/i18n'

type Block =
  | { type: 'text'; text: string }
  | { type: 'notice'; tone: 'info' | 'warn' | 'ok'; text: string }
  | { type: 'stats'; items: { label: string; value: string }[] }
  | { type: 'table'; columns: string[]; rows: string[][] }

interface Panel {
  plugin_slug: string
  plugin_name: string
  title: string
  blocks: Block[]
  error: string | null
}

const props = defineProps<{ slotName: string; contextId: string }>()
const panels = ref<Panel[]>([])

async function load() {
  try {
    panels.value = await apiRequest<Panel[]>(`/api/v1/admin/customers/${props.contextId}/panels`)
  } catch {
    panels.value = []
  }
}

onMounted(load)
watch(() => props.contextId, load)
</script>

<template>
  <section
    v-for="panel in panels"
    :key="`${panel.plugin_slug}:${panel.title}`"
    class="card col-12"
    :data-slot="slotName"
  >
    <div class="card__head">
      <span>{{ panel.title }}</span>
      <span>{{ t('panels.by', { name: panel.plugin_name }) }}</span>
    </div>

    <p v-if="panel.error" class="muted">{{ panel.error }}</p>

    <template v-else>
      <template v-for="(block, i) in panel.blocks" :key="i">
        <p v-if="block.type === 'text'" style="margin: 0 0 12px; white-space: pre-wrap">{{ block.text }}</p>

        <p
          v-else-if="block.type === 'notice'"
          class="panel-notice"
          :class="`panel-notice--${block.tone}`"
        >{{ block.text }}</p>

        <ul v-else-if="block.type === 'stats'" class="list" style="margin-bottom: 12px">
          <li v-for="(item, j) in block.items" :key="j">
            <span class="muted">{{ item.label }}</span><span class="mono">{{ item.value }}</span>
          </li>
        </ul>

        <div v-else-if="block.type === 'table'" style="overflow-x: auto; margin-bottom: 12px">
          <table class="table">
            <thead>
              <tr><th v-for="(col, j) in block.columns" :key="j">{{ col }}</th></tr>
            </thead>
            <tbody>
              <tr v-for="(row, r) in block.rows" :key="r">
                <td v-for="(cell, c) in row" :key="c">{{ cell }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </template>
    </template>
  </section>
</template>

<style scoped>
.panel-notice {
  margin: 0 0 12px;
  padding: 10px 12px;
  border: 1px solid var(--color-hairline-strong);
  border-left-width: 3px;
  font-size: 13px;
}
.panel-notice--warn { border-left-color: var(--color-primary); }
.panel-notice--ok { border-left-color: #4ade80; }
</style>
