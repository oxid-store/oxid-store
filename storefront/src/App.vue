<script setup lang="ts">
import { cart, customer, storeSettings } from './lib/api'
</script>

<template>
  <div class="min-h-screen flex flex-col bg-stone-50 text-stone-900">
    <header class="sticky top-0 z-30 bg-white/90 backdrop-blur border-b border-stone-200">
      <div class="max-w-6xl mx-auto px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
        <router-link to="/" class="text-lg font-bold tracking-tight text-stone-900">
          {{ storeSettings?.store_name || 'OxidStore' }}<span class="text-red-700">.</span>
        </router-link>

        <nav class="flex items-center gap-5 text-sm font-medium">
          <router-link to="/" class="text-stone-600 hover:text-stone-900 transition-colors">
            Loja
          </router-link>
          <router-link to="/account" class="text-stone-600 hover:text-stone-900 transition-colors">
            {{ customer ? customer.name.split(' ')[0] : 'Entrar' }}
          </router-link>
          <router-link
            to="/cart"
            class="inline-flex items-center gap-2 rounded-full bg-stone-900 hover:bg-stone-800 text-white px-4 py-1.5 text-xs font-semibold transition-colors"
          >
            <span>Carrinho</span>
            <span class="font-mono bg-white/20 px-1.5 py-0.5 rounded-full">
              {{ cart?.items_count ?? 0 }}
            </span>
          </router-link>
        </nav>
      </div>
    </header>

    <main class="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-10">
      <router-view />
    </main>

    <footer class="border-t border-stone-200 bg-white mt-16">
      <div class="max-w-6xl mx-auto px-4 sm:px-6 py-8 flex flex-wrap items-center justify-between gap-4 text-xs text-stone-500">
        <span>{{ storeSettings?.store_name || 'OxidStore' }} · {{ storeSettings?.default_currency || 'BRL' }}</span>
        <span>{{ storeSettings?.support_email || 'Powered by OxidStore' }}</span>
      </div>
    </footer>
  </div>
</template>
