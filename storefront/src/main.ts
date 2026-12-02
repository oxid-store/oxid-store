import { createApp } from 'vue'
import App from './App.vue'
import router from './router'
import { initStorefront } from './lib/api'
import './style.css'

initStorefront()
createApp(App).use(router).mount('#app')
