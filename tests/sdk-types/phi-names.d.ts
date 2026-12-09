// The names of a test game, in the form that `phi types` writes, for the type tests.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "dash"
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
      | "scenes/main.scn"
      | "scenes/title.scn";
    models:
      | "assets/models/hero.glb";
    images:
      | "assets/images/hero.png";
    sounds:
      | "assets/sounds/step.wav";
    models:
      | "assets/models/hero.glb";
    images:
      | "assets/images/hero.png";
    sounds:
      | "assets/sounds/step.wav";
  }
}
