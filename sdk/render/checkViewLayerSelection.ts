import type { ViewLayerSelection } from './ViewLayerSelection';
import { checkViewLayerName } from '../runtime/ViewNames';

function nameList(value: unknown): boolean {
  return (
    Array.isArray(value) &&
    Array.from(value).every((name: unknown) => typeof name === 'string' && name.length > 0)
  );
}

export function checkViewLayerSelection(
  property: string,
  value: ViewLayerSelection,
): ViewLayerSelection {
  if (value === 'all') return value;
  if (!nameList(value)) {
    throw new Error(
      `${property} needs all or a list of layer names, such as ['default']. It got ${JSON.stringify(value)}.`,
    );
  }
  value.forEach((name) => checkViewLayerName(property, name));
  return Object.freeze([...value]);
}
