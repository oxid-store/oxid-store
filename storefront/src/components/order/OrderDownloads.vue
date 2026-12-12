<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { api } from '../../lib/api'

interface DownloadItem {
  grant_id: string
  file_name: string
  size_bytes: number
  downloads_left: number
  max_downloads: number
  revoked: boolean
  url: string | null
}

const props = defineProps<{ orderId: string; status: string }>()
const items = ref<DownloadItem[]>([])
const failed = ref(false)

function size(bytes: number): string {
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`
  return `${(bytes / 1024 / 1024 / 1024).toFixed(2)} GB`
}

async function load() {
  failed.value = false
  try {
    items.value = await api<DownloadItem[]>(`/api/v1/storefront/orders/${props.orderId}/downloads`)
  } catch {
    failed.value = true
  }
}

onMounted(load)
// Payment confirmed or refunded: ask again.
watch(() => props.status, load)
</script>

<template>
  <section v-if="items.length > 0" class="bg-white rounded-3xl border border-stone-200 p-6 space-y-3">
    <h2 class="text-sm font-mono uppercase tracking-wider text-stone-400">Seus downloads</h2>
    <p v-if="status === 'pending_payment'" class="text-sm text-stone-600">
      Os arquivos ficam disponíveis assim que o pagamento for confirmado.
    </p>
    <ul class="divide-y divide-stone-100">
      <li v-for="d in items" :key="d.grant_id" class="py-3 flex flex-wrap items-center justify-between gap-3">
        <div class="min-w-0">
          <div class="text-sm text-stone-900 break-all">{{ d.file_name }}</div>
          <div class="text-xs text-stone-500 font-mono">
            {{ size(d.size_bytes) }} · {{ d.downloads_left }} de {{ d.max_downloads }} downloads restantes
          </div>
        </div>
        <a
          v-if="d.url && d.downloads_left > 0"
          :href="d.url"
          class="rounded-xl bg-red-700 text-on-primary px-5 py-2.5 text-sm font-semibold"
        >
          Baixar
        </a>
        <span v-else-if="d.revoked || status === 'canceled'" class="text-xs text-stone-500">Acesso encerrado</span>
        <span v-else-if="d.downloads_left === 0" class="text-xs text-stone-500">
          Limite atingido. Fale com a loja pelo chat do pedido.
        </span>
        <span v-else class="text-xs text-stone-500">Aguardando pagamento</span>
      </li>
    </ul>
    <p v-if="failed" class="text-xs text-red-400">Não foi possível carregar os downloads.</p>
  </section>
</template>
