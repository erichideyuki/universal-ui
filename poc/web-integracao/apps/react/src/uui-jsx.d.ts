// Tipagem mínima das tags <uui-*> para o JSX. A biblioteca não publica tipos de JSX; isto é tudo o que o app precisou.
import type { DetailedHTMLProps, HTMLAttributes } from 'react';
import type { UuiRange } from 'uui-poc-core';

type Uui<P = {}> = DetailedHTMLProps<HTMLAttributes<HTMLElement>, HTMLElement> & P;
type Size = number | string;
type Layout = { grow?: boolean; gap?: Size; padding?: Size; width?: Size; height?: Size };
type Align = 'start' | 'center' | 'end' | 'stretch';

declare module 'react' {
  namespace JSX {
    interface IntrinsicElements {
      'uui-app': Uui<{ 'auto-height'?: boolean }>;
      'uui-row': Uui<Layout & { justify?: 'start' | 'end' | 'between'; align?: Align }>;
      'uui-column': Uui<Layout & { align?: Align }>;
      'uui-text': Uui<{ size?: 'body' | 'title' | 'label'; grow?: boolean }>;
      'uui-button': Uui<{ variant?: 'filled' | 'outlined' | 'text'; disabled?: boolean; grow?: boolean }>;
      'uui-checkbox': Uui<{ checked?: boolean; disabled?: boolean }>;
      'uui-text-field': Uui<{ label?: string; grow?: boolean }>;
      'uui-card': Uui<Layout>;
      'uui-virtual-list': Uui<{
        count?: number;
        'item-height'?: number;
        grow?: boolean;
        // O React 19 liga `on<nome-do-evento>` em custom elements com addEventListener, com o nome exato do evento.
        // O app não usa esta prop (ver o comentário em Records, no App.tsx); fica aqui como registro da tipagem.
        'onuui-range'?: (event: CustomEvent<UuiRange>) => void;
      }>;
      'uui-list-item': Uui<{ index?: number }>;
    }
  }
}
