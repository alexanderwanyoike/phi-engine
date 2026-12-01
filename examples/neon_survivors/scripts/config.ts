import type { RgbaColor } from "../../../sdk/phi";

export const ARENA_RADIUS = 17.2;
export const PLAYER_SPEED = 7.8;
export const PLAYER_DASH_SPEED = 22.0;
export const PLAYER_MAX_HP = 5;
export const MAX_ENEMIES = 28;

export const PALETTE = {
  playerCyan: [0.06, 0.94, 1.0, 1.0] as RgbaColor,
  shieldCyan: [0.12, 0.85, 1.0, 0.55] as RgbaColor,
  bulletGold: [1.0, 0.86, 0.18, 1.0] as RgbaColor,
  swarmerMagenta: [1.0, 0.10, 0.66, 1.0] as RgbaColor,
  tankOrange: [1.0, 0.38, 0.06, 1.0] as RgbaColor,
  xpLime: [0.22, 1.0, 0.32, 1.0] as RgbaColor,
  hitFlash: [1.0, 0.98, 0.90, 1.0] as RgbaColor,
  hudHp: [0.08, 0.95, 0.72, 0.95] as RgbaColor,
  hudHpLow: [1.0, 0.18, 0.35, 0.95] as RgbaColor,
  hudXp: [0.35, 1.0, 0.25, 0.95] as RgbaColor,
  hudDash: [0.15, 0.80, 1.0, 0.92] as RgbaColor,
};
