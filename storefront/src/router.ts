import { createRouter, createWebHistory } from 'vue-router'

import HomeView from './views/HomeView.vue'
import ProductView from './views/ProductView.vue'
import CartView from './views/CartView.vue'
import CheckoutView from './views/CheckoutView.vue'
import AccountView from './views/AccountView.vue'

const router = createRouter({
  history: createWebHistory('/'),
  routes: [
    { path: '/', name: 'home', component: HomeView },
    { path: '/p/:slug', name: 'product', component: ProductView },
    { path: '/cart', name: 'cart', component: CartView },
    { path: '/checkout', name: 'checkout', component: CheckoutView },
    { path: '/account', name: 'account', component: AccountView },
  ],
  scrollBehavior() {
    return { top: 0 }
  },
})

export default router
