<template>
  <div class="animate-fadeIn" :class="isActive ? 'block' : 'hidden'">
    <div class="bg-primary-50 border-b border-primary-100 px-[26px] py-[22px]">
      <div class="flex items-center justify-between mb-4 pb-[10px] border-b border-primary-50">
        <div class="flex items-center gap-2">
          <span class="text-[1.05rem] font-bold text-primary-900">{{ t('plugins.market.title') }}</span>
          <span v-if="currentSourceLabel" class="text-[0.72rem] text-primary-400 bg-primary-50 px-2 py-0.5 rounded">📦 {{ currentSourceLabel }}</span>
        </div>
        <div class="flex items-center gap-2">
          <button
            class="flex items-center gap-1.5 px-3 py-1.5 text-[0.8rem] font-medium border border-primary-200 bg-white text-primary-600 rounded-[6px] cursor-pointer transition-colors hover:bg-blue-50 hover:border-blue-300"
            @click="openSourceDialog"
          >
            <span>{{ t('plugins.market.manageSources') }}</span>
          </button>
          <button
            class="flex items-center gap-1.5 px-3 py-1.5 text-[0.8rem] font-medium border border-primary-200 bg-white text-primary-600 rounded-[6px] cursor-pointer transition-colors hover:bg-blue-50 hover:border-blue-300 disabled:opacity-60 disabled:cursor-wait"
            :disabled="loading"
            @click="() => handleRefresh()"
          >
            <span>{{ loading ? t('plugins.market.refreshing') : t('plugins.market.refreshList') }}</span>
          </button>
        </div>
      </div>

      <!-- 市场源管理弹窗 -->
      <div v-if="showSourceDialog" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50" @click.self="showSourceDialog = false">
        <div class="bg-white rounded-[12px] shadow-2xl w-[520px] max-w-[90vw] max-h-[80vh] overflow-hidden flex flex-col">
          <div class="px-5 py-3 border-b border-primary-100 flex items-center justify-between">
            <span class="font-bold text-primary-900">{{ t('plugins.market.manageSources') }}</span>
            <button class="text-primary-400 hover:text-primary-600 text-lg cursor-pointer" @click="showSourceDialog = false">✕</button>
          </div>

          <div class="px-5 py-3 flex-1 overflow-y-auto">
            <!-- 源列表 -->
            <div v-if="marketSources.length > 0" class="flex flex-col gap-2 mb-4">
              <div
                v-for="src in marketSources"
                :key="src.id"
                class="flex items-center gap-3 p-3 rounded-[8px] border transition-colors"
                :class="preferredMarketSourceId === src.id || (!preferredMarketSourceId && src.id === 'gh-proxy')
                  ? 'border-blue-300 bg-blue-50'
                  : 'border-primary-100 hover:border-primary-200 bg-white'"
              >
                <div class="flex-1 min-w-0">
                  <div class="flex items-center gap-2">
                    <span class="font-medium text-primary-900 text-[0.88rem] truncate">{{ src.label }}</span>
                    <span v-if="src.builtin" class="text-[0.65rem] text-blue-500 bg-blue-100 px-1.5 py-0.5 rounded">内置</span>
                    <span v-if="preferredMarketSourceId === src.id || (!preferredMarketSourceId && src.id === 'gh-proxy')" class="text-[0.65rem] text-green-600 bg-green-100 px-1.5 py-0.5 rounded">当前</span>
                  </div>
                  <div class="text-[0.72rem] text-primary-400 truncate mt-0.5">{{ src.url }}</div>
                </div>
                <div class="flex items-center gap-1.5 shrink-0">
                  <button
                    v-if="preferredMarketSourceId !== src.id && !(preferredMarketSourceId === null && src.id === 'gh-proxy')"
                    class="px-2 py-1 text-[0.72rem] bg-blue-500 text-white border-none rounded cursor-pointer hover:bg-blue-600"
                    @click="handleSelectMarketSource(src.id)"
                  >{{ t('plugins.market.useThisSource') }}</button>
                  <button
                    v-if="!src.builtin"
                    class="px-2 py-1 text-[0.72rem] bg-red-500 text-white border-none rounded cursor-pointer hover:bg-red-600"
                    @click="handleRemoveMarketSource(src.id)"
                  >{{ t('plugins.market.delete') }}</button>
                </div>
              </div>
            </div>

            <!-- 添加新源 -->
            <div class="border-t border-primary-100 pt-3">
              <div class="text-[0.8rem] font-medium text-primary-600 mb-2">{{ t('plugins.market.addCustomSource') }}</div>
              <div class="flex flex-col gap-2">
                <input
                  v-model="newSourceLabel"
                  :placeholder="t('plugins.market.sourceLabelPlaceholder')"
                  class="w-full text-[0.82rem] border border-primary-200 rounded px-3 py-2 bg-white outline-none focus:border-blue-400"
                />
                <input
                  v-model="newSourceUrl"
                  :placeholder="t('plugins.market.sourceUrlPlaceholder')"
                  class="w-full text-[0.82rem] border border-primary-200 rounded px-3 py-2 bg-white outline-none focus:border-blue-400"
                />
                <button
                  class="px-3 py-1.5 text-[0.8rem] font-medium bg-green-500 text-white border-none rounded cursor-pointer hover:bg-green-600 disabled:opacity-50 disabled:cursor-wait"
                  :disabled="savingSourceList || !newSourceLabel.trim() || !newSourceUrl.trim()"
                  @click="handleAddMarketSource"
                >
                  {{ t('plugins.market.addSource') }}
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- 下载源偏好切换 -->
      <div class="mb-4 px-1 flex items-center gap-3 flex-wrap">
        <span class="text-[0.82rem] text-primary-500 font-medium">{{ t('plugins.market.globalSource') }}</span>
        <div class="flex gap-1 bg-white border border-primary-200 rounded-[8px] overflow-hidden">
          <button
            v-for="src in downloadSources.filter(s => !s.url || s.builtin)"
            :key="src.label"
            class="px-4 py-1.5 text-[0.82rem] font-medium border-none cursor-pointer transition-colors"
            :class="preferredSource === src.label
              ? 'bg-blue-500 text-white'
              : 'bg-transparent text-primary-600 hover:bg-primary-50'"
            @click="setPreferredSource(src.label)"
          >{{ src.label }}</button>
          <button
            v-for="src in downloadSources.filter(s => s.url && !s.builtin)"
            :key="src.label"
            class="px-4 py-1.5 text-[0.82rem] font-medium border-none cursor-pointer transition-colors border-l border-primary-200"
            :class="preferredSource === src.label
              ? 'bg-green-500 text-white'
              : 'bg-transparent text-primary-600 hover:bg-green-50'"
            @click="setPreferredSource(src.label)"
            title="{{ src.url }}"
          >🆕 {{ src.label }}</button>
        </div>
        <button
          class="px-2 py-1 text-[0.75rem] text-primary-500 border border-primary-200 rounded cursor-pointer hover:bg-blue-50 hover:border-blue-300"
          @click="openDownloadSourceDialog"
        >{{ t('plugins.market.manageDownloadSources') }}</button>
        <span v-if="savingSource" class="text-[0.75rem] text-primary-400">{{ t('plugins.market.saving') }}</span>
      </div>

      <!-- 下载源管理弹窗 -->
      <div v-if="showDownloadSourceDialog" class="fixed inset-0 bg-black/40 flex items-center justify-center z-50" @click.self="showDownloadSourceDialog = false">
        <div class="bg-white rounded-[12px] shadow-2xl w-[520px] max-w-[90vw] max-h-[80vh] overflow-hidden flex flex-col">
          <div class="px-5 py-3 border-b border-primary-100 flex items-center justify-between">
            <span class="font-bold text-primary-900">{{ t('plugins.market.manageDownloadSources') }}</span>
            <button class="text-primary-400 hover:text-primary-600 text-lg cursor-pointer" @click="showDownloadSourceDialog = false">✕</button>
          </div>

          <div class="px-5 py-3 flex-1 overflow-y-auto">
            <div v-if="downloadSources.length > 0" class="flex flex-col gap-2 mb-4">
              <div
                v-for="src in downloadSources"
                :key="src.label"
                class="flex items-center gap-3 p-3 rounded-[8px] border transition-colors"
                :class="preferredSource === src.label
                  ? 'border-blue-300 bg-blue-50'
                  : 'border-primary-100 hover:border-primary-200 bg-white'"
              >
                <div class="flex-1 min-w-0">
                  <div class="flex items-center gap-2">
                    <span class="font-medium text-primary-900 text-[0.88rem] truncate">{{ src.label }}</span>
                    <span v-if="src.builtin" class="text-[0.65rem] text-blue-500 bg-blue-100 px-1.5 py-0.5 rounded">{{ t('plugins.market.downloadSourceBuiltin') }}</span>
                    <span v-if="preferredSource === src.label" class="text-[0.65rem] text-green-600 bg-green-100 px-1.5 py-0.5 rounded">{{ t('plugins.market.downloadSourceCurrent') }}</span>
                  </div>
                  <div v-if="src.url" class="text-[0.72rem] text-primary-400 truncate mt-0.5">{{ src.url }}</div>
                  <div v-else class="text-[0.72rem] text-primary-300 truncate mt-0.5">({{ t('plugins.market.useDefaultFromMarket') }})</div>
                </div>
                <div class="flex items-center gap-1.5 shrink-0">
                  <button
                    v-if="preferredSource !== src.label"
                    class="px-2 py-1 text-[0.72rem] bg-blue-500 text-white border-none rounded cursor-pointer hover:bg-blue-600"
                    @click="setPreferredSource(src.label)"
                  >{{ t('plugins.market.useThisSource') }}</button>
                  <button
                    v-if="!src.builtin"
                    class="px-2 py-1 text-[0.72rem] bg-red-500 text-white border-none rounded cursor-pointer hover:bg-red-600"
                    @click="handleRemoveDownloadSource(src.label)"
                  >{{ t('plugins.market.delete') }}</button>
                </div>
              </div>
            </div>

            <div class="border-t border-primary-100 pt-3">
              <div class="text-[0.8rem] font-medium text-primary-600 mb-2">{{ t('plugins.market.addCustomDownloadSource') }}</div>
              <div class="flex flex-col gap-2">
                <input
                  v-model="newDownloadLabel"
                  :placeholder="t('plugins.market.sourceLabelPlaceholder')"
                  class="w-full text-[0.82rem] border border-primary-200 rounded px-3 py-2 bg-white outline-none focus:border-blue-400"
                />
                <input
                  v-model="newDownloadUrl"
                  :placeholder="t('plugins.market.downloadUrlPlaceholder')"
                  class="w-full text-[0.82rem] border border-primary-200 rounded px-3 py-2 bg-white outline-none focus:border-blue-400"
                />
                <button
                  class="px-3 py-1.5 text-[0.8rem] font-medium bg-green-500 text-white border-none rounded cursor-pointer hover:bg-green-600 disabled:opacity-50 disabled:cursor-wait"
                  :disabled="savingDownloadSource || !newDownloadLabel.trim() || !newDownloadUrl.trim()"
                  @click="handleAddDownloadSource"
                >{{ savingDownloadSource ? t('plugins.market.saving') : t('plugins.market.downloadSourceAdd') }}</button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- 市场源管理弹窗 -->
      <div v-if="loading" class="text-primary-500 py-8 text-center">{{ t('plugins.market.loading') }}</div>

      <!-- 加载失败 -->
      <div v-else-if="error" class="text-red-500 py-4">
        ❌ {{ error }}
        <button class="ml-3 px-3 py-1 text-sm bg-blue-500 text-white border-none rounded cursor-pointer hover:bg-blue-600" @click="() => fetchAll()">{{ t('plugins.market.retry') }}</button>
      </div>

      <!-- 列表 -->
      <div v-else-if="plugins.length === 0" class="text-primary-400 py-8 text-center">{{ t('plugins.market.empty') }}</div>

      <div v-else class="grid gap-4" style="grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));">
        <div v-for="p in plugins" :key="p.id" class="bg-white border border-primary-100 rounded-[10px] p-4 flex flex-col gap-3">
          
          <!-- 头部：名称 + 版本 + 状态标签 -->
          <div class="flex items-start justify-between gap-2">
            <div class="font-bold text-primary-900 text-[0.95rem] leading-snug flex-1">{{ p.name }}</div>
            <div class="flex items-center gap-1.5 shrink-0">
              <span class="text-[0.75rem] text-primary-400 bg-primary-50 px-2 py-0.5 rounded">{{ t('plugins.market.versionPrefix', { version: p.version }) }}</span>
              <span v-if="installStatus[p.id]?.installed && !needsUpdate(p.id)" class="text-[0.7rem] bg-green-100 text-green-700 px-1.5 py-0.5 rounded font-medium">{{ t('plugins.market.installed') }}</span>
              <span v-else-if="needsUpdate(p.id)" class="text-[0.7rem] bg-yellow-100 text-yellow-700 px-1.5 py-0.5 rounded font-medium">{{ t('plugins.market.canUpdate') }}</span>
            </div>
          </div>

          <!-- 描述 -->
          <div class="text-[0.82rem] text-primary-500 leading-relaxed">{{ p.description || t('plugins.market.noDesc') }}</div>

          <!-- 扩展名标签 -->
          <div class="flex flex-wrap gap-1.5">
            <span v-for="ext in (p.extensions || [])" :key="ext" class="text-[0.72rem] bg-blue-50 text-blue-600 px-2 py-0.5 rounded font-medium">.{{ ext }}</span>
          </div>

          <!-- 大小 -->
          <div class="text-[0.75rem] text-primary-400">
            <span v-if="p.sizeBytes">{{ t('plugins.market.sizeInfo', { size: formatSize(p.sizeBytes), format: p.archiveFormat || 'zip' }) }}</span>
          </div>

          <!-- 下载源选择 -->
          <div v-if="p.downloadSources && p.downloadSources.length > 0" class="flex items-center gap-2">
            <span class="text-[0.75rem] text-primary-500 shrink-0">{{ t('plugins.market.selectSource') }}</span>
            <select
              v-model="selectedSources[p.id]"
              class="flex-1 text-[0.8rem] border border-primary-200 rounded px-2 py-1 bg-white text-primary-800 outline-none focus:border-blue-400"
            >
              <option v-for="ds in p.downloadSources" :key="ds.label" :value="ds.label">
                {{ ds.label }}{{ ds.priority === 1 ? t('plugins.market.downloadPrioritySuffix') : '' }}
              </option>
            </select>
          </div>
          <div v-else class="text-[0.75rem] text-red-400">{{ t('plugins.market.noSource') }}</div>

          <!-- 下载进度条 -->
          <div v-if="downloadingProgress[p.id]" class="flex flex-col gap-1">
            <div class="w-full h-2 bg-primary-100 rounded-full overflow-hidden">
              <div
                class="h-full rounded-full transition-all duration-200 ease-out"
                :style="{ width: Math.min(downloadingProgress[p.id]?.percentage || 0, 100) + '%' }"
                :class="progressBarColor(downloadingProgress[p.id]?.stage || '')"
              ></div>
            </div>
            <div class="flex justify-between text-[0.7rem] text-primary-400">
              <span>{{ progressStageLabel(downloadingProgress[p.id]?.stage || '') }}</span>
              <span v-if="downloadingProgress[p.id]?.percentage != null">{{ Math.round(downloadingProgress[p.id]!.percentage) }}%</span>
            </div>
          </div>

          <!-- 按钮组 -->
          <div class="mt-auto pt-2 flex gap-2">
            <!-- 未安装 → 下载 -->
            <button
              v-if="!installStatus[p.id]?.installed"
              class="flex-1 px-3 py-2 text-[0.85rem] font-semibold border-none rounded-[8px] cursor-pointer transition-colors bg-blue-500 text-white hover:bg-blue-600 disabled:bg-blue-100 disabled:text-blue-400 disabled:cursor-wait"
              :disabled="!!downloadingProgress[p.id]"
              @click="handleDownload(p)"
            >
              {{ downloadingProgress[p.id] ? t('plugins.market.downloading') : t('plugins.market.download') }}
            </button>

            <!-- 已安装且需更新 → 更新 -->
            <button
              v-if="needsUpdate(p.id)"
              class="flex-1 px-3 py-2 text-[0.85rem] font-semibold border-none rounded-[8px] cursor-pointer transition-colors bg-yellow-500 text-white hover:bg-yellow-600 disabled:bg-yellow-100 disabled:text-yellow-400 disabled:cursor-wait"
              :disabled="!!downloadingProgress[p.id]"
              @click="handleUpdate(p)"
            >
              {{ downloadingProgress[p.id] ? t('plugins.market.updating') : t('plugins.market.update') }}
            </button>

            <!-- 已安装 → 卸载 -->
            <button
              v-if="installStatus[p.id]?.installed"
              class="px-3 py-2 text-[0.85rem] font-semibold border border-red-300 text-red-500 rounded-[8px] cursor-pointer transition-colors hover:bg-red-50"
              :disabled="!!downloadingProgress[p.id]"
              @click="handleUninstall(p)"
            >
              {{ t('plugins.market.uninstall') }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, onUnmounted, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useToast } from '../../composables/useToast'

const { t } = useI18n()
const { showToast } = useToast()

defineProps<{ isActive: boolean }>()

// ========== 类型定义 ==========

interface MarketSource {
  id: string
  label: string
  url: string
  builtin: boolean
}

interface DownloadSource {
  label: string
  url: string
  priority: number
}

interface PluginMeta {
  id: string
  name: string
  version: string
  description: string
  extensions: string[]
  urlTemplate: string
  homepage?: string
  downloadSources: DownloadSource[]
  sha256?: string
  archiveFormat?: string
  sizeBytes?: number
  publishedAt?: string
}

interface InstallStatus {
  installed: boolean
  version: string
  sha256?: string
  publishedAt?: string
}

interface ProgressInfo {
  percentage: number
  stage: string
  message: string
}

// ========== 状态 ==========

const loading = ref(false)
const error = ref('')
const plugins = ref<PluginMeta[]>([])
const installStatus = reactive<Record<string, InstallStatus>>({})
const downloadingProgress = reactive<Record<string, ProgressInfo>>({})
const selectedSources = reactive<Record<string, string>>({})

// 插件市场源管理
const marketSources = ref<MarketSource[]>([])
const preferredMarketSourceId = ref<string | null>(null)
const showSourceDialog = ref(false)
const newSourceLabel = ref('')
const newSourceUrl = ref('')
const savingSourceList = ref(false)

// 当前选中的市场源（计算属性）
const currentMarketSource = computed(() => {
  if (preferredMarketSourceId.value) {
    return marketSources.value.find(s => s.id === preferredMarketSourceId.value)
  }
  return marketSources.value.find(s => s.id === 'gh-proxy')
    || marketSources.value[0]
})
const currentIndexUrl = computed(() => currentMarketSource.value?.url || '')
const currentSourceLabel = computed(() => currentMarketSource.value?.label || '')

// 下载源偏好
const preferredSource = ref('')
const savingSource = ref(false)
const downloadSources = ref<{ label: string; url: string; builtin: boolean; priority: number }[]>([])
const showDownloadSourceDialog = ref(false)
const newDownloadLabel = ref('')
const newDownloadUrl = ref('')
const savingDownloadSource = ref(false)

// ========== 方法 ==========

/// 判断插件是否需要更新
function needsUpdate(id: string): boolean {
  const st = installStatus[id]
  if (!st?.installed) return false
  const p = plugins.value.find(x => x.id === id)
  if (!p) return false
  // 版本不同 → 不更新（仅同一版本间比较 hash/日期）
  if (st.version !== p.version) return false
  // 同版本且 hash 一致 → 已是最新
  if (p.sha256 && st.sha256 && st.sha256 === p.sha256) return false
  if (!p.sha256 || !st.sha256) return false
  // 同版本但 hash 不同 → 比较日期，仅远程日期晚于本地才更新
  if (!p.publishedAt) return false
  if (!st.publishedAt) return true
  return p.publishedAt > st.publishedAt
}

/// 获取所有插件ID，批量查询安装状态
async function refreshInstallStatus() {
  const ids = plugins.value.map(p => p.id)
  if (ids.length === 0) return
  try {
    const { invoke } = window.__TAURI__.core
    const statuses = await invoke('get_plugins_install_status', { pluginIds: ids }) as Record<string, InstallStatus>
    for (const [id, st] of Object.entries(statuses)) {
      installStatus[id] = st
    }
  } catch (e: any) {
    console.error('refreshInstallStatus 失败:', e)
  }
}

/// 加载下载源列表（内置 + 用户自定义）
async function loadDownloadSources() {
  try {
    const { invoke } = window.__TAURI__.core
    const result = await invoke('get_download_sources') as {
      sources: { label: string; url: string; builtin: boolean; priority: number }[]
      preferredLabel: string | null
    }
    downloadSources.value = result.sources
    // 如果偏好源不在列表里了（可能被删除），清空
    if (preferredSource.value && !result.sources.some(s => s.label === preferredSource.value)) {
      preferredSource.value = ''
    }
  } catch (e: any) {
    console.error('加载下载源列表失败:', e)
  }
}

/// 打开下载源管理弹窗
function openDownloadSourceDialog() {
  newDownloadLabel.value = ''
  newDownloadUrl.value = ''
  showDownloadSourceDialog.value = true
}

/// 添加自定义下载源
async function handleAddDownloadSource() {
  if (!newDownloadLabel.value.trim() || !newDownloadUrl.value.trim()) return
  savingDownloadSource.value = true
  try {
    const { invoke } = window.__TAURI__.core
    await invoke('add_custom_download_source', {
      label: newDownloadLabel.value.trim(),
      url: newDownloadUrl.value.trim(),
    })
    await loadDownloadSources()
    newDownloadLabel.value = ''
    newDownloadUrl.value = ''
    showToast(t('plugins.market.downloadSourceAdded', { name: newDownloadLabel.value }), 'success')
  } catch (e: any) {
    showToast(t('plugins.market.downloadSourceFailed', { msg: e.message || String(e) }), 'error')
  } finally {
    savingDownloadSource.value = false
  }
}

/// 删除自定义下载源
async function handleRemoveDownloadSource(label: string) {
  if (!confirm(t('plugins.market.downloadSourceDeleteConfirm', { label }))) return
  try {
    const { invoke } = window.__TAURI__.core
    await invoke('remove_custom_download_source', { label })
    await loadDownloadSources()
    showToast(t('plugins.market.downloadSourceDeleted', { name: label }), 'success')
  } catch (e: any) {
    showToast(t('plugins.market.downloadSourceFailed', { msg: e.message || String(e) }), 'error')
  }
}

/// 加载用户偏好的下载源标签
async function loadPreferredSource() {
  try {
    const { invoke } = window.__TAURI__.core
    const pref = await invoke('get_preferred_download_source') as string | null
    preferredSource.value = pref || ''
  } catch (e: any) {
    console.error('加载下载源偏好失败:', e)
  }
}

/// 切换下载源偏好并保存
async function setPreferredSource(label: string) {
  if (savingSource.value || label === preferredSource.value) return
  savingSource.value = true
  try {
    const { invoke } = window.__TAURI__.core
    await invoke('set_preferred_download_source', { label })
    preferredSource.value = label
    showToast(t('plugins.market.preferredSourceSaved', { label }), 'success')
    // 重新为每个插件选中偏好源（若有）
    applyPreferredSourceToAll()
  } catch (e: any) {
    showToast(t('plugins.market.preferredSourceFailed', { msg: e.message || String(e) }), 'error')
  } finally {
    savingSource.value = false
  }
}

/// 将偏好源应用到所有插件的下载源选择框
function applyPreferredSourceToAll() {
  const pref = preferredSource.value
  if (!pref) return
  for (const p of plugins.value) {
    if (!p.downloadSources || p.downloadSources.length === 0) continue
    // 优先选与用户偏好匹配的源
    const matched = p.downloadSources.find(ds => ds.label === pref)
    if (matched) {
      selectedSources[p.id] = matched.label
    } else {
      // 没有匹配则按 priority 选择
      const sorted = [...p.downloadSources].sort((a, b) => a.priority - b.priority)
      selectedSources[p.id] = sorted[0].label
    }
  }
}

/// 获取插件市场源列表
async function loadMarketSources() {
  try {
    const { invoke } = window.__TAURI__.core
    const result = await invoke('get_market_sources') as { sources: MarketSource[]; preferredId: string | null }
    marketSources.value = result.sources
    preferredMarketSourceId.value = result.preferredId
  } catch (e: any) {
    console.error('加载市场源列表失败:', e)
  }
}

function openSourceDialog() {
  newSourceLabel.value = ''
  newSourceUrl.value = ''
  showSourceDialog.value = true
}

async function handleSelectMarketSource(id: string) {
  if (savingSourceList.value) return
  savingSourceList.value = true
  try {
    const { invoke } = window.__TAURI__.core
    const result = await invoke('set_preferred_market_source', { id }) as { sources: MarketSource[]; preferredId: string | null }
    marketSources.value = result.sources
    preferredMarketSourceId.value = result.preferredId
    showToast(t('plugins.market.sourceSwitched', { source: currentSourceLabel.value }), 'success')
    if (currentIndexUrl.value) await fetchAll(true)
  } catch (e: any) {
    showToast(t('plugins.market.sourceSwitchFailed', { msg: e.message || String(e) }), 'error')
  } finally {
    savingSourceList.value = false
  }
}

async function handleAddMarketSource() {
  if (savingSourceList.value) return
  savingSourceList.value = true
  try {
    const { invoke } = window.__TAURI__.core
    const result = await invoke('add_market_source', { label: newSourceLabel.value.trim(), url: newSourceUrl.value.trim() }) as { sources: MarketSource[]; preferredId: string | null }
    marketSources.value = result.sources
    preferredMarketSourceId.value = result.preferredId
    newSourceLabel.value = ''
    newSourceUrl.value = ''
    showToast(t('plugins.market.sourceAdded'), 'success')
  } catch (e: any) {
    showToast(t('plugins.market.sourceAddFailed', { msg: e.message || String(e) }), 'error')
  } finally {
    savingSourceList.value = false
  }
}

async function handleRemoveMarketSource(id: string) {
  if (savingSourceList.value) return
  savingSourceList.value = true
  try {
    const { invoke } = window.__TAURI__.core
    const result = await invoke('remove_market_source', { id }) as { sources: MarketSource[]; preferredId: string | null }
    marketSources.value = result.sources
    preferredMarketSourceId.value = result.preferredId
    showToast(t('plugins.market.sourceDeleted'), 'info')
  } catch (e: any) {
    showToast(t('plugins.market.sourceDeleteFailed', { msg: e.message || String(e) }), 'error')
  } finally {
    savingSourceList.value = false
  }
}

/// 获取插件市场数据 + 安装状态
async function fetchAll(showSuccessToast = false) {
  if (!currentIndexUrl.value) {
    error.value = t('plugins.market.noSourceAvailable')
    loading.value = false
    return
  }
  loading.value = true
  error.value = ''
  try {
    const { invoke } = window.__TAURI__.core
    const data = await invoke('fetch_plugins_index', { url: currentIndexUrl.value }) as PluginMeta[]
    plugins.value = data

    // 先加载用户偏好
    await loadPreferredSource()

    // 初始化下载源选择（优先用用户偏好，其次按 priority）
    applyPreferredSourceToAll()

    // 查询安装状态（含本地插件目录扫描）
    await refreshInstallStatus()

    if (showSuccessToast) {
      showToast(
        t('plugins.market.refreshSuccess', { count: plugins.value.length }),
        'success'
      )
    }
  } catch (e: any) {
    error.value = e.message || String(e)
    if (showSuccessToast) {
      showToast(t('plugins.market.refreshFailed', { msg: e.message || String(e) }), 'error')
    }
  } finally {
    loading.value = false
  }
}

/// 手动点击刷新按钮：重新扫描 + 重新获取远程 index + 显示状态
async function handleRefresh() {
  if (loading.value) return
  await fetchAll(true)
}

/// 下载安装插件
async function handleDownload(p: PluginMeta) {
  const payload: PluginMeta = {
    ...p,
    // 只保留用户选择的下载源
    downloadSources: p.downloadSources.filter(ds => ds.label === selectedSources[p.id]),
  }

  downloadingProgress[p.id] = { percentage: 0, stage: 'resolving', message: t('plugins.market.stageResolving') }

  try {
    const { invoke } = window.__TAURI__.core
    await invoke('download_and_install_plugin', { pluginJson: payload })
    showToast(t('plugins.market.installSuccess', { name: p.name }), 'success')
    delete downloadingProgress[p.id]
    // 小延迟确保后端文件扫描完成
    await new Promise(r => setTimeout(r, 300))
    await refreshInstallStatus()
    window.dispatchEvent(new CustomEvent('plugin-installed'))
  } catch (e: any) {
    showToast(t('plugins.market.installFailed', { msg: e.message || String(e) }), 'error')
    delete downloadingProgress[p.id]
  }
}

/// 更新插件
async function handleUpdate(p: PluginMeta) {
  const payload: PluginMeta = {
    ...p,
    downloadSources: p.downloadSources.filter(ds => ds.label === selectedSources[p.id]),
  }

  downloadingProgress[p.id] = { percentage: 0, stage: 'downloading', message: t('plugins.market.updating') }

  try {
    const { invoke } = window.__TAURI__.core
    await invoke('download_and_install_plugin', { pluginJson: payload })
    showToast(t('plugins.market.updateSuccess', { name: p.name, version: p.version }), 'success')
    delete downloadingProgress[p.id]
    await new Promise(r => setTimeout(r, 300))
    await refreshInstallStatus()
    window.dispatchEvent(new CustomEvent('plugin-installed'))
  } catch (e: any) {
    showToast(t('plugins.market.updateFailed', { msg: e.message || String(e) }), 'error')
    delete downloadingProgress[p.id]
  }
}

/// 卸载插件
async function handleUninstall(p: PluginMeta) {
  try {
    const { invoke } = window.__TAURI__.core
    await invoke('uninstall_plugin_command', { pluginId: p.id })
    showToast(t('plugins.market.uninstallSuccess', { name: p.name }), 'info')
    delete installStatus[p.id]
    window.dispatchEvent(new CustomEvent('plugin-installed'))
  } catch (e: any) {
    showToast(t('plugins.market.uninstallFailed', { msg: e.message || String(e) }), 'error')
  }
}

// ========== 进度事件监听（Tauri 事件必须用 listen） ==========

function handleProgressEvent(payload: ProgressInfo & { pluginId: string }) {
  if (payload && payload.pluginId) {
    downloadingProgress[payload.pluginId] = {
      percentage: payload.percentage,
      stage: payload.stage,
      message: payload.message,
    }
    if (payload.stage === 'done') {
      setTimeout(() => delete downloadingProgress[payload.pluginId], 1000)
    }
  }
}

// ========== 辅助函数 ==========

function progressBarColor(stage: string): string {
  switch (stage) {
    case 'downloading': return 'bg-blue-400'
    case 'verifying': return 'bg-green-400'
    case 'extracting': return 'bg-purple-400'
    case 'installing': return 'bg-orange-400'
    case 'done': return 'bg-green-500'
    default: return 'bg-blue-300'
  }
}

function progressStageLabel(stage: string): string {
  switch (stage) {
    case 'resolving': return t('plugins.market.stageResolving')
    case 'downloading': return t('plugins.market.stageDownloading')
    case 'verifying': return t('plugins.market.stageVerifying')
    case 'extracting': return t('plugins.market.stageExtracting')
    case 'installing': return t('plugins.market.stageInstalling')
    case 'done': return t('plugins.market.stageDone')
    default: return stage
  }
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

// ========== 生命周期 ==========

let unlistenProgress: (() => void) | null = null
let unlistenInstalled: (() => void) | null = null

onMounted(async () => {
  await loadMarketSources()
  await loadDownloadSources()
  fetchAll()

  // 使用 Tauri 的 listen() 监听后端事件
  try {
    const { listen } = await import('@tauri-apps/api/event')
    unlistenProgress = await listen<ProgressInfo & { pluginId: string }>(
      'plugin-download-progress',
      (event) => { handleProgressEvent(event.payload) }
    )
    unlistenInstalled = await listen('plugin-installed', () => refreshInstallStatus())
  } catch (_) {
    // 非 Tauri 环境（如浏览器开发模式）忽略
  }
})

onUnmounted(() => {
  unlistenProgress?.()
  unlistenInstalled?.()
})
</script>