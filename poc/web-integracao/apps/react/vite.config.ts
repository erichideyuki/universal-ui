import { defineConfig } from 'vite';

// Sem @vitejs/plugin-react: o próprio Vite compila o TSX (JSX automático, lido do tsconfig). O plugin só traria o
// Fast Refresh, que a POC não usa.
export default defineConfig({
  base: '/react/',
});
