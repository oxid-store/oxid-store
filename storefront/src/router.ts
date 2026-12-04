import { createRouter, createWebHistory } from 'vue-router'

import AccountView from './views/AccountView.vue'
import CartView from './views/CartView.vue'
import CatalogView from './views/CatalogView.vue'
import CheckoutView from './views/CheckoutView.vue'
import FavoritesView from './views/FavoritesView.vue'
import HomeView from './views/HomeView.vue'
import LegalView from './views/LegalView.vue'
import OrderView from './views/OrderView.vue'
import PageView from './views/PageView.vue'
import PasswordView from './views/PasswordView.vue'
import ProductView from './views/ProductView.vue'

const router = createRouter({
  history: createWebHistory('/'),
  routes: [
    { path: '/', name: 'home', component: HomeView },
    { path: '/catalog', name: 'catalog', component: CatalogView },
    { path: '/c/:slug', name: 'collection', component: CatalogView },
    { path: '/p/:slug', name: 'product', component: ProductView },
    { path: '/cart', name: 'cart', component: CartView },
    { path: '/checkout', name: 'checkout', component: CheckoutView },
    { path: '/account', name: 'account', component: AccountView },
    { path: '/account/forgot-password', name: 'forgot-password', component: PasswordView },
    { path: '/account/reset-password', name: 'reset-password', component: PasswordView },
    { path: '/privacy', name: 'privacy', component: LegalView },
    { path: '/terms', name: 'terms', component: LegalView },
    { path: '/orders/:id', name: 'order', component: OrderView },
    { path: '/favoritos', name: 'favorites', component: FavoritesView },
    // Páginas do theme.json; qualquer outro endereço mostra o 404.
    { path: '/:pathMatch(.*)*', name: 'page', component: PageView },
  ],
  scrollBehavior() {
    return { top: 0 }
  },
})

export default router
