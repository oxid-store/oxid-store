<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { cart, collections, customer, storeSettings } from '../lib/api'
import { mobileMenuOpen, openCartDrawer, openSearch } from '../lib/ui'

const route = useRoute()
const topCollections = computed(() => collections.value.slice(0, 3))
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
    <header class="bg-white/92 backdrop-blur-md border-b border-stone-200/90">
      <div class="max-w-6xl mx-auto px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
        <!-- Left: Mobile menu + Brand -->
        <div class="flex items-center gap-3">
          <button
            type="button"
            class="md:hidden w-9 h-9 rounded-lg border border-stone-200 flex items-center justify-center text-stone-700 hover:bg-stone-100 cursor-pointer"
            aria-label="Abrir menu"
            @click="mobileMenuOpen = !mobileMenuOpen"
          >
            <svg v-if="!mobileMenuOpen" class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M4 7h16M4 12h16M4 17h16" />
            </svg>
            <svg v-else class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6 6 18M6 6l12 12" />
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
              {{ storeName }}<span class="text-red-700">.</span>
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
          <router-link
            v-for="col in topCollections"
            :key="col.id"
            :to="`/c/${col.slug}`"
            class="px-3 py-1.5 rounded-lg transition-colors"
            :class="
              route.path === `/c/${col.slug}`
                ? 'text-stone-900 bg-stone-100'
                : 'text-stone-600 hover:text-stone-900 hover:bg-stone-100/70'
            "
          >
            {{ col.name }}
          </router-link>
        </nav>

        <!-- Right: Search + Account + Cart -->
        <div class="flex items-center gap-2 sm:gap-2.5">
          <button
            type="button"
            class="inline-flex items-center gap-2 rounded-full border border-stone-200 hover:border-stone-400 bg-stone-50 hover:bg-white px-3 py-1.5 text-xs text-stone-600 hover:text-stone-900 transition-colors cursor-pointer"
            aria-label="Buscar produtos"
            @click="openSearch"
          >
            <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <circle cx="11" cy="11" r="8" />
              <path d="m21 21-4.3-4.3" />
            </svg>
            <span class="hidden sm:inline">Buscar</span>
            <kbd class="hidden lg:inline font-mono text-[10px] text-stone-400 border border-stone-200 rounded px-1">
              ⌘K
            </kbd>
          </button>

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
            class="inline-flex items-center gap-2 rounded-full bg-stone-900 hover:bg-stone-800 text-white px-3.5 sm:px-4 py-1.5 text-xs font-semibold transition-colors cursor-pointer"
            @click="openCartDrawer"
          >
            <svg class="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z" />
              <path d="M3 6h18" />
              <path d="M16 10a4 4 0 0 1-8 0" />
            </svg>
            <span class="hidden sm:inline">Carrinho</span>
            <span
              class="font-mono px-1.5 py-0.5 rounded-full text-[11px] leading-none"
              :class="(cart?.items_count ?? 0) > 0 ? 'bg-red-600 text-white' : 'bg-white/20 text-white'"
            >
              {{ cart?.items_count ?? 0 }}
            </span>
          </button>
        </div>
      </div>

      <!-- Mobile menu dropdown -->
      <div
        v-if="mobileMenuOpen"
        class="md:hidden border-t border-stone-200 bg-white px-4 py-4 space-y-1"
      >
        <router-link
          to="/"
          class="block px-3 py-2 rounded-lg text-sm font-medium text-stone-800 hover:bg-stone-100"
          @click="mobileMenuOpen = false"
        >
          Início
        </router-link>
        <router-link
          to="/catalog"
          class="block px-3 py-2 rounded-lg text-sm font-medium text-stone-800 hover:bg-stone-100"
          @click="mobileMenuOpen = false"
        >
          Todo o Catálogo
        </router-link>
        <router-link
          v-for="col in collections"
          :key="col.id"
          :to="`/c/${col.slug}`"
          class="block px-3 py-2 rounded-lg text-sm text-stone-600 hover:bg-stone-100"
          @click="mobileMenuOpen = false"
        >
          {{ col.name }}
        </router-link>
        <div class="pt-2 mt-2 border-t border-stone-100 flex items-center gap-2">
          <router-link
            to="/account"
            class="flex-1 text-center rounded-lg border border-stone-200 py-2 text-xs font-semibold text-stone-800"
            @click="mobileMenuOpen = false"
          >
            {{ customer ? `Conta (${customer.name.split(' ')[0]})` : 'Entrar / Criar conta' }}
          </router-link>
          <router-link
            to="/cart"
            class="flex-1 text-center rounded-lg bg-stone-900 py-2 text-xs font-semibold text-white"
            @click="mobileMenuOpen = false"
          >
            Ver Carrinho
          </router-link>
        </div>
      </div>
    </header>
  </div>
</template>
