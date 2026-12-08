// vite.config.ts
import { defineConfig } from "file:///E:/dev/test-tauri/tauri-app/node_modules/vite/dist/node/index.js";
import vue from "file:///E:/dev/test-tauri/tauri-app/node_modules/@vitejs/plugin-vue/dist/index.mjs";
import { resolve } from "path";
var __vite_injected_original_dirname = "E:\\dev\\test-tauri\\tauri-app";
var vite_config_default = defineConfig(({ mode }) => {
  const isDesktop = mode === "desktop";
  const isWeb = mode === "web";
  return {
    plugins: [vue()],
    root: isDesktop ? "src" : isWeb ? "src-tauri/base" : ".",
    // web 模式下将 plugins-buildin 文件夹作为公共资源
    publicDir: isWeb ? resolve(__vite_injected_original_dirname, "plugins") : void 0,
    build: {
      outDir: isDesktop ? "../dist-desktop" : isWeb ? "../dist-web" : "../dist",
      emptyOutDir: true,
      rollupOptions: isWeb ? {
        input: {
          main: resolve(__vite_injected_original_dirname, "src-tauri/base/index.html"),
          "404": resolve(__vite_injected_original_dirname, "src-tauri/base/404.html")
        }
      } : void 0
    },
    server: {
      port: 5173,
      strictPort: true,
      headers: {
        "X-Frame-Options": "DENY",
        "Content-Security-Policy": "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src *; frame-ancestors 'none'",
        "Referrer-Policy": "same-origin"
      },
      proxy: {
        "/api": {
          target: "http://localhost:3000",
          changeOrigin: true
        }
      }
    },
    resolve: {
      alias: {
        "@": resolve(__vite_injected_original_dirname, "src"),
        "@web": resolve(__vite_injected_original_dirname, "src-tauri/base")
      }
    },
    clearScreen: false,
    envPrefix: ["VITE_", "TAURI_"]
  };
});
export {
  vite_config_default as default
};
//# sourceMappingURL=data:application/json;base64,ewogICJ2ZXJzaW9uIjogMywKICAic291cmNlcyI6IFsidml0ZS5jb25maWcudHMiXSwKICAic291cmNlc0NvbnRlbnQiOiBbImNvbnN0IF9fdml0ZV9pbmplY3RlZF9vcmlnaW5hbF9kaXJuYW1lID0gXCJFOlxcXFxkZXZcXFxcdGVzdC10YXVyaVxcXFx0YXVyaS1hcHBcIjtjb25zdCBfX3ZpdGVfaW5qZWN0ZWRfb3JpZ2luYWxfZmlsZW5hbWUgPSBcIkU6XFxcXGRldlxcXFx0ZXN0LXRhdXJpXFxcXHRhdXJpLWFwcFxcXFx2aXRlLmNvbmZpZy50c1wiO2NvbnN0IF9fdml0ZV9pbmplY3RlZF9vcmlnaW5hbF9pbXBvcnRfbWV0YV91cmwgPSBcImZpbGU6Ly8vRTovZGV2L3Rlc3QtdGF1cmkvdGF1cmktYXBwL3ZpdGUuY29uZmlnLnRzXCI7aW1wb3J0IHsgZGVmaW5lQ29uZmlnIH0gZnJvbSAndml0ZSdcclxuaW1wb3J0IHZ1ZSBmcm9tICdAdml0ZWpzL3BsdWdpbi12dWUnXHJcbmltcG9ydCB7IHJlc29sdmUgfSBmcm9tICdwYXRoJ1xyXG5cclxuLy8gXHU5NzAwXHU4OTgxXHU1MkEwXHU0RTAwXHU0RTJBXHU3QzdCXHU1NzhCXHU2MjY5XHU1QzU1XHJcbmV4cG9ydCBkZWZhdWx0IGRlZmluZUNvbmZpZygoeyBtb2RlIH06IHsgbW9kZTogc3RyaW5nIH0pID0+IHtcclxuICBjb25zdCBpc0Rlc2t0b3AgPSBtb2RlID09PSAnZGVza3RvcCdcclxuICBjb25zdCBpc1dlYiA9IG1vZGUgPT09ICd3ZWInXHJcblxyXG4gIHJldHVybiB7XHJcbiAgICBwbHVnaW5zOiBbdnVlKCldLFxyXG4gICAgcm9vdDogaXNEZXNrdG9wID8gJ3NyYycgOiAoaXNXZWIgPyAnc3JjLXRhdXJpL2Jhc2UnIDogJy4nKSxcclxuICAgIC8vIHdlYiBcdTZBMjFcdTVGMEZcdTRFMEJcdTVDMDYgcGx1Z2lucy1idWlsZGluIFx1NjU4N1x1NEVGNlx1NTkzOVx1NEY1Q1x1NEUzQVx1NTE2Q1x1NTE3MVx1OEQ0NFx1NkU5MFxyXG4gICAgcHVibGljRGlyOiBpc1dlYiA/IHJlc29sdmUoX19kaXJuYW1lLCAncGx1Z2lucycpIDogdW5kZWZpbmVkLFxyXG4gICAgYnVpbGQ6IHtcclxuICAgICAgb3V0RGlyOiBpc0Rlc2t0b3AgPyAnLi4vZGlzdC1kZXNrdG9wJyA6IChpc1dlYiA/ICcuLi9kaXN0LXdlYicgOiAnLi4vZGlzdCcpLFxyXG4gICAgICBlbXB0eU91dERpcjogdHJ1ZSxcclxuICAgICAgcm9sbHVwT3B0aW9uczogaXNXZWIgPyB7XHJcbiAgICAgICAgaW5wdXQ6IHtcclxuICAgICAgICAgIG1haW46IHJlc29sdmUoX19kaXJuYW1lLCAnc3JjLXRhdXJpL2Jhc2UvaW5kZXguaHRtbCcpLFxyXG4gICAgICAgICAgJzQwNCc6IHJlc29sdmUoX19kaXJuYW1lLCAnc3JjLXRhdXJpL2Jhc2UvNDA0Lmh0bWwnKVxyXG4gICAgICAgIH1cclxuICAgICAgfSA6IHVuZGVmaW5lZFxyXG4gICAgfSxcclxuICAgIHNlcnZlcjoge1xyXG4gICAgICBwb3J0OiA1MTczLFxyXG4gICAgICBzdHJpY3RQb3J0OiB0cnVlLFxyXG4gICAgICBoZWFkZXJzOiB7XHJcbiAgICAgICAgJ1gtRnJhbWUtT3B0aW9ucyc6ICdERU5ZJyxcclxuICAgICAgICAnQ29udGVudC1TZWN1cml0eS1Qb2xpY3knOiBcImRlZmF1bHQtc3JjICdzZWxmJzsgc2NyaXB0LXNyYyAnc2VsZicgJ3Vuc2FmZS1pbmxpbmUnICd1bnNhZmUtZXZhbCc7IHN0eWxlLXNyYyAnc2VsZicgJ3Vuc2FmZS1pbmxpbmUnOyBpbWctc3JjICdzZWxmJyBkYXRhOiBibG9iOjsgZm9udC1zcmMgJ3NlbGYnIGRhdGE6OyBjb25uZWN0LXNyYyAqOyBmcmFtZS1hbmNlc3RvcnMgJ25vbmUnXCIsXHJcbiAgICAgICAgJ1JlZmVycmVyLVBvbGljeSc6ICdzYW1lLW9yaWdpbicsXHJcbiAgICAgIH0sXHJcbiAgICAgIHByb3h5OiB7XHJcbiAgICAgICAgJy9hcGknOiB7XHJcbiAgICAgICAgICB0YXJnZXQ6ICdodHRwOi8vbG9jYWxob3N0OjMwMDAnLFxyXG4gICAgICAgICAgY2hhbmdlT3JpZ2luOiB0cnVlXHJcbiAgICAgICAgfVxyXG4gICAgICB9XHJcbiAgICB9LFxyXG4gICAgcmVzb2x2ZToge1xyXG4gICAgICBhbGlhczoge1xyXG4gICAgICAgICdAJzogcmVzb2x2ZShfX2Rpcm5hbWUsICdzcmMnKSxcclxuICAgICAgICAnQHdlYic6IHJlc29sdmUoX19kaXJuYW1lLCAnc3JjLXRhdXJpL2Jhc2UnKVxyXG4gICAgICB9XHJcbiAgICB9LFxyXG4gICAgY2xlYXJTY3JlZW46IGZhbHNlLFxyXG4gICAgZW52UHJlZml4OiBbJ1ZJVEVfJywgJ1RBVVJJXyddXHJcbiAgfVxyXG59KSJdLAogICJtYXBwaW5ncyI6ICI7QUFBMlEsU0FBUyxvQkFBb0I7QUFDeFMsT0FBTyxTQUFTO0FBQ2hCLFNBQVMsZUFBZTtBQUZ4QixJQUFNLG1DQUFtQztBQUt6QyxJQUFPLHNCQUFRLGFBQWEsQ0FBQyxFQUFFLEtBQUssTUFBd0I7QUFDMUQsUUFBTSxZQUFZLFNBQVM7QUFDM0IsUUFBTSxRQUFRLFNBQVM7QUFFdkIsU0FBTztBQUFBLElBQ0wsU0FBUyxDQUFDLElBQUksQ0FBQztBQUFBLElBQ2YsTUFBTSxZQUFZLFFBQVMsUUFBUSxtQkFBbUI7QUFBQTtBQUFBLElBRXRELFdBQVcsUUFBUSxRQUFRLGtDQUFXLFNBQVMsSUFBSTtBQUFBLElBQ25ELE9BQU87QUFBQSxNQUNMLFFBQVEsWUFBWSxvQkFBcUIsUUFBUSxnQkFBZ0I7QUFBQSxNQUNqRSxhQUFhO0FBQUEsTUFDYixlQUFlLFFBQVE7QUFBQSxRQUNyQixPQUFPO0FBQUEsVUFDTCxNQUFNLFFBQVEsa0NBQVcsMkJBQTJCO0FBQUEsVUFDcEQsT0FBTyxRQUFRLGtDQUFXLHlCQUF5QjtBQUFBLFFBQ3JEO0FBQUEsTUFDRixJQUFJO0FBQUEsSUFDTjtBQUFBLElBQ0EsUUFBUTtBQUFBLE1BQ04sTUFBTTtBQUFBLE1BQ04sWUFBWTtBQUFBLE1BQ1osU0FBUztBQUFBLFFBQ1AsbUJBQW1CO0FBQUEsUUFDbkIsMkJBQTJCO0FBQUEsUUFDM0IsbUJBQW1CO0FBQUEsTUFDckI7QUFBQSxNQUNBLE9BQU87QUFBQSxRQUNMLFFBQVE7QUFBQSxVQUNOLFFBQVE7QUFBQSxVQUNSLGNBQWM7QUFBQSxRQUNoQjtBQUFBLE1BQ0Y7QUFBQSxJQUNGO0FBQUEsSUFDQSxTQUFTO0FBQUEsTUFDUCxPQUFPO0FBQUEsUUFDTCxLQUFLLFFBQVEsa0NBQVcsS0FBSztBQUFBLFFBQzdCLFFBQVEsUUFBUSxrQ0FBVyxnQkFBZ0I7QUFBQSxNQUM3QztBQUFBLElBQ0Y7QUFBQSxJQUNBLGFBQWE7QUFBQSxJQUNiLFdBQVcsQ0FBQyxTQUFTLFFBQVE7QUFBQSxFQUMvQjtBQUNGLENBQUM7IiwKICAibmFtZXMiOiBbXQp9Cg==
