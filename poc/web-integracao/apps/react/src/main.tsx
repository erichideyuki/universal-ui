import { createRoot } from 'react-dom/client';
import { start } from 'uui-poc-core';
import 'uui-poc-core/uui.css';
import 'uui-poc-core/demo.css';
import { App } from './App';

// A biblioteca sobe em paralelo (o Wasm é instanciado de forma assíncrona); o React não espera por ela.
start();
createRoot(document.getElementById('root')!).render(<App />);
