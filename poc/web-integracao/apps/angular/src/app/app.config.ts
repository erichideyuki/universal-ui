import { ApplicationConfig, provideBrowserGlobalErrorListeners } from '@angular/core';

// Sem zone.js: no Angular 22 a detecção de mudanças sem zona é o padrão.
export const appConfig: ApplicationConfig = {
  providers: [provideBrowserGlobalErrorListeners()],
};
