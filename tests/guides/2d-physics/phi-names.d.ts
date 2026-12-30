// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "pause"
      | "push"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes:
      | "move_x"
      | "move_y";
    scenes:
      | "scenes/main.scn";
    layers:
      | "ghost"
      | "pickup"
      | "player"
      | "props"
      | "world";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs:
      | "prefabs/coin.pfb"
      | "prefabs/crate.pfb"
      | "prefabs/ghost.pfb"
      | "prefabs/player.pfb"
      | "prefabs/wall.pfb";
    models: never;
    images:
      | "assets/images/player.png";
    sounds: never;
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
