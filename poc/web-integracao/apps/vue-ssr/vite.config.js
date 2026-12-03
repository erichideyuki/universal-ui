import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';

export default defineConfig({
  base: '/vue-ssr/',
  plugins: [
    vue({
      template: {
        compilerOptions: {
          // Única configuração específica do Vue: diz ao compilador que <uui-*> são custom elements, e não
          // componentes Vue a resolver (sem isso, o Vue avisa "Failed to resolve component").
          isCustomElement: (tag) => tag.startsWith('uui-'),
        },
      },
    }),
  ],
});
