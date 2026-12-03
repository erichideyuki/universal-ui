import { defineConfig } from 'vite';

// Sem @vitejs/plugin-react: o próprio Vite compila o TSX (JSX automático, lido do tsconfig).
export default defineConfig({
  base: '/react-ssr/',
});
