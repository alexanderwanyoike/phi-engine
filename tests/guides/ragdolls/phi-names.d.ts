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
      | "enemies"
      | "enemy_parts"
      | "world";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs:
      | "prefabs/door-2d.pfb"
      | "prefabs/door.pfb"
      | "prefabs/enemy.pfb";
    models:
      | "assets/models/block.glb";
    images: never;
    sounds: never;
    effects: never;
    clips: {
      "assets/models/block.glb": "Aim" | "AimWalk" | "Punch" | "Walk";
    };
    bones: {
      "assets/models/block.glb": "Block" | "Hips" | "HipsBlock" | "LegLeft" | "LegLeftBlock" | "LegRight" | "LegRightBlock" | "Spine" | "Torso" | "Head" | "HeadBlock" | "ArmLeft" | "ArmLeftBlock" | "ArmRight" | "ArmRightBlock";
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
