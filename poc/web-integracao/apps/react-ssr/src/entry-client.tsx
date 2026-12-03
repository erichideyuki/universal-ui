import { useEffect } from 'react';
import { hydrateRoot } from 'react-dom/client';
import { start } from 'uui-poc-core';
import 'uui-poc-core/uui.css';
import 'uui-poc-core/demo.css';
import { App } from './App';

// A biblioteca só sobe depois que a hidratação terminou (os efeitos rodam após o commit da árvore hidratada).
// Motivo: ao assumir, ela põe `ready`, `role`, `tabindex`, `aria-*` e `style` nos elementos. Se isso acontece antes
// de o React hidratar, o React de desenvolvimento acusa "hydration mismatch" (em produção não confere e nada quebra).
// Com `hydrateRoot(...); start();` soltos, a ordem é uma corrida entre o agendador do React e a instanciação do Wasm.
function Boot() {
  useEffect(() => {
    start();
  }, []);
  return <App />;
}

// O HTML já veio pronto (prerender.mjs); o React só assume os elementos que estão na página.
hydrateRoot(document.getElementById('root')!, <Boot />);
