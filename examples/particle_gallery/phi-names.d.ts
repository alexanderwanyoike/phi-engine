// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "pause"
      | "switch_scene"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes: never;
    scenes:
      | "scenes/gallery-2d.scn"
      | "scenes/gallery-3d.scn";
    layers:
      | "default";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs: never;
    models: never;
    images:
      | "assets/images/smoke.png";
    sounds: never;
    effects:
      | "assets/effects/fire.vfx"
      | "assets/effects/ring-sparks.vfx"
      | "assets/effects/smoke-column.vfx"
      | "assets/effects/trail.vfx";
    clips: Record<never, never>;
    bones: Record<never, never>;
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: {
      "assets/effects/fire.vfx": "embers" | "flames";
      "assets/effects/ring-sparks.vfx": "sparks";
      "assets/effects/smoke-column.vfx": "smoke";
      "assets/effects/trail.vfx": "head" | "trail";
    };
    materials: Record<never, never>;
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
