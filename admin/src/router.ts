import AiChatView from './views/AiChatView.vue'
import { createRouter, createWebHistory } from 'vue-router'
import { getToken, loadCurrentUser } from './lib/api'

import LoginView from './views/LoginView.vue'
import PasswordView from './views/PasswordView.vue'
import SecurityView from './views/SecurityView.vue'
import DashboardView from './views/DashboardView.vue'
import ProductsView from './views/ProductsView.vue'
import ProductEditView from './views/ProductEditView.vue'
import CollectionsView from './views/CollectionsView.vue'
import ManufacturersView from './views/ManufacturersView.vue'
import DiscountsView from './views/DiscountsView.vue'
import SubscriptionsView from './views/SubscriptionsView.vue'
import EmailTemplatesView from './views/EmailTemplatesView.vue'
import MediaView from './views/MediaView.vue'
import OrdersView from './views/OrdersView.vue'
import OrderDetailView from './views/OrderDetailView.vue'
import ReturnsView from './views/ReturnsView.vue'
import ImportsView from './views/ImportsView.vue'
import MessagesView from './views/MessagesView.vue'
import ReviewsView from './views/ReviewsView.vue'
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
import TeamView from './views/TeamView.vue'
import SocialLoginView from './views/SocialLoginView.vue'
import BackupsView from './views/BackupsView.vue'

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
    { path: '/subscriptions', name: 'subscriptions', component: SubscriptionsView },
    { path: '/email-templates', name: 'email-templates', component: EmailTemplatesView, meta: { owner: true } },
    { path: '/media', name: 'media', component: MediaView },
    { path: '/orders', name: 'orders', component: OrdersView },
    { path: '/orders/:id', name: 'order-detail', component: OrderDetailView },
    { path: '/returns', name: 'returns', component: ReturnsView },
    { path: '/messages', name: 'messages', component: MessagesView },
    { path: '/reviews', name: 'reviews', component: ReviewsView },
    { path: '/customers', name: 'customers', component: CustomersView },
    { path: '/customers/:id', name: 'customer-detail', component: CustomerDetailView },
    { path: '/storefront', name: 'storefront', component: StorefrontView, meta: { owner: true } },
    { path: '/plugins', name: 'plugins', component: PluginsView, meta: { owner: true } },
    { path: '/plugins/:slug', name: 'plugin-detail', component: PluginDetailView, meta: { owner: true } },
    { path: '/webhooks', name: 'webhooks', component: WebhooksView, meta: { owner: true } },
    { path: '/chat', name: 'ai-chat', component: AiChatView, meta: { owner: true } },
    { path: '/ai', name: 'ai-mcp', component: AiMcpView, meta: { owner: true } },
    { path: '/audit-logs', name: 'audit-logs', component: AuditLogsView, meta: { owner: true } },
    { path: '/security', name: 'security', component: SecurityView },
    { path: '/backups', name: 'backups', component: BackupsView, meta: { owner: true } },
    { path: '/social-login', name: 'social-login', component: SocialLoginView, meta: { owner: true } },
    { path: '/team', name: 'team', component: TeamView, meta: { owner: true } },
    { path: '/privacy', name: 'privacy', component: PrivacyView, meta: { owner: true } },
    { path: '/settings', name: 'settings', component: SettingsView, meta: { owner: true } },
  ],
})

router.beforeEach(async (to) => {
  const hasToken = Boolean(getToken())
  if (!to.meta.public && !hasToken) {
    return { name: 'login' }
  }
  if (to.meta.owner && (await loadCurrentUser())?.role === 'operator') {
    return { name: 'dashboard' }
  }
  if (to.name === 'login' && hasToken) {
    return { name: 'dashboard' }
  }
  return true
})

export default router
