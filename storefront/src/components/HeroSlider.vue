<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { collections, storeSettings } from '../lib/api'

const props = defineProps<{
  totalProducts: number
}>()

interface HeroSlide {
  id: string
  image: string
  alt: string
  badge: string
  title: string
  subtitle: string
  primaryLabel: string
  primaryTo: string
  secondaryLabel: string
  secondaryTo: string
  theme: 'light' | 'dark'
}

const storeName = computed(() => storeSettings.value?.store_name || 'OxidStore')

const slides = computed<HeroSlide[]>(() => [
  {
    id: 'vitrine',
    image: '/banners/hero-banner.jpg',
    alt: `${storeName.value} vitrine principal`,
    badge: 'Vitrine Oficial',
    title: 'Essenciais bem feitos para o seu dia',
    subtitle:
      storeSettings.value?.store_description ||
      'Explore nossa seleção de produtos com estoque atualizado em tempo real, checkout rápido e pagamento instantâneo.',
    primaryLabel: 'Explorar catálogo',
    primaryTo: '/catalog',
    secondaryLabel: 'Ver destaques',
    secondaryTo: '#destaques',
    theme: 'light',
  },
  {
    id: 'curadoria',
    image: '/banners/editorial-curation.jpg',
    alt: 'Curadoria de produtos selecionados',
    badge: 'Seleção Curada',
    title: 'Design funcional pensado para durar',
    subtitle:
      'Materiais escolhidos com atenção aos detalhes, variantes organizadas e disponibilidade real por SKU.',
    primaryLabel: 'Ver coleções',
    primaryTo: collections.value[0] ? `/c/${collections.value[0].slug}` : '/catalog',
    secondaryLabel: 'Todo o catálogo',
    secondaryTo: '/catalog',
    theme: 'dark',
  },
  {
    id: 'entrega',
    image: '/banners/editorial-packaging.jpg',
    alt: 'Envio cuidadoso e checkout via Pix',
    badge: 'Checkout Rápido',
    title: 'Envio cuidadoso e pagamento via Pix',
    subtitle:
      'Reserva garantida no pedido, cupons aplicados direto no carrinho e acompanhamento em tempo real.',
    primaryLabel: 'Começar a comprar',
    primaryTo: '/catalog',
    secondaryLabel: 'Meus pedidos',
    secondaryTo: '/account',
    theme: 'dark',
  },
])

const activeIndex = ref(0)
const paused = ref(false)
let timer: number | undefined
let touchStartX = 0

const current = computed(() => slides.value[activeIndex.value] ?? slides.value[0])

function goTo(index: number) {
  const len = slides.value.length
  activeIndex.value = ((index % len) + len) % len
}

function next() {
  goTo(activeIndex.value + 1)
}

function prev() {
  goTo(activeIndex.value - 1)
}

function startTimer() {
  stopTimer()
  timer = window.setInterval(() => {
    if (!paused.value) next()
  }, 6000)
}

function stopTimer() {
  if (timer !== undefined) {
    window.clearInterval(timer)
    timer = undefined
  }
}

function onTouchStart(e: TouchEvent) {
  touchStartX = e.changedTouches[0]?.clientX ?? 0
}

function onTouchEnd(e: TouchEvent) {
  const dx = (e.changedTouches[0]?.clientX ?? 0) - touchStartX
  if (Math.abs(dx) > 45) {
    if (dx < 0) next()
    else prev()
  }
}

onMounted(startTimer)
onBeforeUnmount(stopTimer)
</script>

<template>
  <section
    class="relative rounded-3xl overflow-hidden border border-stone-200 bg-stone-100 min-h-[430px] sm:min-h-[490px] flex items-center select-none"
    aria-roledescription="carousel"
    aria-label="Destaques da loja"
    @mouseenter="paused = true"
    @mouseleave="paused = false"
    @focusin="paused = true"
    @focusout="paused = false"
    @touchstart.passive="onTouchStart"
    @touchend.passive="onTouchEnd"
  >
    <!-- Stacked background slides with smooth cross-fade -->
    <div
      v-for="(slide, idx) in slides"
      :key="slide.id"
      class="absolute inset-0 transition-opacity duration-700 ease-out"
      :class="idx === activeIndex ? 'opacity-100 z-0' : 'opacity-0 pointer-events-none z-0'"
      :aria-hidden="idx !== activeIndex"
    >
      <img
        :src="slide.image"
        :alt="slide.alt"
        class="w-full h-full object-cover object-center sm:object-right transition-transform duration-[6000ms] ease-linear"
        :class="idx === activeIndex ? 'scale-[1.03]' : 'scale-100'"
      />
      <!-- Readability veil adapted to slide tone -->
      <div
        v-if="slide.theme === 'light'"
        class="absolute inset-0 bg-gradient-to-r from-stone-50/95 via-stone-50/80 to-stone-50/15 sm:via-stone-50/70 sm:to-transparent"
      />
      <div
        v-else
        class="absolute inset-0 bg-gradient-to-r from-stone-950/88 via-stone-950/60 to-stone-950/20"
      />
    </div>

    <!-- Foreground copy -->
    <div class="relative z-10 max-w-xl px-7 sm:px-12 py-12 sm:py-16 pb-20 sm:pb-16 space-y-6">
      <div
        class="inline-flex items-center gap-2 rounded-full backdrop-blur border px-3 py-1 text-[11px] font-mono uppercase tracking-widest transition-colors duration-500"
        :class="
          current.theme === 'light'
            ? 'bg-white/90 border-stone-200 text-stone-600'
            : 'bg-stone-900/70 border-white/15 text-stone-200'
        "
      >
        <span class="w-1.5 h-1.5 rounded-full bg-red-600" />
        <span>{{ current.badge }}</span>
      </div>

      <div class="space-y-3">
        <h1
          class="text-3xl sm:text-5xl font-bold tracking-tight leading-[1.08] transition-colors duration-500"
          :class="current.theme === 'light' ? 'text-stone-900' : 'text-stone-900'"
        >
          {{ current.title }}<span class="text-red-400">.</span>
        </h1>
        <p
          class="text-sm sm:text-base leading-relaxed max-w-md transition-colors duration-500"
          :class="current.theme === 'light' ? 'text-stone-600' : 'text-stone-300'"
        >
          {{ current.subtitle }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-3 pt-1">
        <router-link
          :to="current.primaryTo"
          class="inline-flex items-center gap-2 rounded-xl px-6 py-3 text-sm font-semibold transition-colors "
          :class="
            current.theme === 'light'
              ? 'bg-red-700 hover:brightness-110 text-on-primary'
              : 'bg-red-700 hover:brightness-110 text-on-primary'
          "
        >
          <span>{{ current.primaryLabel }}</span>
          <span aria-hidden="true">→</span>
        </router-link>

        <a
          v-if="current.secondaryTo.startsWith('#')"
          :href="current.secondaryTo"
          class="inline-flex items-center gap-2 rounded-xl border px-5 py-3 text-sm font-medium transition-colors"
          :class="
            current.theme === 'light'
              ? 'bg-white/90 hover:bg-white border-stone-300 text-stone-800'
              : 'bg-white/10 hover:bg-white/20 border-white/20 text-stone-900 backdrop-blur'
          "
        >
          {{ current.secondaryLabel }}
        </a>
        <router-link
          v-else
          :to="current.secondaryTo"
          class="inline-flex items-center gap-2 rounded-xl border px-5 py-3 text-sm font-medium transition-colors"
          :class="
            current.theme === 'light'
              ? 'bg-white/90 hover:bg-white border-stone-300 text-stone-800'
              : 'bg-white/10 hover:bg-white/20 border-white/20 text-stone-900 backdrop-blur'
          "
        >
          {{ current.secondaryLabel }}
        </router-link>
      </div>

      <div
        class="flex flex-wrap items-center gap-5 pt-4 border-t text-xs font-mono transition-colors duration-500"
        :class="
          current.theme === 'light'
            ? 'border-stone-300/60 text-stone-600'
            : 'border-white/15 text-stone-300'
        "
      >
        <span>
          <strong :class="current.theme === 'light' ? 'text-stone-900' : 'text-stone-900'">
            {{ props.totalProducts }}
          </strong>
          produtos ativos
        </span>
        <span v-if="collections.length">
          <strong :class="current.theme === 'light' ? 'text-stone-900' : 'text-stone-900'">
            {{ collections.length }}
          </strong>
          coleções
        </span>
        <span>Envio rastreado</span>
      </div>
    </div>

    <!-- Bottom-right controls: dots + prev/next arrows -->
    <div class="absolute bottom-5 right-5 sm:bottom-7 sm:right-8 z-20 flex items-center gap-3">
      <div class="flex items-center gap-1.5" role="tablist" aria-label="Selecionar slide">
        <button
          v-for="(slide, idx) in slides"
          :key="slide.id"
          type="button"
          role="tab"
          :aria-selected="idx === activeIndex"
          :aria-label="`Ir para o slide ${idx + 1}`"
          class="h-1.5 rounded-full transition-all duration-300 cursor-pointer"
          :class="[
            idx === activeIndex
              ? 'w-7 bg-red-600'
              : current.theme === 'light'
                ? 'w-2 bg-stone-400/70 hover:bg-stone-700'
                : 'w-2 bg-white/40 hover:bg-white/80',
          ]"
          @click="goTo(idx)"
        />
      </div>

      <div class="flex items-center gap-1.5">
        <button
          type="button"
          aria-label="Slide anterior"
          class="w-9 h-9 rounded-full backdrop-blur border flex items-center justify-center transition-colors cursor-pointer"
          :class="
            current.theme === 'light'
              ? 'bg-white/85 hover:bg-white border-stone-200 text-stone-800'
              : 'bg-stone-900/60 hover:bg-stone-900/90 border-white/20 text-stone-900'
          "
          @click="prev"
        >
          <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="m15 18-6-6 6-6" />
          </svg>
        </button>
        <button
          type="button"
          aria-label="Próximo slide"
          class="w-9 h-9 rounded-full backdrop-blur border flex items-center justify-center transition-colors cursor-pointer"
          :class="
            current.theme === 'light'
              ? 'bg-white/85 hover:bg-white border-stone-200 text-stone-800'
              : 'bg-stone-900/60 hover:bg-stone-900/90 border-white/20 text-stone-900'
          "
          @click="next"
        >
          <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path d="m9 18 6-6-6-6" />
          </svg>
        </button>
      </div>
    </div>
  </section>
</template>
