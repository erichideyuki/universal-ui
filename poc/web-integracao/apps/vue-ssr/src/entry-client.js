// Entrada do cliente: hidrata o HTML que veio pronto do build e liga o motor. Os CSS importados aqui viram uma
// folha de estilo no HTML (é ela que deixa a página legível sem JavaScript).
import { createSSRApp } from 'vue';
import { start } from 'uui-poc-core';
import 'uui-poc-core/uui.css';
import 'uui-poc-core/demo.css';
import App from './App.vue';

createSSRApp(App).mount('#app');
start();
