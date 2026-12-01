// Neon Survivors — Clean modular TypeScript entry point for Phi Engine.

import type { PhiContext } from "../../../sdk/phi";
import { PALETTE } from "./config";
import { createInitialState } from "./state";
import {
  spawnEnemy,
  spawnXpGem,
  updateCombatAndWaves,
  updateGemsParticlesAndHud,
  updatePlayer,
} from "./systems";

const state = createInitialState();

export function onInit(ctx: PhiContext): void {
  state.playerId = ctx.spawn({
    name: "player",
    tag: "player",
    x: 0,
    y: 0,
    z: 1.0,
    scaleX: 0.85,
    scaleY: 0.72,
    color: PALETTE.playerCyan,
    emissive: 3.5,
    shape: "triangle",
  });

  state.shieldRingId = ctx.spawn({
    name: "player_shield_ring",
    tag: "fx",
    x: 0,
    y: 0,
    z: 0.8,
    scale: 1.32,
    color: PALETTE.shieldCyan,
    emissive: 2.2,
    shape: "ring",
  });

  for (let i = 0; i < 8; i++) {
    const a = (i / 8) * Math.PI * 2 + 0.3;
    spawnEnemy(ctx, state, a, 7.5 + (i % 3) * 1.8, i % 3 === 0 ? "tank" : "swarmer");
  }

  for (let i = 0; i < 5; i++) {
    const a = (i / 5) * Math.PI * 2 + 0.9;
    spawnXpGem(ctx, state, Math.cos(a) * 4.8, Math.sin(a) * 4.8);
  }

  ctx.log("Neon Survivors initialized (multi-file TypeScript bundle in QuickJS)");
}

export function onUpdate(ctx: PhiContext): void {
  updatePlayer(ctx, state);
  updateCombatAndWaves(ctx, state);
  updateGemsParticlesAndHud(ctx, state);
}
