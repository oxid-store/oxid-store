import { createRouter, createWebHistory } from 'vue-router'
import { getToken } from './lib/api'

import LoginView from './views/LoginView.vue'
import PasswordView from './views/PasswordView.vue'
import SecurityView from './views/SecurityView.vue'
import DashboardView from './views/DashboardView.vue'
import ProductsView from './views/ProductsView.vue'
import ProductEditView from './views/ProductEditView.vue'
import CollectionsView from './views/CollectionsView.vue'
import ManufacturersView from './views/ManufacturersView.vue'
import DiscountsView from './views/DiscountsView.vue'
import MediaView from './views/MediaView.vue'
import OrdersView from './views/OrdersView.vue'
import OrderDetailView from './views/OrderDetailView.vue'
import ReturnsView from './views/ReturnsView.vue'
import ImportsView from './views/ImportsView.vue'
import MessagesView from './views/MessagesView.vue'
import CustomersView from './views/CustomersView.vue'
import CustomerDetailView from './views/CustomerDetailView.vue'
import PluginsView from './views/PluginsView.vue'
import PluginDetailView from './views/PluginDetailView.vue'
import StorefrontView from './views/StorefrontView.vue'
import AiMcpView from './views/AiMcpView.vue'
import WebhooksView from './views/WebhooksView.vue'
import AuditLogsView from './views/AuditLogsView.vue'
import SettingsView from './views/SettingsView.vue'
import PrivacyView from './views/PrivacyView.vue'

const router = createRouter({
  history: createWebHistory('/admin'),
  routes: [
    { path: '/login', name: 'login', component: LoginView, meta: { public: true } },
    { path: '/forgot-password', name: 'forgot-password', component: PasswordView, meta: { public: true } },
    { path: '/reset-password', name: 'reset-password', component: PasswordView, meta: { public: true } },
    { path: '/', name: 'dashboard', component: DashboardView },
    { path: '/products', name: 'products', component: ProductsView },
    { path: '/products/:id', name: 'product-edit', component: ProductEditView },
    { path: '/imports', name: 'imports', component: ImportsView },
    { path: '/collections', name: 'collections', component: CollectionsView },
    { path: '/manufacturers', name: 'manufacturers', component: ManufacturersView },
    { path: '/discounts', name: 'discounts', component: DiscountsView },
    { path: '/media', name: 'media', component: MediaView },
    { path: '/orders', name: 'orders', component: OrdersView },
    { path: '/orders/:id', name: 'order-detail', component: OrderDetailView },
    { path: '/returns', name: 'returns', component: ReturnsView },
    { path: '/messages', name: 'messages', component: MessagesView },
    { path: '/customers', name: 'customers', component: CustomersView },
    { path: '/customers/:id', name: 'customer-detail', component: CustomerDetailView },
    { path: '/storefront', name: 'storefront', component: StorefrontView },
    { path: '/plugins', name: 'plugins', component: PluginsView },
    { path: '/plugins/:slug', name: 'plugin-detail', component: PluginDetailView },
    { path: '/webhooks', name: 'webhooks', component: WebhooksView },
    { path: '/ai', name: 'ai-mcp', component: AiMcpView },
    { path: '/audit-logs', name: 'audit-logs', component: AuditLogsView },
    { path: '/security', name: 'security', component: SecurityView },
    { path: '/privacy', name: 'privacy', component: PrivacyView },
    { path: '/settings', name: 'settings', component: SettingsView },
  ],
})

router.beforeEach((to) => {
  const hasToken = Boolean(getToken())
  if (!to.meta.public && !hasToken) {
    return { name: 'login' }
  }
  if (to.name === 'login' && hasToken) {
    return { name: 'dashboard' }
  }
  return true
})

export default router
