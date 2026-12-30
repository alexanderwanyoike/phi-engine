// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "change_sky"
      | "pause"
      | "switch_scene"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes:
      | "pan_x";
    scenes:
      | "scenes/gallery-2d.scn"
      | "scenes/gallery-3d.scn";
    layers:
      | "default";
    renderTextures:
      | "rift-view";
    viewLayers:
      | "default"
      | "rift";
    prefabs: never;
    models:
      | "assets/models/meshy.glb";
    images:
      | "assets/images/tiles-metal-rough.png"
      | "assets/images/tiles-normal.png"
      | "assets/images/tiles-occlusion.png";
    sounds: never;
    effects: never;
    clips: {
      "assets/models/meshy.glb": never;
    };
    bones: Record<never, never>;
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: Record<never, never>;
    materials: {
      "assets/materials/aurora-sky.mat": "sky";
      "assets/materials/dusk-sky.mat": "sky";
    };
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
