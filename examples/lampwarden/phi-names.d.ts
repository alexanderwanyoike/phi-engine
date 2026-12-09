// Made by phi from phi.toml, scene files and prefab paths. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "light"
      | "pause"
      | "sprint"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes:
      | "move_forward"
      | "move_x";
    scenes:
      | "scenes/main.scn"
      | "scenes/title.scn";
    layers:
      | "default";
    prefabs: never;
  }
}
