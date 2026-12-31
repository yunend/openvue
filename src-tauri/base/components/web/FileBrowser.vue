<template>
  <div id="file-browser" class="w-11/12 bg-card-bg min-h-80 mx-auto mt-6 flex flex-col items-center gap-1 overflow-y-auto p-4 border border-border-color rounded-lg">
    <div class="w-full text-sm text-blue-600 dark:text-blue-400 font-medium mb-1">
      📂 /
      <a
        href="javascript:void(0)"
        @click="loadDir([])"
        class="hover:underline"
      >{{ t('home.rootDir') }}</a>
      <template v-for="(segment, index) in currentPath" :key="index">
        /
        <a
          href="javascript:void(0)"
          @click="loadDir(currentPath.slice(0, index + 1))"
          class="hover:underline"
        >{{ segment }}</a>
      </template>
    </div>
    
    <div class="w-full mb-2">
      <input 
        v-model="searchKeyword"
        type="text" 
        :placeholder="t('home.search')"
        class="w-full px-4 py-2 border border-border-color bg-page-bg text-text-primary rounded outline-none focus:border-blue-600 focus:ring-2 focus:ring-blue-600 transition"
      />
    </div>
    
    <div class="w-full flex flex-col sm:flex-row sm:justify-between items-start sm:items-center gap-2 sm:gap-0 mb-2">
      <button 
        @click="goBack"
        :disabled="currentPath.length === 0"
        :class="currentPath.length === 0 ? 'bg-gray-400 cursor-not-allowed' : 'bg-blue-600 hover:bg-blue-700'"
        class="px-4 py-2 text-white rounded transition-colors w-full sm:w-auto"
      >
        ← {{ t('home.back') }}
      </button>
      
      <div class="flex gap-2 w-full sm:w-auto">
        <button 
          @click="sortBy = 'name'" 
          :class="sortBy === 'name' ? 'bg-green-600' : 'bg-gray-600'"
          class="px-3 py-2 text-white rounded hover:opacity-80 transition-opacity text-sm flex-1 sm:flex-none"
        >
          {{ sortBy === 'name' ? '✓ ' : '' }}{{ t('home.sortByName') }}
        </button>
        <button 
          @click="sortBy = 'time'" 
          :class="sortBy === 'time' ? 'bg-green-600' : 'bg-gray-600'"
          class="px-3 py-2 text-white rounded hover:opacity-80 transition-opacity text-sm flex-1 sm:flex-none"
        >
          {{ sortBy === 'time' ? '✓ ' : '' }}{{ t('home.sortByTime') }}
        </button>
      </div>
    </div>
    
    <div v-if="loading" class="text-text-secondary">{{ t('home.loading') }}</div>
    <div v-else-if="error" class="text-red-500">{{ error }}</div>
    <div v-else-if="items.length === 0" class="text-text-secondary">{{ t('home.empty') }}</div>
    
    <div v-else class="w-full">
      <div 
        v-for="item in items" 
        :key="item.path" 
        class="flex items-center justify-between p-2 hover:bg-slate-200 dark:hover:bg-slate-700 rounded transition-colors"
      >
        <div 
          class="flex items-center gap-2 cursor-pointer flex-1 text-text-primary" 
          @click="handleClick(item)"
        >
          <span class="text-xl">{{ item.type === 'directory' ? '📂' : '📄' }}</span>
          <span class="font-medium">{{ item.name }}</span>
        </div>
        
        <div class="flex items-center gap-3">
          <span v-if="item.type === 'file'" class="text-sm text-text-secondary hidden sm:inline">{{ formatFileSize(item.size || 0) }}</span>
          <span class="text-sm text-text-secondary hidden sm:inline">{{ formatDate(item.mtime) }}</span>
          <button
            @click.stop="showInfoModal(item)"
            class="px-3 py-1 bg-gray-500 text-white text-sm rounded hover:bg-gray-600 transition-colors flex items-center gap-1"
            title="Info"
          >
            <span>ℹ️</span>
          </button>
          <button 
            v-if="item.type === 'file'" 
            @click.stop="downloadFile(item)"
            class="px-3 py-1 bg-blue-600 text-white text-sm rounded hover:bg-blue-700 transition-colors flex items-center gap-1"
            :title="t('home.download')"
          >
            <span>⬇️</span>
            <span class="hidden sm:inline">{{ t('home.download') }}</span>
          </button>
        </div>
      </div>
    </div>

    <!-- 信息弹窗：显示文件/文件夹的完整 URL -->
    <div
      v-if="infoModal.visible"
      class="fixed inset-0 bg-black/55 z-50 flex items-center justify-center p-4"
      @click.self="closeInfoModal"
    >
      <div class="bg-card-bg rounded-xl shadow-2xl w-full max-w-lg overflow-hidden">
        <div class="bg-nav-bg text-nav-text px-5 py-3 flex items-center justify-between">
          <h3 class="font-bold">ℹ️ {{ t('home.info') }}</h3>
          <button @click="closeInfoModal" class="text-2xl leading-none px-2 -mr-2 hover:opacity-60 transition select-none">×</button>
        </div>
        <div class="px-5 py-4 space-y-3">
          <div>
            <div class="text-xs text-text-secondary mb-1">{{ t('home.name') }}</div>
            <div class="font-medium text-text-primary break-all">{{ infoModal.item?.name }}</div>
          </div>
          <div>
            <div class="text-xs text-text-secondary mb-1">{{ t('home.type') }}</div>
            <div class="text-text-primary">{{ infoModal.item?.type === 'directory' ? t('home.folder') : t('home.file') }}</div>
          </div>
          <div>
            <div class="text-xs text-text-secondary mb-1">{{ t('home.url') }}</div>
            <div class="px-3 py-2 bg-page-bg border border-border-color rounded text-sm font-mono break-all text-link-text">{{ infoModal.url }}</div>
          </div>
          <div v-if="infoModal.item?.type === 'file'">
            <div class="text-xs text-text-secondary mb-1">{{ t('home.openWith') }}</div>
            <select
              v-model="infoModal.selectedHandlerId"
              class="w-full px-3 py-2 bg-white dark:bg-slate-800 text-text-primary border border-border-color rounded cursor-pointer focus:outline-none focus:border-blue-600 focus:ring-2 focus:ring-blue-600 transition"
            >
              <option value="">🌐 {{ t('home.browserDefault') }}</option>
              <option
                v-for="h in getHandlersForExt(getFileExtension(infoModal.item?.name || ''))"
                :key="h.handlerId"
                :value="h.handlerId"
              >
                {{ h.name || h.handlerId }}
              </option>
            </select>
          </div>
        </div>
        <div class="px-5 py-3 border-t border-border-color flex justify-end gap-2">
          <button
            @click="copyInfoUrl"
            :class="infoModal.copied
              ? 'px-4 py-2 bg-green-600 text-white rounded transition-colors text-sm'
              : 'px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 transition-colors text-sm'"
          >
            {{ infoModal.copied ? t('home.copied') : t('home.copyUrl') }}
          </button>
          <button
            v-if="infoModal.item?.type === 'file'"
            @click="openWithSelected"
            class="px-4 py-2 bg-green-600 text-white rounded hover:bg-green-700 transition-colors text-sm"
          >
            {{ t('home.open') }}
          </button>
          <button
            @click="closeInfoModal"
            class="px-4 py-2 bg-gray-500 text-white rounded hover:bg-gray-600 transition-colors text-sm"
          >
            {{ t('home.close') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, reactive, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useFileBrowser } from '../../composables/useFileBrowser'
import { usePluginResolver } from '../../composables/usePluginResolver'

const { t, locale } = useI18n()

const {
  items,
  loading,
  error,
  currentPath,
  searchKeyword,
  sortBy,
  allItems,
  loadDir,
  filterItems,
  sortAllItems,
  goBack
} = useFileBrowser()

const { pluginsMap, resolvePluginUrl, loadPluginsMap, getHandlersForExt, buildHandlerUrl } = usePluginResolver()

// 信息弹窗状态
const infoModal = reactive({
  visible: false,
  item: null as FileItem | null,
  url: '',
  copied: false,
  selectedHandlerId: '',
})

function buildPublicUrl(item: FileItem): string {
  return window.location.origin + '/public' + item.path
}

function showInfoModal(item: FileItem): void {
  infoModal.item = item
  infoModal.url = buildPublicUrl(item)
  // 文件类型时，按后端当前激活的 handler 预选中打开方式（不持久化，仅本次弹窗生效）
  if (item.type === 'file') {
    const ext = getFileExtension(item.name)
    const cfg = ext ? pluginsMap.value[ext.toLowerCase()] : undefined
    infoModal.selectedHandlerId = cfg?.activeHandlerId || ''
  } else {
    infoModal.selectedHandlerId = ''
  }
  infoModal.visible = true
}

function closeInfoModal(): void {
  infoModal.visible = false
  infoModal.item = null
  infoModal.url = ''
  infoModal.copied = false
  infoModal.selectedHandlerId = ''
}

// 复制反馈的防抖定时器（连续点击时重置计时）
let copyTimer: ReturnType<typeof setTimeout> | null = null

async function copyInfoUrl(): Promise<void> {
  if (!infoModal.url) return
  try {
    await navigator.clipboard.writeText(infoModal.url)
  } catch {
    // 剪贴板不可用时降级：选中提示用户手动复制
    const ta = document.createElement('textarea')
    ta.value = infoModal.url
    ta.style.position = 'fixed'
    ta.style.opacity = '0'
    document.body.appendChild(ta)
    ta.select()
    document.execCommand('copy')
    document.body.removeChild(ta)
  }
  // 成功反馈：按钮临时变为“已复制”，1.5s 后还原
  infoModal.copied = true
  if (copyTimer) clearTimeout(copyTimer)
  copyTimer = setTimeout(() => {
    infoModal.copied = false
    copyTimer = null
  }, 1500)
}

// 用弹窗中选中的打开方式临时打开文件（不写后端、不存 localStorage）
function openWithSelected(): void {
  const item = infoModal.item
  if (!item || item.type !== 'file') return
  const ext = getFileExtension(item.name)
  const publicPath = '/public' + item.path
  const handlerId = infoModal.selectedHandlerId
  if (!handlerId) {
    window.open(publicPath, '_blank')
  } else {
    const handler = getHandlersForExt(ext).find(h => h.handlerId === handlerId)
    const url = buildHandlerUrl(handler, publicPath)
    window.open(url || publicPath, `${ext}_viewer`)
  }
  closeInfoModal()
}

function formatFileSize(bytes: number): string {
  if (bytes === 0) return '0 Bytes'
  const k = 1024
  const sizes = ['Bytes', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

function formatDate(dateString: string): string {
  if (!dateString) return ''
  const date = new Date(dateString)
  const localeStr = locale.value === 'en' ? 'en-US' : 'zh-CN'
  return date.toLocaleString(localeStr, { 
    year: 'numeric', 
    month: '2-digit', 
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit'
  })
}

function getFileExtension(filename: string): string {
  if (!filename) return ''
  const lastDotIndex = filename.lastIndexOf('.')
  if (lastDotIndex === -1) return ''
  return filename.slice(lastDotIndex + 1).toLowerCase()
}

function downloadFile(item: FileItem): void {
  const url = '/public' + item.path
  const a = document.createElement('a')
  a.href = url
  a.download = item.name
  a.style.display = 'none'
  document.body.appendChild(a)
  a.click()
  document.body.removeChild(a)
}

function previewFile(item: FileItem): void {
  const url = '/public' + item.path
  // 所有文件直接打开，后端会处理文本文件的编码和 MIME 类型
  window.open(url, '_blank')
}

function handleClick(item: FileItem): void {
  if (item.type === 'directory') {
    const newPath = item.path.split('/').filter(Boolean)
    loadDir(newPath)
    return
  }

  if (item.type !== 'file') return

  const ext = getFileExtension(item.name)
  const publicPath ='/public' + item.path
  const pluginUrl = resolvePluginUrl(ext, publicPath)

  if (pluginUrl) {
    window.open(pluginUrl, `${ext}_viewer`)
  } else {
    previewFile(item)
  }
}

watch(sortBy, () => {
  sortAllItems()
})

watch(searchKeyword, () => {
  filterItems()
})

onMounted(async () => {
  await Promise.all([loadDir([]), loadPluginsMap()])
})
</script>