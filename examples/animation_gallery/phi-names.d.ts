// Made by phi from phi.toml and the project files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "pause"
      | "switch_scene"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes: never;
    scenes:
      | "scenes/gallery-3d.scn"
      | "scenes/gallery-side.scn";
    layers:
      | "default";
    renderTextures: never;
    viewLayers:
      | "default";
    prefabs:
      | "prefabs/fighter.pfb";
    models:
      | "assets/models/block-character.glb";
    images: never;
    sounds:
      | "assets/sounds/step.wav";
    effects:
      | "assets/effects/hit-sparks.vfx";
    clips: {
      "assets/models/block-character.glb": "Aim" | "AimWalk" | "Punch" | "Walk";
    };
    bones: {
      "assets/models/block-character.glb": "Block" | "Hips" | "HipsBlock" | "LegLeft" | "LegLeftBlock" | "LegRight" | "LegRightBlock" | "Spine" | "Torso" | "Head" | "HeadBlock" | "ArmLeft" | "ArmLeftBlock" | "ArmRight" | "ArmRightBlock";
    };
    markers: {
      "assets/models/block-character.glb": {
        "contact": "Punch";
        "step": "Walk";
      };
    };
    cloth: Record<never, never>;
    emitters: {
      "assets/effects/hit-sparks.vfx": "sparks";
    };
    materials: Record<never, never>;
    cubeMaps: never;
    fonts: never;
    audioBuses: never;
  }
}
