import { Body, CharacterBody2D, CharacterBody3D, Collider2D, Collider3D } from 'phi-engine/physics';
import { TextureCamera2D, TextureCamera3D } from 'phi-engine/render';
import { Component, registerComponents, SpotLight, Sprite2D } from 'phi-engine/scene';
import type { EntityBlueprint } from 'phi-engine/scene';
import { Bar, Column, Layer, Row, Spacer } from 'phi-engine/ui';

function rejects(call: () => void, words: readonly string[]): void {
  try {
    call();
  } catch (error) {
    if (error instanceof Error && words.every((word) => error.message.includes(word))) return;
    throw error;
  }
  throw new Error(`A constructor accepted options that need ${words.join(', ')}`);
}

/** Calls `make` with options that JavaScript can give but TypeScript refuses. */
type Make = (options: never) => unknown;

const cases: readonly [string, Make, string, string][] = [
  ['Sprite2D', (o) => new Sprite2D(o), 'colr', 'color'],
  ['SpotLight', (o) => new SpotLight(o), 'rnage', 'range'],
  ['Body', (o) => new Body(o), 'knd', 'kind'],
  ['Collider2D', (o) => new Collider2D(o), 'sensr', 'sensor'],
  ['Collider3D', (o) => new Collider3D(o), 'sensr', 'sensor'],
  ['CharacterBody2D', (o) => new CharacterBody2D(o), 'safeMargn', 'safeMargin'],
  ['CharacterBody3D', (o) => new CharacterBody3D(o), 'safeMargn', 'safeMargin'],
  ['TextureCamera2D', (o) => new TextureCamera2D(o), 'ordr', 'order'],
  ['TextureCamera3D', (o) => new TextureCamera3D(o), 'nera', 'near'],
  ['Bar', (o) => new Bar(o), 'vlaue', 'value'],
  ['Spacer', (o) => new Spacer(o), 'szie', 'size'],
  ['Row', (o) => new Row(o), 'paddng', 'padding'],
  ['Column', (o) => new Column(o), 'paddng', 'padding'],
  ['Layer', (o) => new Layer(o), 'ordr', 'order'],
];

const blueprintCases: readonly [string, string, string, string][] = [
  ['sprite2d', 'Sprite2D', 'colr', 'color'],
  ['pointLight', 'PointLight', 'radus', 'radius'],
  ['spotLight', 'SpotLight', 'rnage', 'range'],
  ['viewLayer', 'ViewLayer', 'nmae', 'name'],
];

export class OptionErrors extends Component {
  override onStart(): void {
    for (const [name, make, misspelt, field] of cases) {
      const options = { [misspelt]: 1 } as never;
      rejects(() => make(options), [name, `'${misspelt}'`, `Did you mean '${field}'`]);
      rejects(() => make(null as never), [`${name} needs options`]);
    }
    for (const [key, name, misspelt, field] of blueprintCases) {
      const misspeltBlueprint = { transform3d: {}, [key]: { [misspelt]: 1 } } as unknown as EntityBlueprint;
      rejects(() => this.scene.spawn(misspeltBlueprint), [name, `'${misspelt}'`, `Did you mean '${field}'`]);
      const nullBlueprint = { transform3d: {}, [key]: null } as unknown as EntityBlueprint;
      rejects(() => this.scene.spawn(nullBlueprint), [`${name} needs options`]);
    }
  }
}
registerComponents({ OptionErrors });
