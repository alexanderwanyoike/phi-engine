import { Assets } from 'phi-engine/assets';
import { Particles } from 'phi-engine/particles';
import { Component, registerComponents } from 'phi-engine/scene';

const SKY = 'assets/materials/night-sky.mat';
const Sparks = Particles.of('assets/effects/sparks.vfx');

/**
 * Reports each change of the particle error of the entity Sparks and of the state of the sky
 * material, for a test in Rust or in a browser. The effect and the material use one image.
 */
class ImageErrors extends Component {
  static override runsWhenPaused = true;

  private last = '';

  override onStart(): void {
    Assets.preload([SKY]);
  }

  override onUpdate(): void {
    const sparks = this.scene.findByName('Sparks')?.get(Sparks);
    if (!sparks) throw new Error('Sparks has no particles.');
    const report = JSON.stringify({ particles: sparks.error, material: Assets.state(SKY) });
    if (report === this.last) return;
    this.last = report;
    this.scene.spawn({ name: `errors ${report}`, transform2d: {} });
  }
}

registerComponents({ ImageErrors });
