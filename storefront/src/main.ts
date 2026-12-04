import { createApp } from 'vue'
import App from './App.vue'
import router from './router'
import { initStorefront } from './lib/api'
import { initPrivacy } from './lib/privacy'
import './style.css'

initStorefront()
initPrivacy()
createApp(App).use(router).mount('#app')
