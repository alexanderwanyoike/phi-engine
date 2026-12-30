import { Component } from 'phi-engine/scene';

/** A component that projectiles can hit. With it, Projectile does not import the enemies. */
export abstract class Hittable extends Component {
  abstract takeDamage(amount: number): void;
}
