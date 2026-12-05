import { ref } from 'vue'

type ToastType = 'info' | 'success' | 'error'

interface ToastState {
  show: boolean
  message: string
  type: ToastType
}

const toast = ref<ToastState>({
  show: false,
  message: '',
  type: 'info'
})

let autoHideTimer: ReturnType<typeof setTimeout> | null = null

/** 自动消失延迟（毫秒）；error 类型为 null = 不自动消失 */
const AUTO_HIDE_DELAY: Record<ToastType, number | null> = {
  info: 3200,
  success: 3200,
  error: null // 错误提示停留，直到用户点击 ✕
}

export function useToast() {
  function showToast(message: string, type: ToastType = 'info'): void {
    // 清理上一次的定时器（避免快速连续调用时旧 timer 误伤新 toast）
    if (autoHideTimer) {
      clearTimeout(autoHideTimer)
      autoHideTimer = null
    }

    toast.value = { show: true, message, type }

    const delay = AUTO_HIDE_DELAY[type]
    if (delay !== null) {
      autoHideTimer = setTimeout(() => {
        toast.value.show = false
        autoHideTimer = null
      }, delay)
    }
  }

  function hideToast(): void {
    if (autoHideTimer) {
      clearTimeout(autoHideTimer)
      autoHideTimer = null
    }
    toast.value.show = false
  }

  return { toast, showToast, hideToast }
}