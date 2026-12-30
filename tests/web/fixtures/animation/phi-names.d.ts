// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "animate"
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
    models:
      | "assets/models/strip.glb";
    images: never;
    sounds: never;
    effects: never;
    clips: {
      "assets/models/strip.glb": "Bend";
    };
    bones: {
      "assets/models/strip.glb": "Armature" | "Root" | "Tip" | "Strip";
    };
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: Record<never, never>;
    materials: Record<never, never>;
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
