import type { PhysicsService } from './PhysicsService';
import { RuntimePhysics } from './RuntimePhysics';

export const runtimePhysics = new RuntimePhysics();

export const Physics: PhysicsService = runtimePhysics;
