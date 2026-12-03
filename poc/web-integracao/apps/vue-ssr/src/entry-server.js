// Entrada do servidor (usada só no build, pelo prerender.mjs): devolve o HTML do app. Não importa a biblioteca.
import { createSSRApp } from 'vue';
import { renderToString } from 'vue/server-renderer';
import App from './App.vue';

export function render() {
  return renderToString(createSSRApp(App));
}
