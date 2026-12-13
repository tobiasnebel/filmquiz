import { createApp } from 'vue'
import App from './App.vue'
import './style.css'

const theme = localStorage.getItem('filmquiz-theme')
  ?? (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark')
document.documentElement.dataset.theme = theme
createApp(App).mount('#app')
