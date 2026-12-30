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
    renderTextures:
      | "map"
      | "portal-view";
    viewLayers:
      | "default"
      | "minimap"
      | "portal";
    layers:
      | "props"
      | "world";
    models:
      | "assets/models/hero.glb"
      | "assets/models/npc.glb"
      | "assets/models/still.glb";
    clips: {
      "assets/models/hero.glb": "Idle" | "Run" | "Walk";
      "assets/models/npc.glb": "Wave";
      "assets/models/still.glb": never;
    };
    bones: {
      "assets/models/hero.glb": "Hips" | "Spine02" | "Spine01" | "Neck";
      "assets/models/npc.glb": "Root" | "Hand";
    };
    markers: {
      "assets/models/hero.glb": {
        "contact": "Run";
        "step": "Run" | "Walk";
      };
    };
    cloth: {
      "assets/models/hero.glb": "tail_a" | "tail_b";
    };
    images:
      | "assets/images/hero.png";
    sounds:
      | "assets/sounds/step.wav";
    effects:
      | "assets/effects/hit-burst.vfx"
      | "assets/effects/wraith-ink.vfx";
    emitters: {
      "assets/effects/hit-burst.vfx": "ring" | "shards";
      "assets/effects/wraith-ink.vfx": "plume" | "trail";
    };
    materials: {
      "assets/materials/crt.mat": "screen";
      "assets/materials/space-sky.mat": "sky";
      "assets/materials/stone.mat": "mesh";
      "assets/materials/storm-sky.mat": "sky";
    };
    cubeMaps:
      | "assets/sky/storm-diffuse.ktx2"
      | "assets/sky/storm-specular.ktx2";
    fonts:
      | "fonts/Bangers-Regular.ttf"
      | "fonts/Exo2-Regular.ttf";
    audioBuses:
      | "effects"
      | "music";
  }
}
