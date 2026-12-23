<script setup lang="ts">
// Inline stroke icons for the sidebar, so the admin needs no icon dependency.
const PATHS = {
  bell: 'M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4',
  security: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6zM9 12l2 2 4-4',
  privacy: 'M6 11h12v9H6zM9 11V8a3 3 0 0 1 6 0v3M12 15v2',
  dashboard: 'M3 3h8v8H3zM13 3h8v5h-8zM13 12h8v9h-8zM3 15h8v6H3z',
  products: 'M21 8l-9-5-9 5v8l9 5 9-5zM3 8l9 5 9-5M12 13v8',
  collections: 'M12 3l9 5-9 5-9-5zM3 13l9 5 9-5',
  manufacturers: 'M3 21V10l6 4v-4l6 4V4h6v17zM7 18h2M13 18h2',
  media: 'M3 4h18v16H3zM3 16l5-5 5 5 3-3 5 5M15.5 8.5h.01',
  orders: 'M6 2h12v20l-3-2-3 2-3-2-3 2zM9 7h6M9 11h6M9 15h4',
  imports: 'M12 3v12M7 10l5 5 5-5M4 19h16',
  returns: 'M9 14L4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3',
  messages: 'M21 15a2 2 0 0 1-2 2H8l-5 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z',
  reviews: 'M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z',
  customers: 'M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M22 21v-2a4 4 0 0 0-3-3.9M16 3.1a4 4 0 0 1 0 7.8',
  discounts: 'M3 3h8l10 10-8 8L3 11zM7.5 7.5h.01',
  storefront: 'M4 10v11h16V10M2 10l2-7h16l2 7zM9 21v-6h6v6',
  plugins: 'M9 2v5M15 2v5M6 7h12v5a6 6 0 0 1-12 0zM12 18v4',
  webhooks: 'M10 14a5 5 0 0 0 7 0l3-3a5 5 0 0 0-7-7l-1 1M14 10a5 5 0 0 0-7 0l-3 3a5 5 0 0 0 7 7l1-1',
  ai: 'M12 3l2 6 6 2-6 2-2 8-2-8-6-2 6-2zM19 3v4M21 5h-4',
  audit: 'M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5M12 7v5l4 2',
  settings: 'M4 6h10M18 6h2M4 12h2M10 12h10M4 18h12M20 18h0M16 4v4M8 10v4M18 16v4',
  search: 'M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16M21 21l-4.3-4.3',
  logout: 'M9 21H4V3h5M16 17l5-5-5-5M21 12H9',
  menu: 'M3 6h18M3 12h18M3 18h18',
  close: 'M18 6L6 18M6 6l12 12',
} as const

export type NavIconName = keyof typeof PATHS

defineProps<{ name: NavIconName }>()
</script>

<template>
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path :d="PATHS[name]" />
  </svg>
</template>

<style scoped>
.nav-icon { width: 17px; height: 17px; flex-shrink: 0; }
</style>
