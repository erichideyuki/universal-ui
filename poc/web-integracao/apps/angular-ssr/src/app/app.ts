import { CUSTOM_ELEMENTS_SCHEMA, Component, computed, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import type { UuiRange } from 'uui-poc-core';
import { Todo } from './todo';
import { TodoRow } from './todo-row';

@Component({
  selector: 'app-root',
  imports: [FormsModule, TodoRow],
  schemas: [CUSTOM_ELEMENTS_SCHEMA],
  templateUrl: './app.html',
})
export class App {
  private nextId = 4;

  protected readonly todos = signal<Todo[]>([
    { id: 1, text: 'Comprar pão', done: true },
    { id: 2, text: 'Ligar para o cliente', done: false },
    { id: 3, text: 'Revisar o relatório', done: false },
  ]);
  protected readonly draft = signal('');
  protected readonly doneCount = computed(() => this.todos().filter((t) => t.done).length);
  protected readonly pendingCount = computed(() => this.todos().length - this.doneCount());

  /** Faixa visível da lista virtual, informada pelo elemento (end exclusivo). */
  protected readonly range = signal<UuiRange>({ start: 0, end: 0 });
  protected readonly indexes = computed(() => {
    const { start, end } = this.range();
    return Array.from({ length: end - start }, (_, k) => start + k);
  });

  protected add(): void {
    const text = this.draft().trim();
    if (!text) return;
    this.todos.update((list) => [...list, { id: this.nextId++, text, done: false }]);
    this.draft.set('');
  }

  protected reverse(): void {
    this.todos.update((list) => [...list].reverse());
  }

  protected toggle(id: number, done: boolean): void {
    this.todos.update((list) => list.map((t) => (t.id === id ? { ...t, done } : t)));
  }

  protected remove(id: number): void {
    this.todos.update((list) => list.filter((t) => t.id !== id));
  }

  protected clearDone(): void {
    this.todos.update((list) => list.filter((t) => !t.done));
  }

  protected onRange(event: Event): void {
    this.range.set((event as CustomEvent<UuiRange>).detail);
  }
}
