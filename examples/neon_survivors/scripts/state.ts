import { PLAYER_MAX_HP } from "./config";

export interface Bullet {
  id: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
}

export interface Enemy {
  id: number;
  x: number;
  y: number;
  hp: number;
  speed: number;
  radius: number;
  kind: "swarmer" | "tank";
  hitFlash: number;
  spin: number;
}

export interface Particle {
  id: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  startScale: number;
  endScale: number;
  r: number;
  g: number;
  b: number;
  emissive: number;
}

export interface XpGem {
  id: number;
  x: number;
  y: number;
  phase: number;
}

export interface GameState {
  playerId: number;
  shieldRingId: number;
  px: number;
  py: number;
  pAngle: number;
  hp: number;
  invulnTimer: number;
  camX: number;
  camY: number;
  shake: number;
  fireCooldown: number;
  dashCooldown: number;
  dashTimer: number;
  dashDirX: number;
  dashDirY: number;
  spawnTimer: number;
  score: number;
  level: number;
  xp: number;
  rngState: number;
  bullets: Bullet[];
  enemies: Enemy[];
  particles: Particle[];
  gems: XpGem[];
}

export function createInitialState(): GameState {
  return {
    playerId: 0,
    shieldRingId: 0,
    px: 0,
    py: 0,
    pAngle: 0,
    hp: PLAYER_MAX_HP,
    invulnTimer: 0,
    camX: 0,
    camY: 0,
    shake: 0,
    fireCooldown: 0,
    dashCooldown: 0,
    dashTimer: 0,
    dashDirX: 1,
    dashDirY: 0,
    spawnTimer: 0,
    score: 0,
    level: 1,
    xp: 0,
    rngState: 133742,
    bullets: [],
    enemies: [],
    particles: [],
    gems: [],
  };
}

export function nextRand(state: GameState): number {
  state.rngState = (state.rngState * 1664525 + 1013904223) >>> 0;
  return state.rngState / 4294967296;
}
