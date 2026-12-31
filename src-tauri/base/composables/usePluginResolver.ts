import { ref } from 'vue'

interface PluginHandler {
  handlerId: string
  pluginId?: string
  urlTemplate?: string
  description?: string
  name?: string
}

interface ExtensionConfig {
  handlers: PluginHandler[]
  activeHandlerId?: string | null
}

interface PluginsData {
  extensions: Record<string, ExtensionConfig>
}

export function usePluginResolver() {
  const pluginsMap = ref<Record<string, ExtensionConfig>>({})

  async function loadPluginsMap(): Promise<void> {
    try {
      const response = await fetch('/api/plugins')
      if (response.ok) {
        const data: PluginsData = await response.json()
        const raw = data.extensions || ({} as Record<string, ExtensionConfig>)
        const normalized: Record<string, ExtensionConfig> = {}

        for (const ext of Object.keys(raw)) {
          const v = raw[ext]
          if (Array.isArray((v as ExtensionConfig).handlers)) {
            normalized[ext] = v as ExtensionConfig
          } else {
            // 兼容旧格式（理论上已不存在，但保留容错）
            const anyV = v as unknown as Record<string, unknown>
            const hId = (anyV.pluginId as string) || 'default'
            normalized[ext] = {
              handlers: [{
                handlerId: hId,
                pluginId: anyV.pluginId as string | undefined,
                urlTemplate: anyV.urlTemplate as string | undefined,
                description: anyV.description as string | undefined,
                name: anyV.name as string | undefined,
              }],
              activeHandlerId: null,
            }
          }
        }

        pluginsMap.value = normalized
        const totalHandlers = Object.values(normalized).reduce((a, c) => a + c.handlers.length, 0)

      } else {
        console.warn('获取 /api/plugins 失败:', response.status)
      }
    } catch (e) {
      console.warn('加载插件配置失败（不影响使用，降级为浏览器默认打开）:', e)
    }
  }

  /**
   * 根据指定 handler + publicPath 拼出插件打开 URL
   * handler 缺 urlTemplate/pluginId 时返回 null
   */
  function buildHandlerUrl(handler: PluginHandler | undefined, publicPath: string): string | null {
    if (!handler) return null
    const tpl = handler.urlTemplate
    const pid = handler.pluginId
    if (!tpl || !pid) return null
    return tpl
      .replace(/\{pluginId\}/g, pid)
      .replace(/\{publicPath\}/g, publicPath)
  }

  /**
   * 返回某扩展名下所有真正可打开的 handler（必须有 pluginId）
   * 供信息弹窗的“打开方式”下拉使用；“浏览器默认”由前端作为额外选项
   */
  function getHandlersForExt(ext: string): PluginHandler[] {
    if (!ext) return []
    const cfg = pluginsMap.value[ext.toLowerCase()]
    if (!cfg || !cfg.handlers) return []
    return cfg.handlers.filter(h => h.pluginId)
  }

  /**
   * 根据扩展名 + publicPath 算出【当前激活处理器】对应的插件打开 URL
   * activeHandlerId === null → 走浏览器默认
   * activeHandlerId 有值 → 找对应 handler，有 urlTemplate+pluginId 才返回 URL
   */
  function resolvePluginUrl(ext: string, publicPath: string): string | null {
    if (!ext) return null

    const key = ext.toLowerCase()
    const cfg = pluginsMap.value[key]
    if (!cfg || !cfg.handlers?.length) return null

    // activeHandlerId 为 null → 浏览器默认
    const activeId = cfg.activeHandlerId
    if (!activeId) return null

    const handler = cfg.handlers.find(h => h.handlerId === activeId)
    return buildHandlerUrl(handler, publicPath)
  }

  return {
    pluginsMap,
    loadPluginsMap,
    resolvePluginUrl,
    getHandlersForExt,
    buildHandlerUrl,
  }
}