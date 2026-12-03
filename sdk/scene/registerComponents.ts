import type { ComponentConstructor } from './Component';
import { runtime } from '../runtime/runtime';

export function registerComponents(components: Record<string, ComponentConstructor>): void {
  runtime.register(components);
}
