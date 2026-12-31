import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import tailwindcss from '@tailwindcss/vite'

export default defineConfig({
  base: '/playground/',
  plugins: [vue(), tailwindcss()],
  server: {
    proxy: {
      '/api': 'http://localhost:3000'
    }
  },
  resolve: {
    alias: {
      '@': '/src'
    }
  },
  build: {
    rollupOptions: {
      output: {
        // Vite 8 (Rolldown) accepts only the function form of manualChunks.
        manualChunks(id: string) {
          if (id.includes('/node_modules/monaco-editor/')) return 'monaco-editor'
          if (id.includes('/node_modules/@solana/web3.js/')) return 'solana'
        },
      }
    }
  }
})
