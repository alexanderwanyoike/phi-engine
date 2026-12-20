import { Assets } from 'phi-engine/assets';
import { Environment, type SkyLightFile } from 'phi-engine/render';
import { Component, registerComponents } from 'phi-engine/scene';

const FILE: SkyLightFile = {
  diffuse: 'assets/sky/light-diffuse.ktx2',
  specular: 'assets/sky/light-specular.ktx2',
};

function rejects(skyLightFile: unknown, text: string): boolean {
  try {
    Environment.set({ skyLightFile } as never);
  } catch (error) {
    return error instanceof Error && error.message.includes(text);
  }
  return false;
}

/** Sets the sky light file on start and removes it on the second update. */
class SkyLightFileExample extends Component {
  private updates = 0;

  override onStart(): void {
    Assets.preload([FILE.diffuse, FILE.specular]);
    Environment.set({ skyLightFile: FILE });
    const bad = [
      rejects(
        { diffuse: 'assets/images/sky.png', specular: FILE.specular },
        'Environment.set skyLightFile.diffuse needs a cube path',
      ),
      rejects({ diffuse: FILE.diffuse }, 'Environment.set skyLightFile.specular'),
      rejects(
        { diffuse: 'assets/sky/.ktx2', specular: FILE.specular },
        'It got "assets/sky/.ktx2"',
      ),
      rejects({ ...FILE, ambient: FILE.diffuse }, "does not know the option 'ambient'"),
      rejects('assets/sky/light-diffuse.ktx2', 'needs { diffuse, specular } or null'),
    ];
    if (bad.includes(false)) throw new Error(`A bad sky light file is accepted: ${bad.join()}`);
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 2) Environment.set({ skyLightFile: null });
  }
}

registerComponents({ SkyLightFileExample });
