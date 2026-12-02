import { createApp } from 'vue'
import App from './App.vue'
import router from './router'
import { initSavedAccent } from './lib/theme'
import { initLocale } from './lib/i18n'
import './styles/tokens.css'
import './styles/components.css'
import './styles/app.css'

initSavedAccent()
initLocale()
createApp(App).use(router).mount('#app')
