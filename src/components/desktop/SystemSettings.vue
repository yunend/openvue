<template>
  <div class="animate-fadeIn" :class="isActive ? 'block' : 'hidden'">
    <div class="bg-primary-50 border-b border-primary-100 px-[26px] py-[22px]">
      <div class="text-[1.05rem] font-bold text-primary-900 mb-4 pb-[10px] border-b border-primary-50">{{ t('system.title') }}</div>
      
      <div class="flex items-center justify-between px-5 py-4 bg-white border border-primary-50 rounded-[10px] mb-[14px]">
        <div class="flex-1">
          <div class="text-base font-semibold text-primary-900 mb-[3px]">{{ t('system.autoStartLabel') }}</div>
          <div class="text-[0.82rem] text-primary-300">{{ t('system.autoStartHint') }}</div>
        </div>
        <div class="flex items-center gap-[14px]">
          <span
            class="text-[0.85rem] font-semibold"
            :class="autoStartEnabled ? 'text-green-700' : 'text-red-700'"
          >
            {{ autoStartEnabled ? t('system.enabled') : t('system.disabled') }}
          </span>
          <label class="toggle-switch">
            <input
              type="checkbox"
              :checked="autoStartEnabled"
              @change="handleToggleAutostart($event)"
            >
            <span class="slider"></span>
          </label>
        </div>
      </div>

      <!-- 重置应用：删除用户配置/插件状态/用户插件文件夹后重启 -->
      <div class="flex items-center justify-between px-5 py-4 bg-red-50 border border-red-200 rounded-[10px]">
        <div class="flex-1">
          <div class="text-base font-semibold text-red-700 mb-[3px]">{{ t('system.resetLabel') }}</div>
          <div class="text-[0.82rem] text-red-400">{{ t('system.resetHint') }}</div>
        </div>
        <button
          @click="handleReset"
          :disabled="resetting"
          class="px-4 py-2 bg-red-600 text-white rounded hover:bg-red-700 transition-colors text-sm disabled:opacity-50 disabled:cursor-not-allowed flex-none"
        >
          {{ resetting ? t('system.resetting') : t('system.reset') }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useSystemSettings } from '../../composables/useSystemSettings'

defineProps({ isActive: Boolean })

const { t } = useI18n()

const {
  autoStartEnabled,
  initAutostartStatus,
  toggleAutostart,
  resetting,
  resetUserData,
} = useSystemSettings()

onMounted(async () => {
  await initAutostartStatus()
})

async function handleReset() {
  if (!confirm(t('system.resetConfirm'))) return
  try {
    await resetUserData()
  } catch {
    // 错误提示已在 composable 内 toast
  }
}

async function handleToggleAutostart(e: Event) {
  const target = e.target as HTMLInputElement
  const originalChecked = !target.checked
  try {
    await toggleAutostart(target.checked)
  } catch (e) {
    target.checked = originalChecked
  }
}
</script>