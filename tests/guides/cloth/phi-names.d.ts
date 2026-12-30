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
      | "characters"
      | "cloth"
      | "parts"
      | "world";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs:
      | "prefabs/runner.pfb";
    models:
      | "assets/models/runner.glb";
    images: never;
    sounds: never;
    effects: never;
    clips: {
      "assets/models/runner.glb": "idle" | "jump" | "turn" | "walk";
    };
    bones: {
      "assets/models/runner.glb": "Root" | "Torso" | "Neck" | "TailA_0_0" | "TailA_0_1" | "TailA_0_2" | "TailA_1_0" | "TailA_1_1" | "TailA_1_2" | "TailA_2_0" | "TailA_2_1" | "TailA_2_2" | "TailA_3_0" | "TailA_3_1" | "TailA_3_2" | "TailA_4_0" | "TailA_4_1" | "TailA_4_2" | "TailB_0_0" | "TailB_0_1" | "TailB_0_2" | "TailB_1_0" | "TailB_1_1" | "TailB_1_2" | "TailB_2_0" | "TailB_2_1" | "TailB_2_2" | "TailB_3_0" | "TailB_3_1" | "TailB_3_2" | "TailB_4_0" | "TailB_4_1" | "TailB_4_2" | "LeftArm" | "Cape_0_0" | "RightArm" | "Cape_0_2" | "Cape_0_1" | "Cape_1_0" | "Cape_1_1" | "Cape_1_2" | "Cape_2_0" | "Cape_2_1" | "Cape_2_2" | "Cape_3_0" | "Cape_3_1" | "Cape_3_2" | "Cape_4_0" | "Cape_4_1" | "Cape_4_2" | "Tails";
    };
    markers: Record<never, never>;
    cloth: {
      "assets/models/runner.glb": "tail_a" | "tail_b";
    };
    emitters: Record<never, never>;
    materials: Record<never, never>;
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
