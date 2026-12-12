<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { collections, storeSettings } from '../lib/api'
import { preferencesOpen } from '../lib/privacy'
import { loadThemePages, themePages } from '../lib/theme'

const storeName = computed(() => storeSettings.value?.store_name || 'OxidStore')
const year = new Date().getFullYear()
onMounted(loadThemePages)
</script>

<template>
  <footer class="border-t border-stone-200 bg-white mt-16 sm:mt-20">
    <div class="max-w-6xl mx-auto px-4 sm:px-6 py-12 sm:py-14 grid grid-cols-2 lg:grid-cols-5 gap-x-6 gap-y-10 sm:gap-10">
      <!-- Brand -->
      <div class="space-y-4 col-span-2">
        <router-link to="/" class="inline-flex items-center gap-2.5">
          <svg class="w-7 h-7 rounded-lg" viewBox="0 0 512 512" aria-hidden="true">
            <rect width="512" height="512" rx="108" fill="#121415" />
            <path d="M 145.35 354.65 A 148 148 0 0 1 354.65 145.35" fill="none" stroke="#F4F1EA" stroke-width="62" />
            <path d="M 370.65 161.35 A 148 148 0 0 1 161.35 370.65" fill="none" stroke="#DC2626" stroke-width="62" />
          </svg>
          <span class="text-lg font-bold tracking-tight text-stone-900">
            {{ storeName }}<span class="text-red-400">.</span>
          </span>
        </router-link>

        <p class="text-sm text-stone-500 max-w-md leading-relaxed">
          {{
            storeSettings?.store_description ||
            'Vitrine oficial com curadoria selecionada, estoque em tempo real e checkout rápido.'
          }}
        </p>

        <div class="flex flex-wrap items-center gap-2 text-xs font-mono text-stone-500">
          <span class="px-2.5 py-1 rounded-full bg-stone-100 border border-stone-200">
            {{ storeSettings?.default_currency || 'BRL' }}
          </span>
          <span class="px-2.5 py-1 rounded-full bg-stone-100 border border-stone-200">
            {{ storeSettings?.default_locale || 'pt-BR' }}
          </span>
        </div>
      </div>

      <!-- Navegação -->
      <div class="space-y-3">
        <h3 class="text-xs font-mono uppercase tracking-wider text-stone-400">Navegação</h3>
        <ul class="space-y-2 text-sm text-stone-600">
          <li>
            <router-link to="/" class="hover:text-stone-900 transition-colors">Início</router-link>
          </li>
          <li>
            <router-link to="/catalog" class="hover:text-stone-900 transition-colors">Catálogo completo</router-link>
          </li>
          <li>
            <router-link to="/cart" class="hover:text-stone-900 transition-colors">Carrinho</router-link>
          </li>
          <li>
            <router-link to="/account" class="hover:text-stone-900 transition-colors">Minha conta e pedidos</router-link>
          </li>
        </ul>
      </div>

      <div v-if="themePages.length" class="space-y-3">
        <h3 class="text-xs font-mono uppercase tracking-wider text-stone-400">A loja</h3>
        <ul class="space-y-2 text-sm text-stone-600">
          <li v-for="page in themePages" :key="page.path">
            <router-link :to="page.path" class="hover:text-stone-900 transition-colors">{{ page.title }}</router-link>
          </li>
        </ul>
      </div>

      <!-- Coleções / Suporte -->
      <div class="space-y-3">
        <h3 class="text-xs font-mono uppercase tracking-wider text-stone-400">
          {{ collections.length ? 'Coleções' : 'Atendimento' }}
        </h3>
        <ul v-if="collections.length" class="space-y-2 text-sm text-stone-600">
          <li v-for="col in collections.slice(0, 5)" :key="col.id">
            <router-link :to="`/c/${col.slug}`" class="hover:text-stone-900 transition-colors">
              {{ col.name }}
            </router-link>
          </li>
        </ul>
        <div class="pt-2 text-sm text-stone-500">
          <a
            v-if="storeSettings?.support_email"
            :href="`mailto:${storeSettings.support_email}`"
            class="font-mono text-xs text-stone-700 hover:text-red-400 underline underline-offset-4"
          >
            {{ storeSettings.support_email }}
          </a>
          <span v-else class="text-xs text-stone-400">Suporte via Painel Admin</span>
        </div>
      </div>
    </div>

    <div class="border-t border-stone-100 bg-stone-50/60">
      <div class="max-w-6xl mx-auto px-4 sm:px-6 py-5 flex flex-wrap items-center justify-between gap-4 text-xs text-stone-500">
        <span>© {{ year }} {{ storeName }}. Todos os direitos reservados.</span>
        <nav aria-label="Informações legais" class="flex flex-wrap gap-4">
          <router-link to="/privacy" class="hover:text-stone-900">Privacidade</router-link>
          <router-link to="/terms" class="hover:text-stone-900">Termos de uso</router-link>
          <button type="button" class="cursor-pointer hover:text-stone-900" @click="preferencesOpen = true">Preferências de cookies</button>
        </nav>
        <span class="font-mono text-[11px] text-stone-400">Powered by OxidStore</span>
      </div>
    </div>
  </footer>
</template>
