import { bootstrapApplication } from '@angular/platform-browser';
import { start } from 'uui-poc-core';
import { appConfig } from './app/app.config';
import { App } from './app/app';

// Este arquivo só entra no pacote do navegador: o motor (Wasm) e os custom elements sobem em paralelo com o Angular.
start().catch((err) => console.error(err));

bootstrapApplication(App, appConfig).catch((err) => console.error(err));
