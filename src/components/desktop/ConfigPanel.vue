<template>
  <div class="animate-fadeIn" :class="isActive ? 'block' : 'hidden'">
    <div class="bg-primary-50 border-b border-primary-100 px-[26px] py-[22px]">
      <div class="text-[1.05rem] font-bold text-primary-900 mb-4 pb-[10px] border-b border-primary-50">{{ t('config.basicTitle') }}</div>
      
      <div class="mb-[18px]">
        <label class="block text-[0.9rem] text-primary-900 font-semibold mb-2">{{ t('config.portLabel') }}</label>
        <input
          type="number"
          class="w-full px-[15px] py-[11px] border-2 border-primary-100 rounded-[9px] text-base text-primary-900 bg-white transition-colors duration-200 focus:outline-none focus:border-primary-500"
          v-model.number="localConfig.port"
          min="1"
          max="65535"
          :placeholder="t('config.portPlaceholder')"
        >
        <div class="text-[0.8rem] text-primary-300 mt-[5px]">{{ t('config.portHint') }}</div>
      </div>
      
      
      <div class="mb-[18px]">
        <label class="block text-[0.9rem] text-primary-900 font-semibold mb-2">{{ t('config.enableUpload') }}</label>
        <div class="flex items-center justify-between px-[18px] py-[14px] bg-white border border-primary-50 rounded-[10px]">
          <div class="text-[0.8rem] text-primary-300">{{ t('config.enableUploadHint') }}</div>
          <label class="toggle-switch">
            <input type="checkbox" v-model="localConfig.enableUpload">
            <span class="slider"></span>
          </label>
        </div>
      </div>

      <div class="mb-[18px]">
        <label class="block text-[0.9rem] text-primary-900 font-semibold mb-2">{{ t('config.enableCORS') }}</label>
        <div class="flex items-center justify-between px-[18px] py-[14px] bg-white border border-primary-50 rounded-[10px]">
          <div class="text-[0.8rem] text-primary-300">{{ t('config.enableCORSHint') }}</div>
          <label class="toggle-switch">
            <input type="checkbox" v-model="localConfig.enableCORS">
            <span class="slider"></span>
          </label>
        </div>
      </div>
   
      

      <div class="mb-[18px]">
        <label class="block text-[0.9rem] text-primary-900 font-semibold mb-2">{{ t('config.folderLabel') }}</label>
        <div class="flex gap-[8px] items-stretch flex-wrap">
          <input
            type="text"
            class="flex-1 min-w-[180px] px-[12px] py-[9px] border-2 border-primary-100 rounded-[8px] text-sm text-primary-900 bg-slate-50 cursor-default focus:outline-none"
            :value="localConfig.publicFolder ?? ''"
            :placeholder="t('config.folderPlaceholder')"
            readonly
          >
          <button
            type="button"
            class="flex-none px-5 py-0 text-[0.95rem] font-semibold border-none rounded-[9px] cursor-pointer transition-all duration-200 whitespace-nowrap bg-slate-500 text-white hover:bg-slate-600"
            @click="handleBrowseFolder"
          >
            {{ t('config.browse') }}
          </button>
        </div>
        <!-- 当前生效目录（展示 + 打开超链接） -->
        <div class="flex items-center gap-2 text-[0.82rem] flex-wrap mt-[6px]">
          <span class="text-primary-500">{{ t('config.folderActive') }}:</span>
          <a
            class="text-blue-500 hover:text-blue-700 underline break-all cursor-pointer"
            @click="handleOpenPublicFolder"
          >
            {{ localConfig.effectivePublicDir || '(加载中...)' }}
          </a>
        </div>
      </div>
      
     

      <!-- 插件文件夹配置 -->
      <div class="mb-[18px]">
        <label class="block text-[0.9rem] text-primary-900 font-semibold mb-2">{{ t('config.pluginsFolderLabel') }}</label>

        

        <!-- 自定义路径输入行 -->
        <div class="flex gap-[8px] items-stretch flex-wrap">
          <input
            type="text"
            class="flex-1 min-w-[180px] px-[12px] py-[9px] border-2 border-primary-100 rounded-[8px] text-sm text-primary-900 bg-slate-50 cursor-default focus:outline-none"
            v-model="pluginsFolderInput"
            :placeholder="t('config.pluginsFolderPlaceholder')"
            readonly
          >
          <button
            type="button"
            class="flex-none px-5 py-0 text-[0.95rem] font-semibold border-none rounded-[9px] cursor-pointer transition-all duration-200 whitespace-nowrap bg-slate-500 text-white hover:bg-slate-600"
            @click="handleBrowsePluginsFolder"
          >
            {{ t('config.browse') }}
          </button>
        </div>
        <!-- 当前生效目录（展示 + 打开超链接） -->
        <div class="flex items-center gap-2 mb-2 text-[0.82rem] flex-wrap">
          <span class="text-primary-500">{{ t('config.pluginsFolderActive') }}:</span>
          <a
            class="text-blue-500 hover:text-blue-700 underline break-all cursor-pointer"
            @click="handleOpenPluginsFolder"
          >
            {{ localConfig.effectivePluginsDir || '(加载中...)' }}
          </a>
        </div>
      </div>

    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch, nextTick } from 'vue'
import { useI18n } from 'vue-i18n'
import { useToast } from '../../composables/useToast'
import { useConfigManager, type AppConfig } from '../../composables/useConfigManager'
import { useServerControl } from '../../composables/useServerControl'
import { usePluginManager } from '../../composables/usePluginManager'

defineProps({ isActive: Boolean })

const { t } = useI18n()
const { showToast } = useToast()

const { config, loadConfig, saveConfig, browseFolder, setPluginsFolder, resetPluginsFolder, openPluginsFolder, openPublicFolder } = useConfigManager()
const { refreshStatus } = useServerControl()
const { loadPluginsConfig } = usePluginManager()
const localConfig = ref<AppConfig>({
  port: 8005,
  publicFolder: null,
  effectivePublicDir: '',
  enableUpload: false,
  enableCORS: false,
  pluginsFolder: null,
  effectivePluginsDir: ''
})
const pluginsFolderInput = ref('')
const initialized = ref(false)
let portDebounceTimer: ReturnType<typeof setTimeout> | null = null

onMounted(async () => {
  await loadConfig()
  localConfig.value = { ...config.value }
  pluginsFolderInput.value = config.value.pluginsFolder || ''
  await nextTick()
  initialized.value = true
})

watch(() => localConfig.value.port, async () => {
  if (!initialized.value) return
  if (portDebounceTimer) clearTimeout(portDebounceTimer)
  portDebounceTimer = setTimeout(async () => {
    const ok = await saveConfig(localConfig.value)
    if (ok) setTimeout(refreshStatus, 300)
  }, 500)
})

watch(() => localConfig.value.enableUpload, async () => {
  if (initialized.value) {
    const ok = await saveConfig(localConfig.value)
    if (ok) setTimeout(refreshStatus, 300)
  }
})

watch(() => localConfig.value.enableCORS, async () => {
  if (initialized.value) {
    const ok = await saveConfig(localConfig.value)
    if (ok) setTimeout(refreshStatus, 300)
  }
})

async function handleBrowseFolder() {
  const chosen = await browseFolder(
    localConfig.value.publicFolder || localConfig.value.effectivePublicDir || undefined,
    '选择指定文件根目录'
  )
  if (chosen) {
    localConfig.value.publicFolder = chosen
    const ok = await saveConfig(localConfig.value)
    if (ok) {
      showToast(t('toast.folderSaved'), 'success')
      localConfig.value = { ...config.value }
      setTimeout(refreshStatus, 300)
    }
  }
}

async function handleBrowsePluginsFolder() {
  const initial = localConfig.value.pluginsFolder || localConfig.value.effectivePluginsDir
  const chosen = await browseFolder(
    initial || undefined,
    '选择插件根目录'
  )
  if (chosen) {
    pluginsFolderInput.value = chosen
    await setPluginsFolder(chosen)
    localConfig.value = { ...config.value }
    await loadPluginsConfig()
    showToast(t('toast.pluginsFolderSaved'), 'success')
    setTimeout(refreshStatus, 300)
  }
}

async function handleResetPluginsFolder() {
  await resetPluginsFolder()
  pluginsFolderInput.value = ''
  localConfig.value = { ...config.value }
  await loadPluginsConfig()
  showToast(t('toast.pluginsFolderReset'), 'info')
  setTimeout(refreshStatus, 300)
}

async function handleOpenPluginsFolder() {
  await openPluginsFolder()
}

async function handleOpenPublicFolder() {
  await openPublicFolder()
}
</script>