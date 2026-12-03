// Entrada do cliente: monta o app Vue e liga o motor. Os CSS importados aqui viram uma folha de estilo no HTML.
import { createApp } from 'vue';
import { start } from 'uui-poc-core';
import 'uui-poc-core/uui.css';
import 'uui-poc-core/demo.css';
import App from './App.vue';

createApp(App).mount('#app');
start();
