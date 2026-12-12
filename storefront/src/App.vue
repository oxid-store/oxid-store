<script setup lang="ts">
import CartDrawer from './components/CartDrawer.vue'
import CookieNotice from './components/CookieNotice.vue'
import SearchModal from './components/SearchModal.vue'
import SiteFooter from './components/SiteFooter.vue'
import SiteHeader from './components/SiteHeader.vue'
import ConfirmHost from './components/ConfirmHost.vue'
import ToastHost from './components/ToastHost.vue'
</script>

<template>
  <div class="min-h-screen flex flex-col bg-stone-50 text-stone-900 selection:bg-red-700 selection:text-on-primary">
    <a href="#conteudo" class="skip-link">Pular para o conteúdo</a>
    <SiteHeader />

    <main id="conteudo" tabindex="-1" class="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-8 sm:py-10">
      <router-view />
    </main>

    <SiteFooter />
    <CartDrawer />
    <SearchModal />
    <ToastHost />
    <ConfirmHost />
    <CookieNotice />
  </div>
</template>
