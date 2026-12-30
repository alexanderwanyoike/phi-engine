import { Body2D, Body3D, CharacterBody2D, CharacterBody3D, Collider2D, Collider3D } from 'phi-engine/physics';
import { TextureCamera2D, TextureCamera3D } from 'phi-engine/render';
import { Component, registerComponents, SpotLight, Sprite2D } from 'phi-engine/scene';
import type { EntityBlueprint } from 'phi-engine/scene';
import { Bar, Button, Choice, Column, Icon, Image, Layer, Row, Slider, Spacer, Text, Toggle } from 'phi-engine/ui';

function rejects(call: () => void, words: readonly string[]): void {
  try {
    call();
  } catch (error) {
    if (error instanceof TypeError && words.every((word) => error.message.includes(word))) return;
    throw error;
  }
  throw new Error(`A constructor accepted options that need ${words.join(', ')}`);
}

/** Calls `make` with options that JavaScript can give but TypeScript refuses. */
type Make = (options: never) => unknown;

const cases: readonly [string, Make, string, string][] = [
  ['Sprite2D', (o) => new Sprite2D(o), 'colr', 'color'],
  ['SpotLight', (o) => new SpotLight(o), 'rnage', 'range'],
  ['Body2D', (o) => new Body2D(o), 'knd', 'kind'],
  ['Body3D', (o) => new Body3D(o), 'gravity', 'gravityScale'],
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
  ['Text', (o) => new Text('Oil', o), 'szie', 'size'],
  ['Icon', (o) => new Icon('heart', o), 'szie', 'size'],
  ['Image', (o) => new Image('assets/lamp.png' as never, o), 'widht', 'width'],
  ['Button', (o) => new Button('Go', () => {}, o), 'disabld', 'disabled'],
  ['Toggle', (o) => new Toggle('Sound', () => {}, o), 'vlaue', 'value'],
  ['Slider', (o) => new Slider('Volume', () => {}, o), 'stpe', 'step'],
  ['Choice', (o) => new Choice('Mode', ['a'], () => {}, o), 'selectd', 'selected'],
];

/** The key, the class, a misspelt option, its nearest option, and the error words for `null`. */
const blueprintCases: readonly [string, string, string, string, string][] = [
  ['sprite2d', 'Sprite2D', 'colr', 'color', 'Sprite2D needs options'],
  ['pointLight', 'PointLight', 'radus', 'radius', 'PointLight needs options'],
  ['spotLight', 'SpotLight', 'rnage', 'range', 'SpotLight needs options'],
  ['viewLayer', 'ViewLayer', 'nmae', 'name', 'ViewLayer needs options'],
  ['body', 'Body3D', 'knd', 'kind', 'Body3D needs options'],
  ['collider2d', 'Collider2D', 'sensr', 'sensor', 'collider2d must be an object'],
  ['collider3d', 'Collider3D', 'sensr', 'sensor', 'collider3d must be an object'],
];

export class OptionErrors extends Component {
  override onStart(): void {
    for (const [name, make, misspelt, field] of cases) {
      const options = { [misspelt]: 1 } as never;
      rejects(() => make(options), [name, `'${misspelt}'`, `Did you mean '${field}'`]);
      rejects(() => make(null as never), [`${name} needs options`]);
    }
    for (const [key, name, misspelt, field, nullWords] of blueprintCases) {
      const misspeltBlueprint = { transform3d: {}, [key]: { [misspelt]: 1 } } as unknown as EntityBlueprint;
      rejects(() => this.scene.spawn(misspeltBlueprint), [name, `'${misspelt}'`, `Did you mean '${field}'`]);
      const nullBlueprint = { transform3d: {}, [key]: null } as unknown as EntityBlueprint;
      rejects(() => this.scene.spawn(nullBlueprint), [nullWords]);
    }
    const character = { transform3d: {}, collider3d: {}, characterBody: { safeMargn: 1 } } as unknown as EntityBlueprint;
    rejects(() => this.scene.spawn(character), ['CharacterBody3D', "'safeMargn'", "Did you mean 'safeMargin'"]);
    const noCharacter = { transform3d: {}, collider3d: {}, characterBody: null } as unknown as EntityBlueprint;
    rejects(() => this.scene.spawn(noCharacter), ['CharacterBody3D needs options']);
    for (const [name, make] of [
      ['Row', (o: never, c: Text[]) => new Row(o, c)],
      ['Column', (o: never, c: Text[]) => new Column(o, c)],
      ['Layer', (o: never, c: Text[]) => new Layer(o, c)],
    ] as const) {
      const child = new Text('Oil');
      rejects(() => make({ paddng: 4 } as never, [child]), [name, "'paddng'"]);
      new Row({}, [child]);
    }
  }
}
registerComponents({ OptionErrors });
