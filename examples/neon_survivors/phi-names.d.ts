// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "dash"
      | "pause"
      | "shoot"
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
      | "enemy"
      | "pickup"
      | "player"
      | "projectile"
      | "world";
    renderTextures:
      | "minimap";
    viewLayers:
      | "default"
      | "minimap";
    prefabs: never;
    models: never;
    images:
      | "assets/effects/hit-circle.png"
      | "assets/effects/hit-diamond.png"
      | "assets/effects/hit-ring.png";
    sounds:
      | "assets/music/urban-shop.ogg"
      | "assets/sounds/dash.wav"
      | "assets/sounds/explosion.wav"
      | "assets/sounds/hit.wav"
      | "assets/sounds/level_up.wav"
      | "assets/sounds/pickup.wav"
      | "assets/sounds/shoot.wav";
    effects:
      | "assets/effects/hit-burst.vfx";
    clips: Record<never, never>;
    bones: Record<never, never>;
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: {
      "assets/effects/hit-burst.vfx": "circles" | "diamonds" | "ring";
    };
    materials: Record<never, never>;
    cubeMaps: never;
    fonts:
      | "fonts/Exo2-Bold.ttf"
      | "fonts/Exo2-Regular.ttf";
    audioBuses:
      | "effects"
      | "music";
  }
}
