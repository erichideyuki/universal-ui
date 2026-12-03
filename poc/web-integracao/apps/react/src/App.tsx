import { useEffect, useRef, useState } from 'react';
import type { KeyboardEvent } from 'react';
import type { UuiRange, UuiVirtualListElement } from 'uui-poc-core';

interface Todo {
  id: number;
  text: string;
  done: boolean;
}

const INITIAL: Todo[] = [
  { id: 1, text: 'Comprar pão', done: true },
  { id: 2, text: 'Ligar para o cliente', done: false },
  { id: 3, text: 'Revisar o relatório', done: false },
];

interface TodoRowProps {
  todo: Todo;
  onToggle: (id: number, done: boolean) => void;
  onRemove: (id: number) => void;
}

/** Uma linha de tarefa: dados por props, ações por callbacks. */
function TodoRow({ todo, onToggle, onRemove }: TodoRowProps) {
  return (
    <uui-row data-testid="todo" justify="between">
      {/* O elemento dispara um `change` nativo que borbulha; o onChange do React 19 o recebe em custom elements. */}
      <uui-checkbox
        checked={todo.done}
        onChange={(e) => onToggle(todo.id, (e.currentTarget as HTMLElement & { checked: boolean }).checked)}
      >
        {todo.text}
      </uui-checkbox>
      <uui-button variant="text" onClick={() => onRemove(todo.id)}>Remover</uui-button>
    </uui-row>
  );
}

/** Lista virtual: o elemento informa a faixa visível e o React renderiza só essas linhas. */
function Records() {
  const [range, setRange] = useState<UuiRange>({ start: 0, end: 0 });
  const listRef = useRef<UuiVirtualListElement>(null);
  // O ouvinte é ligado por ref + useEffect, e não pela prop `onuui-range` (que o React 19 aceita em custom elements):
  // - na hidratação o React 19 não liga ouvintes de eventos personalizados em custom elements (a lista ficava vazia);
  // - sem SSR a prop funciona, mas a biblioteca dispara `uui-range` de dentro do connectedCallback, ou seja, durante o
  //   commit do React, e o React de desenvolvimento acusa "state update on a component that hasn't mounted yet".
  useEffect(() => {
    const list = listRef.current!;
    const onRange = (e: Event) => setRange((e as CustomEvent<UuiRange>).detail);
    list.addEventListener('uui-range', onRange);
    // Se a biblioteca já estava de pé, o evento inicial passou antes deste efeito: lê a faixa atual. Antes do
    // upgrade do elemento a propriedade ainda não existe (undefined), e o primeiro evento chega pelo ouvinte.
    if (list.range) setRange(list.range);
    return () => list.removeEventListener('uui-range', onRange);
  }, []);
  const items = [];
  for (let i = range.start; i < range.end; i++) {
    items.push(
      <uui-list-item key={i} index={i}>
        <uui-text>{`Registro ${i + 1}`}</uui-text>
      </uui-list-item>,
    );
  }
  return (
    <uui-virtual-list
      count={10000}
      item-height={48}
      grow
      data-testid="list"
      aria-label="Registros"
      ref={listRef}
    >
      {items}
    </uui-virtual-list>
  );
}

export function App() {
  const [todos, setTodos] = useState<Todo[]>(INITIAL);
  const [text, setText] = useState('');
  const [nextId, setNextId] = useState(INITIAL.length + 1);

  const done = todos.filter((t) => t.done).length;
  const pending = todos.length - done;

  const add = () => {
    const value = text.trim();
    if (!value) return;
    setTodos((list) => [...list, { id: nextId, text: value, done: false }]);
    setNextId(nextId + 1);
    setText('');
  };
  const toggle = (id: number, value: boolean) =>
    setTodos((list) => list.map((t) => (t.id === id ? { ...t, done: value } : t)));
  const remove = (id: number) => setTodos((list) => list.filter((t) => t.id !== id));
  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') add();
  };

  // Os textos com valores são uma única string (template) de propósito: `Tarefas ({n})` em JSX viraria três nós de
  // texto, e o renderToString os separa com comentários `<!-- -->` no HTML do servidor.
  return (
    <uui-app>
      <uui-text size="title" data-testid="title">{`Tarefas (${todos.length})`}</uui-text>
      <uui-row>
        <uui-text-field label="Nova tarefa" grow>
          <input
            data-testid="new"
            aria-label="Nova tarefa"
            value={text}
            onChange={(e) => setText(e.target.value)}
            onKeyDown={onKeyDown}
          />
        </uui-text-field>
        <uui-button data-testid="add" onClick={add}>Adicionar</uui-button>
        <uui-button variant="outlined" data-testid="reverse" onClick={() => setTodos((list) => [...list].reverse())}>
          Inverter
        </uui-button>
      </uui-row>
      <uui-text data-testid="summary">{`${done} de ${todos.length} concluídas`}</uui-text>
      <uui-column data-testid="todos" gap="0">
        {todos.map((todo) => (
          <TodoRow key={todo.id} todo={todo} onToggle={toggle} onRemove={remove} />
        ))}
        {todos.length === 0 && <uui-text data-testid="empty">Nenhuma tarefa</uui-text>}
      </uui-column>
      <uui-card>
        {/* De propósito fora de ordem: quem põe cada filho no lugar é o atributo slot. */}
        <uui-button
          slot="actions"
          variant="text"
          data-testid="card-action"
          onClick={() => setTodos((list) => list.filter((t) => !t.done))}
        >
          Limpar concluídas
        </uui-button>
        <uui-text slot="title" size="title">Resumo</uui-text>
        <uui-text data-testid="card-body">{`Você tem ${pending} tarefas pendentes.`}</uui-text>
      </uui-card>
      <Records />
    </uui-app>
  );
}
