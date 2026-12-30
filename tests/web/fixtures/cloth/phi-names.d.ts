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
      | "cloth"
      | "parts"
      | "world";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs: never;
    models:
      | "assets/models/cloth.glb";
    images: never;
    sounds: never;
    effects: never;
    clips: {
      "assets/models/cloth.glb": "idle" | "jump" | "turn" | "walk";
    };
    bones: {
      "assets/models/cloth.glb": "Root" | "Torso" | "Neck" | "TailA_0_0" | "TailA_0_1" | "TailA_0_2" | "TailA_1_0" | "TailA_1_1" | "TailA_1_2" | "TailA_2_0" | "TailA_2_1" | "TailA_2_2" | "TailA_3_0" | "TailA_3_1" | "TailA_3_2" | "TailA_4_0" | "TailA_4_1" | "TailA_4_2" | "TailA_5_0" | "TailA_5_1" | "TailA_5_2" | "TailA_6_0" | "TailA_6_1" | "TailA_6_2" | "TailA_7_0" | "TailA_7_1" | "TailA_7_2" | "TailA_8_0" | "TailA_8_1" | "TailA_8_2" | "TailA_9_0" | "TailA_9_1" | "TailA_9_2" | "TailA_10_0" | "TailA_10_1" | "TailA_10_2" | "TailA_11_0" | "TailA_11_1" | "TailA_11_2" | "TailA_12_0" | "TailA_12_1" | "TailA_12_2" | "TailA_13_0" | "TailA_13_1" | "TailA_13_2" | "TailA_14_0" | "TailA_14_1" | "TailA_14_2" | "TailA_15_0" | "TailA_15_1" | "TailA_15_2" | "TailA_16_0" | "TailA_16_1" | "TailA_16_2" | "TailA_17_0" | "TailA_17_1" | "TailA_17_2" | "TailA_18_0" | "TailA_18_1" | "TailA_18_2" | "TailA_19_0" | "TailA_19_1" | "TailA_19_2" | "TailA_20_0" | "TailA_20_1" | "TailA_20_2" | "TailA_21_0" | "TailA_21_1" | "TailA_21_2" | "TailA_22_0" | "TailA_22_1" | "TailA_22_2" | "TailA_23_0" | "TailA_23_1" | "TailA_23_2" | "TailA_24_0" | "TailA_24_1" | "TailA_24_2" | "TailA_25_0" | "TailA_25_1" | "TailA_25_2" | "TailA_26_0" | "TailA_26_1" | "TailA_26_2" | "TailA_27_0" | "TailA_27_1" | "TailA_27_2" | "TailA_28_0" | "TailA_28_1" | "TailA_28_2" | "TailA_29_0" | "TailA_29_1" | "TailA_29_2" | "TailA_30_0" | "TailA_30_1" | "TailA_30_2" | "TailB_0_0" | "TailB_0_1" | "TailB_0_2" | "TailB_1_0" | "TailB_1_1" | "TailB_1_2" | "TailB_2_0" | "TailB_2_1" | "TailB_2_2" | "TailB_3_0" | "TailB_3_1" | "TailB_3_2" | "TailB_4_0" | "TailB_4_1" | "TailB_4_2" | "TailB_5_0" | "TailB_5_1" | "TailB_5_2" | "TailB_6_0" | "TailB_6_1" | "TailB_6_2" | "TailB_7_0" | "TailB_7_1" | "TailB_7_2" | "TailB_8_0" | "TailB_8_1" | "TailB_8_2" | "TailB_9_0" | "TailB_9_1" | "TailB_9_2" | "TailB_10_0" | "TailB_10_1" | "TailB_10_2" | "TailB_11_0" | "TailB_11_1" | "TailB_11_2" | "TailB_12_0" | "TailB_12_1" | "TailB_12_2" | "TailB_13_0" | "TailB_13_1" | "TailB_13_2" | "TailB_14_0" | "TailB_14_1" | "TailB_14_2" | "TailB_15_0" | "TailB_15_1" | "TailB_15_2" | "TailB_16_0" | "TailB_16_1" | "TailB_16_2" | "TailB_17_0" | "TailB_17_1" | "TailB_17_2" | "TailB_18_0" | "TailB_18_1" | "TailB_18_2" | "TailB_19_0" | "TailB_19_1" | "TailB_19_2" | "TailB_20_0" | "TailB_20_1" | "TailB_20_2" | "TailB_21_0" | "TailB_21_1" | "TailB_21_2" | "TailB_22_0" | "TailB_22_1" | "TailB_22_2" | "TailB_23_0" | "TailB_23_1" | "TailB_23_2" | "TailB_24_0" | "TailB_24_1" | "TailB_24_2" | "TailB_25_0" | "TailB_25_1" | "TailB_25_2" | "TailB_26_0" | "TailB_26_1" | "TailB_26_2" | "TailB_27_0" | "TailB_27_1" | "TailB_27_2" | "TailB_28_0" | "TailB_28_1" | "TailB_28_2" | "TailB_29_0" | "TailB_29_1" | "TailB_29_2" | "TailB_30_0" | "TailB_30_1" | "TailB_30_2" | "LeftArm" | "Cape_0_0" | "RightArm" | "Cape_0_2" | "Cape_0_1" | "Cape_1_0" | "Cape_1_1" | "Cape_1_2" | "Cape_2_0" | "Cape_2_1" | "Cape_2_2" | "Cape_3_0" | "Cape_3_1" | "Cape_3_2" | "Cape_4_0" | "Cape_4_1" | "Cape_4_2" | "Tails";
    };
    markers: Record<never, never>;
    cloth: {
      "assets/models/cloth.glb": "tail_a" | "tail_b";
    };
    emitters: Record<never, never>;
    materials: Record<never, never>;
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
