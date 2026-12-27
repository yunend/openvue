<template>
  <main class="flex-1 flex items-start justify-center py-12 bg-page-bg">
    <div class="w-10/12 max-w-2xl bg-card-bg text-text-primary rounded-lg shadow-lg p-6 border border-border-color">
      <h2 class="text-2xl font-bold mb-4 flex items-center gap-2">💬 {{ t('assistant.title') }}</h2>

      <!-- 输入区 -->
      <form @submit.prevent="handleSend" class="flex gap-2 mb-6">
        <textarea
          v-model="draft"
          :placeholder="t('assistant.placeholder')"
          rows="2"
          class="flex-1 px-3 py-2 border border-border-color bg-page-bg rounded outline-none focus:border-blue-600 resize-none"
        ></textarea>
        <button
          type="submit"
          :disabled="!draft.trim()"
          class="px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 disabled:opacity-50 transition-colors"
        >
          {{ t('assistant.send') }}
        </button>
      </form>

      <!-- 消息列表 -->
      <div v-if="messages.length === 0" class="text-text-secondary text-sm">{{ t('assistant.empty') }}</div>
      <div v-else class="space-y-3">
        <div
          v-for="m in messages"
          :key="m.id"
          class="border border-border-color rounded-lg p-3"
        >
          <div v-if="editingId === m.id">
            <textarea
              v-model="editText"
              rows="2"
              class="w-full px-2 py-1 border border-border-color bg-page-bg rounded resize-none"
            ></textarea>
            <div class="flex gap-2 mt-2">
              <button @click="handleSave(m.id)" class="px-3 py-1 bg-green-600 text-white text-sm rounded hover:bg-green-700">{{ t('assistant.save') }}</button>
              <button @click="editingId = null" class="px-3 py-1 bg-gray-500 text-white text-sm rounded hover:bg-gray-600">{{ t('assistant.cancel') }}</button>
            </div>
          </div>
          <template v-else>
            <div class="whitespace-pre-wrap break-words">{{ m.text }}</div>
            <div class="flex items-center justify-between mt-2">
              <span class="text-xs text-text-secondary">
                {{ formatTime(m.created_at) }}
                <span v-if="m.updated_at !== m.created_at"> · {{ t('assistant.edited') }} {{ formatTime(m.updated_at) }}</span>
              </span>
              <div class="flex gap-1">
                <button @click="startEdit(m)" class="px-2 py-1 text-xs bg-blue-100 text-blue-700 rounded hover:bg-blue-200">{{ t('assistant.edit') }}</button>
                <button @click="handleDelete(m.id)" class="px-2 py-1 text-xs bg-red-100 text-red-700 rounded hover:bg-red-200">{{ t('assistant.delete') }}</button>
              </div>
            </div>
          </template>
        </div>
      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'

const { t, locale } = useI18n()

interface Message {
  id: string
  text: string
  created_at: number
  updated_at: number
}

const messages = ref<Message[]>([])
const draft = ref('')
const editingId = ref<string | null>(null)
const editText = ref('')
let timer: ReturnType<typeof setInterval> | null = null

async function load(): Promise<void> {
  try {
    const res = await fetch('/api/assistant/messages')
    if (res.ok) messages.value = await res.json()
  } catch { /* 网络错误时静默，等待下次轮询 */ }
}

async function handleSend(): Promise<void> {
  const text = draft.value.trim()
  if (!text) return
  const res = await fetch('/api/assistant/messages', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text }),
  })
  if (res.ok) {
    draft.value = ''
    await load()
  }
}

function startEdit(m: Message): void {
  editingId.value = m.id
  editText.value = m.text
}

async function handleSave(id: string): Promise<void> {
  const text = editText.value.trim()
  if (!text) return
  await fetch(`/api/assistant/messages/${id}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text }),
  })
  editingId.value = null
  await load()
}

async function handleDelete(id: string): Promise<void> {
  if (!confirm(t('assistant.confirmDelete'))) return
  await fetch(`/api/assistant/messages/${id}`, { method: 'DELETE' })
  await load()
}

function formatTime(ms: number): string {
  if (!ms) return ''
  const d = new Date(ms)
  const s = locale.value === 'en' ? 'en-US' : 'zh-CN'
  return d.toLocaleString(s, {
    year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit',
  })
}

onMounted(() => {
  load()
  // 每 3 秒轮询：其它电脑/标签页的改动会同步显示
  timer = setInterval(load, 3000)
})

onBeforeUnmount(() => {
  if (timer) clearInterval(timer)
})
</script>