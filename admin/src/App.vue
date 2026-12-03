<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { clearToken } from './lib/api'
import { AVAILABLE_LOCALES, currentLocale, setLocale, t } from './lib/i18n'
import { awaitingCount, refreshAwaitingCount } from './composables/useInbox'

const RAIL_COLLAPSED_KEY = 'oxidstore_rail_collapsed'
const GROUPS_COLLAPSED_KEY = 'oxidstore_groups_collapsed'

const route = useRoute()
const router = useRouter()

const isPublic = computed(() => Boolean(route.meta.public))
const storeUrl = import.meta.env.VITE_STOREFRONT_URL || '/'

const railCollapsed = ref(localStorage.getItem(RAIL_COLLAPSED_KEY) === '1')

function loadCollapsedGroups(): Record<string, boolean> {
  try {
    return JSON.parse(localStorage.getItem(GROUPS_COLLAPSED_KEY) || '{}')
  } catch {
    return {}
  }
}

const collapsedGroups = reactive<Record<string, boolean>>(loadCollapsedGroups())

let inboxTimer: ReturnType<typeof setInterval>
function pollInbox() {
  if (!isPublic.value && !document.hidden) refreshAwaitingCount()
}
watch(() => route.path, pollInbox)
onMounted(() => {
  inboxTimer = setInterval(pollInbox, 30000)
})
onBeforeUnmount(() => clearInterval(inboxTimer))

function toggleRail() {
  railCollapsed.value = !railCollapsed.value
  localStorage.setItem(RAIL_COLLAPSED_KEY, railCollapsed.value ? '1' : '0')
}

function toggleGroup(key: string) {
  collapsedGroups[key] = !collapsedGroups[key]
  localStorage.setItem(GROUPS_COLLAPSED_KEY, JSON.stringify(collapsedGroups))
}

const navGroups = computed(() => [
  {
    key: 'overview',
    title: t('nav.group.overview'),
    items: [{ to: '/', label: t('nav.dashboard') }],
  },
  {
    key: 'catalog',
    title: t('nav.group.catalog'),
    items: [
      { to: '/products', label: t('nav.products') },
      { to: '/collections', label: t('nav.collections') },
      { to: '/manufacturers', label: t('nav.manufacturers') },
      { to: '/media', label: t('nav.media') },
    ],
  },
  {
    key: 'sales',
    title: t('nav.group.sales'),
    items: [
      { to: '/orders', label: t('nav.orders') },
      { to: '/messages', label: t('nav.messages'), badge: awaitingCount.value },
      { to: '/customers', label: t('nav.customers') },
      { to: '/discounts', label: t('nav.discounts') },
    ],
  },
  {
    key: 'system',
    title: t('nav.group.system'),
    items: [
      { to: '/storefront', label: t('nav.storefront') },
      { to: '/plugins', label: t('nav.plugins') },
      { to: '/webhooks', label: t('nav.webhooks') },
      { to: '/ai', label: t('nav.ai') },
      { to: '/audit-logs', label: t('nav.auditLogs') },
      { to: '/settings', label: t('nav.settings') },
    ],
  },
])

function isActive(to: string): boolean {
  if (to === '/') return route.path === '/'
  return route.path === to || route.path.startsWith(`${to}/`)
}

function logout() {
  clearToken()
  router.push('/login')
}
</script>

<template>
  <div v-if="isPublic">
    <router-view />
  </div>

  <div v-else class="ob-shell" :class="{ 'ob-shell--collapsed': railCollapsed }">
    <aside class="ob-rail">
      <div>
        <div class="ob-brand">
          <div class="ob-row" style="justify-content: space-between; flex-wrap: nowrap">
            <div class="ob-brand__title dot-end">
              {{ railCollapsed ? 'OX' : 'OxidStore' }}
            </div>
            <button
              type="button"
              class="ob-collapse-btn"
              :title="railCollapsed ? t('nav.expand') : t('nav.collapse')"
              :aria-label="railCollapsed ? t('nav.expand') : t('nav.collapse')"
              :aria-expanded="!railCollapsed"
              @click="toggleRail"
            >
              <span aria-hidden="true">{{ railCollapsed ? '»' : '«' }}</span>
            </button>
          </div>
          <a
            v-if="!railCollapsed"
            :href="storeUrl"
            target="_blank"
            rel="noopener noreferrer"
            class="ob-store-link"
          >
            {{ t('nav.viewStore') }}
          </a>
        </div>

        <nav class="ob-nav" :aria-label="t('nav.aria')">
          <div v-for="group in navGroups" :key="group.key" class="ob-nav__group">
            <button
              v-if="!railCollapsed"
              type="button"
              class="ob-nav__group-title"
              :aria-expanded="!collapsedGroups[group.key]"
              @click="toggleGroup(group.key)"
            >
              <span>{{ group.title }}</span>
              <span aria-hidden="true">{{ collapsedGroups[group.key] ? '[+]' : '[-]' }}</span>
            </button>

            <template v-if="railCollapsed || !collapsedGroups[group.key]">
              <router-link
                v-for="item in group.items"
                :key="item.to"
                :to="item.to"
                :title="item.label"
                :aria-label="railCollapsed ? item.label : undefined"
                class="ob-nav__item"
                :class="{ 'ob-nav__item--active': isActive(item.to) }"
                :style="railCollapsed ? 'justify-content: center; padding: 0' : ''"
              >
                <span v-if="!railCollapsed">{{ item.label }}</span>
                <span v-if="'badge' in item && item.badge" class="nav-badge" :class="{ 'nav-badge--rail': railCollapsed }">
                  {{ item.badge }}
                </span>
                <span v-if="railCollapsed" class="ob-nav__idx" aria-hidden="true">{{ item.label.slice(0, 2) }}</span>
              </router-link>
            </template>
          </div>
        </nav>
      </div>

      <div v-if="!railCollapsed" class="ob-rail__foot">
        <div class="ob-row" style="gap: 6px" role="group" :aria-label="t('nav.language')">
          <button
            v-for="loc in AVAILABLE_LOCALES"
            :key="loc.code"
            type="button"
            class="tag"
            :class="{ 'tag--primary': currentLocale === loc.code }"
            style="cursor: pointer; background: transparent"
            :aria-pressed="currentLocale === loc.code"
            :aria-label="loc.label"
            :lang="loc.code"
            @click="setLocale(loc.code)"
          >
            {{ loc.short }}
          </button>
        </div>

        <div class="ob-row" style="justify-content: space-between; align-items: flex-end">
          <span class="status status--on">LIVE</span>
          <span class="tategaki" lang="ja" aria-hidden="true">運用</span>
        </div>

        <button type="button" class="btn btn--ghost" style="width: 100%; justify-content: flex-start" @click="logout">
          {{ t('nav.logout') }}
        </button>
      </div>
    </aside>

    <main class="ob-main">
      <router-view />
    </main>
  </div>
</template>

<style scoped>
.nav-badge { margin-left: auto; min-width: 20px; padding: 0 6px; border-radius: 10px; background: var(--color-primary); color: var(--color-on-primary); font: 11px/20px var(--font-mono); text-align: center; }
.nav-badge--rail { margin-left: 4px; }
</style>
