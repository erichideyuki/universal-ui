<script setup>
import { computed, ref } from 'vue';
import TodoRow from './TodoRow.vue';

let nextId = 1;
const todos = ref([
  { id: nextId++, text: 'Comprar pão', done: true },
  { id: nextId++, text: 'Ligar para o cliente', done: false },
  { id: nextId++, text: 'Revisar o relatório', done: false },
]);
const draft = ref('');

const doneCount = computed(() => todos.value.filter((t) => t.done).length);
const pending = computed(() => todos.value.length - doneCount.value);

function add() {
  const text = draft.value.trim();
  if (!text) return;
  todos.value.push({ id: nextId++, text, done: false });
  draft.value = '';
}

function remove(todo) {
  todos.value = todos.value.filter((t) => t !== todo);
}

function reverse() {
  todos.value.reverse();
}

function clearDone() {
  todos.value = todos.value.filter((t) => !t.done);
}

// Lista virtual: o elemento diz a faixa visível (end exclusivo) e o Vue renderiza só essas linhas.
const range = ref({ start: 0, end: 0 });
const indexes = computed(() => {
  const list = [];
  for (let i = range.value.start; i < range.value.end; i++) list.push(i);
  return list;
});

function onRange(event) {
  range.value = event.detail;
}
</script>

<template>
  <uui-app>
    <uui-text size="title" data-testid="title">Tarefas ({{ todos.length }})</uui-text>
    <uui-row>
      <uui-text-field label="Nova tarefa" grow>
        <input v-model="draft" data-testid="new" aria-label="Nova tarefa" @keydown.enter="add" />
      </uui-text-field>
      <uui-button data-testid="add" @click="add">Adicionar</uui-button>
      <uui-button variant="outlined" data-testid="reverse" @click="reverse">Inverter</uui-button>
    </uui-row>
    <uui-text data-testid="summary">{{ doneCount }} de {{ todos.length }} concluídas</uui-text>
    <uui-column data-testid="todos" gap="0">
      <TodoRow
        v-for="todo in todos"
        :key="todo.id"
        :text="todo.text"
        :done="todo.done"
        @toggle="todo.done = $event"
        @remove="remove(todo)"
      />
      <uui-text v-if="todos.length === 0" data-testid="empty">Nenhuma tarefa</uui-text>
    </uui-column>
    <uui-card>
      <!-- De propósito fora de ordem: quem põe cada filho no lugar é o atributo slot. -->
      <uui-button slot="actions" variant="text" data-testid="card-action" @click="clearDone">Limpar concluídas</uui-button>
      <uui-text slot="title" size="title">Resumo</uui-text>
      <uui-text data-testid="card-body">Você tem {{ pending }} tarefas pendentes.</uui-text>
    </uui-card>
    <uui-virtual-list
      count="10000"
      item-height="48"
      grow
      data-testid="list"
      aria-label="Registros"
      @uui-range="onRange"
    >
      <uui-list-item v-for="i in indexes" :key="i" :index="i">
        <uui-text>Registro {{ i + 1 }}</uui-text>
      </uui-list-item>
    </uui-virtual-list>
  </uui-app>
</template>
