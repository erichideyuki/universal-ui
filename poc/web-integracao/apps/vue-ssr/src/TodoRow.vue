<script setup>
// Uma linha de tarefa: recebe os dados por props e avisa o pai por eventos.
defineProps({
  text: { type: String, required: true },
  done: { type: Boolean, default: false },
});
const emit = defineEmits(['toggle', 'remove']);

// O <uui-checkbox> já trocou a própria propriedade `checked` antes de emitir `change`; o pai guarda o valor.
function onChange(event) {
  emit('toggle', event.target.checked);
}
</script>

<template>
  <uui-row data-testid="todo" justify="between">
    <uui-checkbox :checked="done" @change="onChange">{{ text }}</uui-checkbox>
    <uui-button variant="text" @click="emit('remove')">Remover</uui-button>
  </uui-row>
</template>
