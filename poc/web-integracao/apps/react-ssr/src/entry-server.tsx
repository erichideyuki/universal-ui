import { renderToString } from 'react-dom/server';
import { App } from './App';

/** HTML do app, gerado em tempo de build. A biblioteca não é importada aqui: no servidor as tags são só marcação. */
export function render(): string {
  return renderToString(<App />);
}
