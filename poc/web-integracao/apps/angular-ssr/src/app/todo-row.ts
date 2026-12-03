import { CUSTOM_ELEMENTS_SCHEMA, Component, input, output } from '@angular/core';
import { Todo } from './todo';

/**
 * Uma linha da lista de tarefas. O elemento hospedeiro (<app-todo-row>) fica entre o <uui-column> e o <uui-row>:
 * a biblioteca tem de atravessá-lo para achar o pai.
 */
@Component({
  selector: 'app-todo-row',
  // Sem este schema o compilador recusa as tags <uui-*> e as propriedades delas.
  schemas: [CUSTOM_ELEMENTS_SCHEMA],
  template: `
    <uui-row data-testid="todo" justify="between">
      <!-- [checked] é atribuição de propriedade (el.checked = bool); o change é o evento nativo que a biblioteca emite.
           O [attr.checked] repete o estado como atributo porque, no servidor, a propriedade de um custom element não
           vira atributo: sem ele o HTML pré-renderizado sai com a caixa desmarcada. -->
      <uui-checkbox [checked]="todo().done" [attr.checked]="todo().done ? '' : null" (change)="onChange($event)">{{ todo().text }}</uui-checkbox>
      <uui-button variant="text" (click)="remove.emit()">Remover</uui-button>
    </uui-row>
  `,
})
export class TodoRow {
  readonly todo = input.required<Todo>();
  readonly toggle = output<boolean>();
  readonly remove = output<void>();

  protected onChange(event: Event): void {
    // A biblioteca já trocou a propriedade `checked` do elemento antes de emitir o evento.
    this.toggle.emit((event.target as HTMLElement & { checked: boolean }).checked);
  }
}
