// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "pause"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes: never;
    scenes:
      | "scenes/main.scn";
    layers:
      | "default";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs: never;
    models: never;
    images:
      | "assets/sky.png";
    sounds: never;
    effects: never;
    clips: Record<never, never>;
    bones: Record<never, never>;
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: Record<never, never>;
    materials: {
      "assets/edge.mat": "screen";
      "assets/paint.mat": "mesh";
      "assets/sky.mat": "sky";
    };
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
