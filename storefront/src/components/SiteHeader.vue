<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { cart, customer, storeSettings } from '../lib/api'
import { favorites } from '../lib/saved'
import { loadThemePages, themePages } from '../lib/theme'
import { mobileMenuOpen, openCartDrawer, openSearch } from '../lib/ui'
import MegaMenu from './MegaMenu.vue'
import MobileMenu from './MobileMenu.vue'

const route = useRoute()
const menuPages = computed(() => themePages.value.filter((page) => page.menu))
onMounted(loadThemePages)
const storeName = computed(() => storeSettings.value?.store_name || 'OxidStore')
const currency = computed(() => storeSettings.value?.default_currency || 'BRL')
</script>

<template>
  <div class="sticky top-0 z-30">
    <!-- Subtle editorial top announcement bar -->
    <div class="bg-stone-900 text-stone-300 text-[11px] font-mono">
      <div class="max-w-6xl mx-auto px-4 sm:px-6 h-8 flex items-center justify-between gap-4">
        <p class="truncate">
          {{ storeSettings?.store_description || 'Catálogo oficial · Estoque atualizado em tempo real' }}
        </p>
        <div class="hidden sm:flex items-center gap-3 shrink-0 text-stone-400">
          <span>{{ currency }}</span>
          <span class="text-stone-700">·</span>
          <span class="inline-flex items-center gap-1.5 text-stone-200">
            <span class="w-1.5 h-1.5 rounded-full bg-red-600" />
            Pix instantâneo
          </span>
        </div>
      </div>
    </div>

    <!-- Main navigation bar -->
    <header class="relative bg-white/92 backdrop-blur-md border-b border-stone-200/90">
      <div class="max-w-6xl mx-auto px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
        <!-- Left: Mobile menu + Brand -->
        <div class="flex items-center gap-3">
          <button
            type="button"
            class="md:hidden -ml-1.5 w-10 h-10 rounded-full flex items-center justify-center text-stone-800 hover:bg-stone-100 active:bg-stone-200 cursor-pointer transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-red-600"
            aria-label="Abrir menu"
            aria-controls="mobile-menu"
            :aria-expanded="mobileMenuOpen"
            @click="mobileMenuOpen = true"
          >
            <svg class="w-[22px] h-[22px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
              <path d="M4 7h16M4 12h10M4 17h16" />
            </svg>
          </button>

          <router-link to="/" class="inline-flex items-center gap-2.5 group">
            <svg
              class="w-7 h-7 shrink-0 rounded-lg shadow-2xs"
              viewBox="0 0 512 512"
              aria-hidden="true"
            >
              <rect width="512" height="512" rx="108" fill="#121415" />
              <path
                d="M 145.35 354.65 A 148 148 0 0 1 354.65 145.35"
                fill="none"
                stroke="#F4F1EA"
                stroke-width="62"
              />
              <path
                d="M 370.65 161.35 A 148 148 0 0 1 161.35 370.65"
                fill="none"
                stroke="#DC2626"
                stroke-width="62"
              />
            </svg>
            <span class="text-lg font-bold tracking-tight text-stone-900">
              {{ storeName }}<span class="text-red-400">.</span>
            </span>
          </router-link>
        </div>

        <!-- Center: Primary navigation -->
        <nav class="hidden md:flex items-center gap-1 text-sm font-medium">
          <router-link
            to="/"
            class="px-3 py-1.5 rounded-lg transition-colors"
            :class="route.path === '/' ? 'text-stone-900 bg-stone-100' : 'text-stone-600 hover:text-stone-900 hover:bg-stone-100/70'"
          >
            Início
          </router-link>
          <router-link
            to="/catalog"
            class="px-3 py-1.5 rounded-lg transition-colors"
            :class="route.path === '/catalog' ? 'text-stone-900 bg-stone-100' : 'text-stone-600 hover:text-stone-900 hover:bg-stone-100/70'"
          >
            Catálogo
          </router-link>
          <MegaMenu />
          <router-link
            v-for="page in menuPages"
            :key="page.path"
            :to="page.path"
            class="px-3 py-1.5 rounded-lg transition-colors"
            :class="route.path === page.path ? 'text-stone-900 bg-stone-100' : 'text-stone-600 hover:text-stone-900 hover:bg-stone-100/70'"
          >
            {{ page.title }}
          </router-link>
        </nav>

        <!-- Right: Search + Account + Cart -->
        <div class="flex items-center gap-2 sm:gap-2.5">
          <button
            type="button"
            class="inline-flex items-center justify-center gap-2 rounded-full border border-stone-200 hover:border-stone-400 bg-stone-50 hover:bg-white w-10 h-10 sm:w-auto sm:h-auto sm:px-3 sm:py-1.5 text-xs text-stone-600 hover:text-stone-900 transition-colors cursor-pointer"
            aria-label="Buscar produtos"
            @click="openSearch"
          >
            <svg class="w-[18px] h-[18px] sm:w-3.5 sm:h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="11" cy="11" r="8" />
              <path d="m21 21-4.3-4.3" />
            </svg>
            <span class="hidden sm:inline">Buscar</span>
            <kbd class="hidden lg:inline font-mono text-[10px] text-stone-400 border border-stone-200 rounded px-1">
              ⌘K
            </kbd>
          </button>

          <router-link
            to="/favoritos"
            class="relative hidden sm:inline-flex w-8 h-8 items-center justify-center rounded-full text-stone-600 hover:text-stone-900 hover:bg-stone-100"
            :aria-label="`Favoritos (${favorites.length})`"
          >
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
              <path d="M19 14c1.5-1.5 3-3.2 3-5.500A5.500 5.500 0 0 0 16.500 3c-1.800 0-3 .500-4.500 2-1.500-1.500-2.700-2-4.500-2A5.500 5.500 0 0 0 2 8.500c0 2.300 1.500 4 3 5.500l7 7Z" />
            </svg>
            <span v-if="favorites.length" class="absolute -top-0.5 -right-0.5 min-w-4 h-4 px-1 rounded-full bg-red-600 text-on-primary text-[10px] font-mono flex items-center justify-center">{{ favorites.length }}</span>
          </router-link>

          <router-link
            to="/account"
            class="hidden sm:inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium text-stone-600 hover:text-stone-900 hover:bg-stone-100 transition-colors"
          >
            <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2" />
              <circle cx="12" cy="7" r="4" />
            </svg>
            <span>{{ customer ? customer.name.split(' ')[0] : 'Entrar' }}</span>
          </router-link>

          <button
            type="button"
            class="relative inline-flex items-center justify-center gap-2 rounded-full bg-stone-900 hover:bg-stone-800 text-white w-10 h-10 sm:w-auto sm:h-auto sm:px-4 sm:py-1.5 text-xs font-semibold transition-colors cursor-pointer"
            aria-label="Abrir carrinho"
            @click="openCartDrawer"
          >
            <svg class="w-[18px] h-[18px] sm:w-3.5 sm:h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z" />
              <path d="M3 6h18" />
              <path d="M16 10a4 4 0 0 1-8 0" />
            </svg>
            <span class="hidden sm:inline">Carrinho</span>
            <span
              class="font-mono rounded-full text-[11px] leading-none absolute -top-1 -right-1 min-w-5 h-5 px-1 flex items-center justify-center ring-2 ring-white sm:static sm:ring-0 sm:min-w-0 sm:h-auto sm:px-1.5 sm:py-0.5"
              :class="(cart?.items_count ?? 0) > 0 ? 'bg-red-600 text-on-primary' : 'max-sm:hidden bg-white/20 text-on-primary'"
            >
              {{ cart?.items_count ?? 0 }}
            </span>
          </button>
        </div>
      </div>
    </header>
  </div>
  <MobileMenu />
</template>
