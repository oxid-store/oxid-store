import { createRouter, createWebHistory } from 'vue-router'

import AccountView from './views/AccountView.vue'
import CartView from './views/CartView.vue'
import CatalogView from './views/CatalogView.vue'
import CheckoutView from './views/CheckoutView.vue'
import HomeView from './views/HomeView.vue'
import OrderView from './views/OrderView.vue'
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
    { path: '/orders/:id', name: 'order', component: OrderView },
    { path: '/:pathMatch(.*)*', redirect: '/' },
  ],
  scrollBehavior() {
    return { top: 0 }
  },
})

export default router
