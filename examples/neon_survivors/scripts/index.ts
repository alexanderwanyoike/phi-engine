import { registerComponents } from 'phi-engine/scene';
import { EnemyChaser } from './EnemyChaser';
import { OrbitalShield } from './OrbitalShield';
import { ParticleFx } from './ParticleFx';
import { PlayerController } from './PlayerController';
import { PlayerHud } from './PlayerHud';
import { Projectile } from './Projectile';
import { WaveSpawner } from './WaveSpawner';
import { XpCrystal } from './XpCrystal';

registerComponents({
  PlayerController,
  PlayerHud,
  OrbitalShield,
  EnemyChaser,
  Projectile,
  XpCrystal,
  ParticleFx,
  WaveSpawner,
});
