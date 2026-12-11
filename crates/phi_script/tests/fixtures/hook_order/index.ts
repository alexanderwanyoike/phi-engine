import { Component, registerComponents } from 'phi-engine/scene';

let calls = 0;

/** Writes the number of its update call, so the test can read the hook order. */
class Recorder extends Component {
  override onUpdate(): void {
    calls += 1;
    this.transform2d.x = calls;
  }
}

/** In its first update, gives a Recorder to the older and the newer entity, and spawns one. */
class Adder extends Component {
  private added = false;

  override onUpdate(): void {
    if (this.added) return;
    this.added = true;
    for (const name of ['newer', 'older']) {
      const entity = this.scene.findByName(name);
      if (!entity) throw new Error(`The fixture has no ${name} entity.`);
      entity.addComponent(Recorder);
    }
    this.scene.spawn({ name: 'spawned', transform2d: {}, components: [{ type: Recorder }] });
  }
}

registerComponents({ Adder, Recorder });
