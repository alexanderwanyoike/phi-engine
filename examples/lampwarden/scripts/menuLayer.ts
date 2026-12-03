import { Column, type Element, Layer, type LayerOptions, Theme } from 'phi-engine/ui';

/**
 * A menu in a panel, at the centre of the screen by default. It is modal, so it keeps the
 * focus, and the game does not see the presses that select its buttons.
 */
export function menuLayer(items: readonly Element[], options: LayerOptions = {}): Layer {
  return new Layer({ anchor: 'center', modal: true, order: 1, ...options }, [
    new Column({ padding: 32, gap: 16, align: 'stretch', background: Theme.panel }, items),
  ]);
}
