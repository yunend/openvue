import { ref } from 'vue'
import { useToast } from './useToast'
import { i18n } from '../i18n'

export interface AppConfig {
  port: number
  /** 用户自定义 public 根目录；未自定义时为 null */
  publicFolder: string | null
  /** 实际生效的 public 目录（由后端计算返回，只读展示用） */
  effectivePublicDir: string
  enableUpload: boolean
  /** 是否启用 CORS 跨域支持 */
  enableCORS: boolean
  /** 用户自定义插件根目录（后端总返回，无配置时为 null） */
  pluginsFolder: string | null
  /** 实际生效的插件目录（由后端计算返回，只读展示用） */
  effectivePluginsDir: string
}

const config = ref<AppConfig>({
  port: 8005,
  publicFolder: null,
  effectivePublicDir: '',
  enableUpload: false,
  enableCORS: false,
  pluginsFolder: null,
  effectivePluginsDir: ''
})

export function useConfigManager() {
  const { showToast } = useToast()

  async function loadConfig(): Promise<void> {
    try {
      const { invoke } = window.__TAURI__.core
      const cfg = await invoke('get_config') as AppConfig
      config.value = {
        port: cfg.port || 8005,
        publicFolder: cfg.publicFolder ?? null,
        effectivePublicDir: cfg.effectivePublicDir || '',
        enableUpload: !!cfg.enableUpload,
        enableCORS: !!cfg.enableCORS,
        pluginsFolder: cfg.pluginsFolder ?? null,
        effectivePluginsDir: cfg.effectivePluginsDir || ''
      }
    } catch (e) {
      showToast(i18n.global.t('toast.configLoadFailed', { err: String(e) }), 'error')
    }
  }

  async function saveConfig(newConfig: AppConfig): Promise<boolean> {
    const { port, publicFolder, enableUpload, enableCORS } = newConfig

    if (!port || port < 1 || port > 65535) {
      showToast(i18n.global.t('toast.invalidPort'), 'error')
      return false
    }

    try {
      const { invoke } = window.__TAURI__.core
      const msg = await invoke('save_config', {
        port: parseInt(String(port), 10),
        publicFolder: publicFolder || null,
        enableUpload,
        enableCors: enableCORS
      }) as string
      if (msg.startsWith('__RESTART_FAILED__')) {
        const err = msg.slice('__RESTART_FAILED__'.length)
        showToast(i18n.global.t('toast.restartFailed', { err }), 'error')
      }
      // 保存后重新加载，拿到后端计算的 effectivePublicDir
      await loadConfig()
      return true
    } catch (e) {
      showToast(i18n.global.t('toast.saveFailed', { err: String(e) }), 'error')
    }
    return false
  }

  /** 设置插件根目录（独立命令，不通过 save_config） */
  async function setPluginsFolder(folderPath: string): Promise<boolean> {
    try {
      const { invoke } = window.__TAURI__.core
      const msg = await invoke('set_plugins_folder', { folderPath }) as string
      if (msg.startsWith('__RESTART_FAILED__')) {
        const err = msg.slice('__RESTART_FAILED__'.length)
        showToast(i18n.global.t('toast.restartFailed', { err }), 'error')
      }
      await loadConfig()
      return true
    } catch (e) {
      showToast(i18n.global.t('toast.saveFailed', { err: String(e) }), 'error')
    }
    return false
  }

  /** 重置插件根目录为默认 */
  async function resetPluginsFolder(): Promise<boolean> {
    try {
      const { invoke } = window.__TAURI__.core
      const msg = await invoke('reset_plugins_folder') as string
      if (msg.startsWith('__RESTART_FAILED__')) {
        const err = msg.slice('__RESTART_FAILED__'.length)
        showToast(i18n.global.t('toast.restartFailed', { err }), 'error')
      }
      await loadConfig()
      return true
    } catch (e) {
      showToast(i18n.global.t('toast.saveFailed', { err: String(e) }), 'error')
    }
    return false
  }

  /** 用系统文件管理器打开当前插件目录 */
  async function openPluginsFolder(): Promise<void> {
    try {
      const { invoke } = window.__TAURI__.core
      await invoke('open_plugins_folder')
    } catch (e) {
      showToast(i18n.global.t('toast.browseFailed', { err: String(e) }), 'error')
    }
  }

  /** 用系统文件管理器打开当前 public 目录 */
  async function openPublicFolder(): Promise<void> {
    try {
      const { invoke } = window.__TAURI__.core
      await invoke('open_public_folder')
    } catch (e) {
      showToast(i18n.global.t('toast.browseFailed', { err: String(e) }), 'error')
    }
  }

  async function browseFolder(initialDir?: string | null, title?: string): Promise<string | null> {
    try {
      const { invoke } = window.__TAURI__.core
      const chosen = await invoke('choose_folder', {
        initialDir: initialDir || null,
        title: title || null
      }) as string | null
      return chosen
    } catch (e) {
      showToast(i18n.global.t('toast.browseFailed', { err: String(e) }), 'error')
      return null
    }
  }

  return {
    config,
    loadConfig,
    saveConfig,
    browseFolder,
    setPluginsFolder,
    resetPluginsFolder,
    openPluginsFolder,
    openPublicFolder
  }
}