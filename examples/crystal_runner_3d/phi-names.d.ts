// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "boost"
      | "jump"
      | "pause"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes:
      | "move_x"
      | "move_z";
    scenes:
      | "scenes/main.scn";
    layers:
      | "default";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs: never;
    models: never;
    images: never;
    sounds:
      | "assets/sounds/dash.wav"
      | "assets/sounds/hit.wav"
      | "assets/sounds/jump.wav"
      | "assets/sounds/level_up.wav"
      | "assets/sounds/pickup.wav";
    effects: never;
    clips: Record<never, never>;
    bones: Record<never, never>;
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: Record<never, never>;
    materials: Record<never, never>;
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
