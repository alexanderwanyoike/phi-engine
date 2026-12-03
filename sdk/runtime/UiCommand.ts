import type { ElementKind } from '../ui/ElementKind';
import type { WireValue } from '../ui/WireValue';

export type UiCommand =
  | {
      op: 'ui_create';
      id: number;
      parent: number | null;
      owner: number;
      kind: ElementKind;
      props: Record<string, WireValue>;
    }
  | { op: 'ui_update'; id: number; props: Record<string, WireValue> }
  | { op: 'ui_remove'; id: number };
