// Made by phi from phi.toml and the project files. Do not change it by hand.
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
      | "gloom"
      | "ground"
      | "obstacle"
      | "warden";
    renderTextures: never;
    viewLayers:
      | "default"
      | "hearth_fittings"
      | "lamp_fittings";
    prefabs:
      | "prefabs/barrel.pfb"
      | "prefabs/hearth.pfb"
      | "prefabs/lamp-stand.pfb";
    models: never;
    images: never;
    sounds:
      | "assets/music/cool-adventure.ogg"
      | "assets/sounds/dash.wav"
      | "assets/sounds/explosion.wav"
      | "assets/sounds/hit.wav"
      | "assets/sounds/level_up.wav"
      | "assets/sounds/pickup.wav";
    effects:
      | "assets/effects/lamp-sparks.vfx";
    clips: Record<never, never>;
    bones: Record<never, never>;
    markers: Record<never, never>;
    cloth: Record<never, never>;
    emitters: {
      "assets/effects/lamp-sparks.vfx": "embers";
    };
    materials: Record<never, never>;
    cubeMaps: never;
    fonts:
      | "fonts/Bangers-Regular.ttf";
    audioBuses:
      | "effects"
      | "music";
  }
}
