<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { clearToken } from './lib/api'
import { AVAILABLE_LOCALES, currentLocale, setLocale, t } from './lib/i18n'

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
    items: [{ to: '/', idx: '01', label: t('nav.dashboard') }],
  },
  {
    key: 'catalog',
    title: t('nav.group.catalog'),
    items: [
      { to: '/products', idx: '02', label: t('nav.products') },
      { to: '/collections', idx: '03', label: t('nav.collections') },
      { to: '/media', idx: '04', label: t('nav.media') },
    ],
  },
  {
    key: 'sales',
    title: t('nav.group.sales'),
    items: [
      { to: '/orders', idx: '05', label: t('nav.orders') },
      { to: '/customers', idx: '06', label: t('nav.customers') },
      { to: '/discounts', idx: '07', label: t('nav.discounts') },
    ],
  },
  {
    key: 'system',
    title: t('nav.group.system'),
    items: [
      { to: '/storefront', idx: '08', label: 'Storefront' },
      { to: '/plugins', idx: '09', label: t('nav.plugins') },
      { to: '/ai', idx: '10', label: t('nav.ai') },
      { to: '/settings', idx: '11', label: t('nav.settings') },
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
              :title="railCollapsed ? 'Expandir menu' : 'Recolher menu'"
              @click="toggleRail"
            >
              {{ railCollapsed ? '»' : '«' }}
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
              <span>{{ collapsedGroups[group.key] ? '[+]' : '[-]' }}</span>
            </button>

            <template v-if="railCollapsed || !collapsedGroups[group.key]">
              <router-link
                v-for="item in group.items"
                :key="item.to"
                :to="item.to"
                :title="item.label"
                class="ob-nav__item"
                :class="{ 'ob-nav__item--active': isActive(item.to) }"
                :style="railCollapsed ? 'justify-content: center; padding: 0' : ''"
              >
                <span v-if="!railCollapsed">{{ item.label }}</span>
                <span class="ob-nav__idx">{{ item.idx }}</span>
              </router-link>
            </template>
          </div>
        </nav>
      </div>

      <div v-if="!railCollapsed" class="ob-rail__foot">
        <div class="ob-row" style="gap: 6px">
          <button
            v-for="loc in AVAILABLE_LOCALES"
            :key="loc.code"
            type="button"
            class="tag"
            :class="{ 'tag--primary': currentLocale === loc.code }"
            style="cursor: pointer; background: transparent"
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
