import { ref, type Ref } from 'vue'
import { useToast } from './useToast'
import { useServerControl } from './useServerControl'
import { i18n } from '../i18n'

interface UseSystemSettingsReturn {
  autoStartEnabled: Ref<boolean>
  initAutostartStatus: () => Promise<void>
  toggleAutostart: (shouldEnable: boolean) => Promise<void>
  hideToTray: () => Promise<void>
  quitApp: () => Promise<boolean>
  resetting: Ref<boolean>
  resetUserData: () => Promise<void>
}

const autoStartEnabled = ref(false)
const resetting = ref(false)

export function useSystemSettings(): UseSystemSettingsReturn {
  const { showToast } = useToast()
  const { isRunning } = useServerControl()

  async function initAutostartStatus(): Promise<void> {
    try {
      const { invoke } = window.__TAURI__.core
      autoStartEnabled.value = await invoke('plugin:autostart|is_enabled') as boolean
    } catch (e) {
      console.error('获取自启动状态失败:', e)
    }
  }

  async function toggleAutostart(shouldEnable: boolean): Promise<void> {
    try {
      const { invoke } = window.__TAURI__.core
      if (shouldEnable) {
        await invoke('plugin:autostart|enable')
      } else {
        await invoke('plugin:autostart|disable')
      }
      autoStartEnabled.value = shouldEnable
    } catch (e) {
      showToast(i18n.global.t('toast.operationFailed', { err: String(e) }), 'error')
      throw e
    }
  }

  async function hideToTray(): Promise<void> {
    try {
      const { invoke } = window.__TAURI__.core
      await invoke('hide_window')
    } catch (e) {
      showToast(i18n.global.t('toast.hideFailed', { err: String(e) }), 'error')
    }
  }

  async function quitApp(): Promise<boolean> {
    if (isRunning.value && !confirm(i18n.global.t('toast.quitConfirm'))) {
      return false
    }

    try {
      const { invoke } = window.__TAURI__.core
      await invoke('quit_app')
      return true
    } catch (e) {
      console.error(e)
      return false
    }
  }

  

  async function resetUserData(): Promise<void> {
    resetting.value = true
    try {
      const { invoke } = window.__TAURI__.core
      // 后端会删除配置/插件状态/用户插件文件夹并调用 app.restart()，
      // 进程随即重启，这里的 await 实际上不会正常返回
      await invoke('reset_user_data_and_restart')
    } catch (e) {
      resetting.value = false
      showToast(i18n.global.t('toast.operationFailed', { err: String(e) }), 'error')
      throw e
    }
  }

  return {
    autoStartEnabled,
    initAutostartStatus,
    toggleAutostart,
    hideToTray,
    quitApp,
    resetting,
    resetUserData,
  }
}