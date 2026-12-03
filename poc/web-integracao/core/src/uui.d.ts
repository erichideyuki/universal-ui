/** Carrega o motor e registra os elementos <uui-*>. No servidor não faz nada e resolve com `false`. */
export function start(): Promise<boolean>;
/** CSS de que o modo canvas depende (o `start()` já injeta). */
export const css: string;

export interface UuiRange {
  start: number;
  end: number;
}

export interface UuiVirtualListElement extends HTMLElement {
  /** Faixa de índices a renderizar como <uui-list-item index="...">; `end` é exclusivo. */
  readonly range: UuiRange;
  scrollOffset: number;
}
