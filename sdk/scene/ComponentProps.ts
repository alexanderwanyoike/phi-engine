import type { Component } from './Component';

/**
 * The values of the fields of a game component that `addComponent()` and a blueprint can set.
 * Phi sets the members of `Component`, so they are not in the props.
 */
export type ComponentProps<T extends Component> = Partial<Omit<T, keyof Component>>;
