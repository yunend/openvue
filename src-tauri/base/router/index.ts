// src-tauri/static/router/index.ts
import { createRouter, createWebHistory, type RouteRecordRaw } from 'vue-router'
import MainView from '../views/MainView.vue'
import UploadView from '../views/UploadView.vue'

const routes: RouteRecordRaw[] = [
  { path: '/', name: 'home', component: MainView },
  { path: '/upload', name: 'upload', component: UploadView },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

export default router