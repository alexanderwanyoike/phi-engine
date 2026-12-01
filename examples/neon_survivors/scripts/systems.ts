import type { PhiContext } from "../../../sdk/phi";
import {
  ARENA_RADIUS,
  MAX_ENEMIES,
  PALETTE,
  PLAYER_DASH_SPEED,
  PLAYER_MAX_HP,
  PLAYER_SPEED,
} from "./config";
import { type Enemy, type GameState, nextRand } from "./state";

export function spawnBurst(
  ctx: PhiContext,
  s: GameState,
  x: number,
  y: number,
  r: number,
  g: number,
  b: number,
  count: number
): void {
  const ringId = ctx.spawn({
    tag: "fx",
    x,
    y,
    z: 0.4,
    scale: 0.45,
    color: [r, g, b, 0.9],
    emissive: 3.8,
    shape: "ring",
  });
  s.particles.push({
    id: ringId,
    x,
    y,
    vx: 0,
    vy: 0,
    life: 0.34,
    maxLife: 0.34,
    startScale: 0.45,
    endScale: 2.8,
    r,
    g,
    b,
    emissive: 3.8,
  });

  for (let i = 0; i < count; i++) {
    const a = nextRand(s) * Math.PI * 2;
    const spd = 4.0 + nextRand(s) * 8.5;
    const id = ctx.spawn({
      tag: "particle",
      x,
      y,
      z: 0.6,
      rotation: a,
      scale: 0.28,
      color: [r, g, b, 1.0],
      emissive: 4.0,
      shape: i % 2 === 0 ? "diamond" : "circle",
    });
    s.particles.push({
      id,
      x,
      y,
      vx: Math.cos(a) * spd,
      vy: Math.sin(a) * spd,
      life: 0.25 + nextRand(s) * 0.25,
      maxLife: 0.5,
      startScale: 0.30,
      endScale: 0.04,
      r,
      g,
      b,
      emissive: 4.0,
    });
  }
}

export function spawnEnemy(
  ctx: PhiContext,
  s: GameState,
  angle: number,
  dist: number,
  kind: "swarmer" | "tank"
): void {
  const x = Math.cos(angle) * dist;
  const y = Math.sin(angle) * dist;
  const isTank = kind === "tank";
  const id = ctx.spawn({
    name: isTank ? "neon_tank" : "neon_swarmer",
    tag: "enemy",
    x,
    y,
    z: 0.2,
    scale: isTank ? 0.92 : 0.58,
    color: isTank ? PALETTE.tankOrange : PALETTE.swarmerMagenta,
    emissive: isTank ? 2.8 : 3.1,
    shape: isTank ? "quad" : "diamond",
  });
  s.enemies.push({
    id,
    x,
    y,
    hp: isTank ? 3 : 1,
    speed: isTank ? 2.4 : 4.2 + nextRand(s) * 1.1,
    radius: isTank ? 0.95 : 0.62,
    kind,
    hitFlash: 0,
    spin: nextRand(s) * Math.PI * 2,
  });
}

export function spawnXpGem(ctx: PhiContext, s: GameState, x: number, y: number): void {
  const id = ctx.spawn({
    name: "xp_gem",
    tag: "pickup",
    x,
    y,
    z: 0.15,
    scale: 0.34,
    color: PALETTE.xpLime,
    emissive: 3.6,
    shape: "diamond",
  });
  s.gems.push({ id, x, y, phase: nextRand(s) * Math.PI * 2 });
}

export function updatePlayer(ctx: PhiContext, s: GameState): void {
  const dt = ctx.dt;
  const inp = ctx.input;

  s.invulnTimer = Math.max(0, s.invulnTimer - dt);
  s.dashCooldown = Math.max(0, s.dashCooldown - dt);

  if (inp.dash && s.dashCooldown <= 0) {
    s.dashCooldown = 1.1;
    s.dashTimer = 0.16;
    const len = Math.hypot(inp.move_x, inp.move_y);
    if (len > 0.1) {
      s.dashDirX = inp.move_x / len;
      s.dashDirY = inp.move_y / len;
    } else {
      s.dashDirX = Math.cos(s.pAngle);
      s.dashDirY = Math.sin(s.pAngle);
    }
    s.shake = Math.max(s.shake, 0.25);
    ctx.playSound("dash");
    spawnBurst(ctx, s, s.px, s.py, 0.1, 0.95, 1.0, 6);
  }

  if (s.dashTimer > 0) {
    s.dashTimer -= dt;
    s.px += s.dashDirX * PLAYER_DASH_SPEED * dt;
    s.py += s.dashDirY * PLAYER_DASH_SPEED * dt;
  } else {
    s.px += inp.move_x * PLAYER_SPEED * dt;
    s.py += inp.move_y * PLAYER_SPEED * dt;
  }

  const dist = Math.hypot(s.px, s.py);
  if (dist > ARENA_RADIUS) {
    s.px = (s.px / dist) * ARENA_RADIUS;
    s.py = (s.py / dist) * ARENA_RADIUS;
  }

  // Aim at nearest enemy or movement vector
  let nearest: Enemy | null = null;
  let nearestDist = 9999;
  for (const e of s.enemies) {
    const d = Math.hypot(e.x - s.px, e.y - s.py);
    if (d < nearestDist) {
      nearestDist = d;
      nearest = e;
    }
  }

  if (nearest && nearestDist < 15.0) {
    s.pAngle = Math.atan2(nearest.y - s.py, nearest.x - s.px);
  } else if (Math.hypot(inp.move_x, inp.move_y) > 0.1) {
    s.pAngle = Math.atan2(inp.move_y, inp.move_x);
  } else {
    s.pAngle = Math.atan2(inp.aim_y, inp.aim_x);
  }

  ctx.setTransform(s.playerId, s.px, s.py, s.pAngle, 0.85, 0.72, 1.0);
  const pulse = 1.25 + 0.1 * Math.sin(ctx.time * 5.0);
  ctx.setTransform(s.shieldRingId, s.px, s.py, ctx.time * 1.2, pulse, pulse, 0.8);

  if (s.invulnTimer > 0 && Math.floor(ctx.time * 24) % 2 === 0) {
    ctx.setColor(s.playerId, 1.0, 0.2, 0.35, 1.0, 4.5);
  } else {
    ctx.setColor(s.playerId, 0.06, 0.94, 1.0, 1.0, 3.5);
  }

  // Plasma firing
  s.fireCooldown -= dt;
  const shouldFire = inp.fire || (nearest !== null && nearestDist < 14.5);
  if (shouldFire && s.fireCooldown <= 0) {
    s.fireCooldown = Math.max(0.11, 0.24 - s.level * 0.015);
    const speed = 21.0;
    const bx = s.px + Math.cos(s.pAngle) * 0.85;
    const by = s.py + Math.sin(s.pAngle) * 0.85;
    const id = ctx.spawn({
      tag: "bullet",
      x: bx,
      y: by,
      z: 0.7,
      rotation: s.pAngle,
      scaleX: 0.44,
      scaleY: 0.20,
      color: PALETTE.bulletGold,
      emissive: 4.6,
      shape: "quad",
    });
    s.bullets.push({
      id,
      x: bx,
      y: by,
      vx: Math.cos(s.pAngle) * speed,
      vy: Math.sin(s.pAngle) * speed,
      life: 1.4,
    });
    ctx.playSound("shoot");
  }
}

export function updateCombatAndWaves(ctx: PhiContext, s: GameState): void {
  const dt = ctx.dt;

  s.spawnTimer -= dt;
  if (s.spawnTimer <= 0 && s.enemies.length < MAX_ENEMIES) {
    s.spawnTimer = Math.max(0.38, 0.95 - s.level * 0.05);
    const a = nextRand(s) * Math.PI * 2;
    spawnEnemy(ctx, s, a, 12.5 + nextRand(s) * 3.0, nextRand(s) < 0.26 ? "tank" : "swarmer");
  }

  // Bullets vs Enemies
  for (let i = s.bullets.length - 1; i >= 0; i--) {
    const b = s.bullets[i];
    b.x += b.vx * dt;
    b.y += b.vy * dt;
    b.life -= dt;

    let hit = false;
    for (let j = s.enemies.length - 1; j >= 0; j--) {
      const e = s.enemies[j];
      if (Math.hypot(b.x - e.x, b.y - e.y) < e.radius + 0.35) {
        hit = true;
        e.hp -= 1;
        e.hitFlash = 0.1;
        if (e.hp <= 0) {
          s.score += e.kind === "tank" ? 30 : 10;
          s.shake = Math.max(s.shake, e.kind === "tank" ? 0.35 : 0.18);
          ctx.playSound("explosion");
          spawnBurst(
            ctx,
            s,
            e.x,
            e.y,
            1.0,
            e.kind === "tank" ? 0.45 : 0.14,
            e.kind === "tank" ? 0.08 : 0.72,
            e.kind === "tank" ? 9 : 6
          );
          spawnXpGem(ctx, s, e.x, e.y);
          ctx.despawn(e.id);
          s.enemies.splice(j, 1);
        } else {
          ctx.playSound("hit");
        }
        break;
      }
    }

    if (hit || b.life <= 0) {
      ctx.despawn(b.id);
      s.bullets.splice(i, 1);
    } else {
      ctx.setTransform(b.id, b.x, b.y, Math.atan2(b.vy, b.vx), 0.44, 0.20, 0.7);
    }
  }

  // Enemy pursuit + player contact damage
  for (const e of s.enemies) {
    const dx = s.px - e.x;
    const dy = s.py - e.y;
    const d = Math.hypot(dx, dy) || 1;
    e.x += (dx / d) * e.speed * dt;
    e.y += (dy / d) * e.speed * dt;
    e.spin += (e.kind === "tank" ? 1.1 : 3.2) * dt;

    if (d < e.radius + 0.65 && s.invulnTimer <= 0 && s.dashTimer <= 0) {
      s.hp -= 1;
      s.invulnTimer = 1.0;
      s.shake = 0.45;
      ctx.playSound("hit");
      spawnBurst(ctx, s, s.px, s.py, 1.0, 0.18, 0.35, 8);
      if (s.hp <= 0) {
        ctx.log(`Shield depleted at Level ${s.level} (Score: ${s.score}) — restoring shield!`);
        s.hp = PLAYER_MAX_HP;
        s.score = Math.floor(s.score * 0.5);
      }
    }

    if (e.hitFlash > 0) {
      e.hitFlash -= dt;
      ctx.setColor(e.id, 1.0, 0.98, 0.9, 1.0, 5.2);
    } else if (e.kind === "tank") {
      ctx.setColor(e.id, 1.0, 0.38, 0.06, 1.0, 2.8);
    } else {
      ctx.setColor(e.id, 1.0, 0.10, 0.66, 1.0, 3.1);
    }

    const scale = e.kind === "tank" ? 0.92 : 0.58;
    ctx.setTransform(e.id, e.x, e.y, e.spin, scale, scale, 0.2);
  }
}

export function updateGemsParticlesAndHud(ctx: PhiContext, s: GameState): void {
  const dt = ctx.dt;

  for (let i = s.gems.length - 1; i >= 0; i--) {
    const g = s.gems[i];
    const dx = s.px - g.x;
    const dy = s.py - g.y;
    const d = Math.hypot(dx, dy);
    if (d < 4.5 && d > 0.01) {
      const pull = (4.5 - d) * 3.8;
      g.x += (dx / d) * pull * dt;
      g.y += (dy / d) * pull * dt;
    }
    if (d < 0.9) {
      ctx.despawn(g.id);
      s.gems.splice(i, 1);
      s.xp += 1;
      s.score += 5;
      if (s.xp >= s.level * 5) {
        s.xp = 0;
        s.level += 1;
        s.hp = Math.min(PLAYER_MAX_HP, s.hp + 1);
        s.shake = 0.35;
        ctx.playSound("level_up");
        spawnBurst(ctx, s, s.px, s.py, 0.25, 1.0, 0.38, 10);
        ctx.log(`Level up! Now Level ${s.level} (Score: ${s.score})`);
      } else {
        ctx.playSound("pickup");
      }
      continue;
    }
    const pulse = 0.31 + 0.07 * Math.sin(ctx.time * 6.0 + g.phase);
    ctx.setTransform(g.id, g.x, g.y, ctx.time * 2.4 + g.phase, pulse, pulse, 0.15);
  }

  for (let i = s.particles.length - 1; i >= 0; i--) {
    const p = s.particles[i];
    p.x += p.vx * dt;
    p.y += p.vy * dt;
    p.vx *= 0.93;
    p.vy *= 0.93;
    p.life -= dt;
    if (p.life <= 0) {
      ctx.despawn(p.id);
      s.particles.splice(i, 1);
      continue;
    }
    const t = 1.0 - p.life / p.maxLife;
    const scale = p.startScale + (p.endScale - p.startScale) * t;
    const alpha = Math.max(0, 1.0 - t);
    ctx.setTransform(p.id, p.x, p.y, ctx.time * 4.0, scale, scale, 0.5);
    ctx.setColor(p.id, p.r, p.g, p.b, alpha, p.emissive * (0.4 + 0.6 * alpha));
  }

  // Smooth camera tracking + screen shake
  s.camX += (s.px * 0.55 - s.camX) * Math.min(1, dt * 6.0);
  s.camY += (s.py * 0.55 - s.camY) * Math.min(1, dt * 6.0);
  s.shake = Math.max(0, s.shake - dt * 1.4);
  const sx = (nextRand(s) - 0.5) * s.shake;
  const sy = (nextRand(s) - 0.5) * s.shake;
  ctx.setCamera(s.camX + sx, s.camY + sy, 11.5);

  // Screen-space HUD bars (HP, XP progress, Dash recharge)
  const hpFill = s.hp / PLAYER_MAX_HP;
  const xpFill = s.xp / (s.level * 5);
  const dashFill = 1.0 - Math.min(1.0, s.dashCooldown / 1.1);
  ctx.setHud(
    [
      {
        x: -0.95,
        y: 0.88,
        width: 0.34,
        height: 0.045,
        fill: hpFill,
        color: hpFill > 0.35 ? PALETTE.hudHp : PALETTE.hudHpLow,
      },
      {
        x: -0.95,
        y: 0.82,
        width: 0.34,
        height: 0.028,
        fill: xpFill,
        color: PALETTE.hudXp,
      },
      {
        x: -0.95,
        y: 0.77,
        width: 0.22,
        height: 0.022,
        fill: dashFill,
        color: PALETTE.hudDash,
      },
    ],
    `Lv ${s.level} | Score ${s.score} | HP ${s.hp}/${PLAYER_MAX_HP}`
  );
}
