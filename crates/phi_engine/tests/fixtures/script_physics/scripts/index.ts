import { registerComponents } from "phi-engine/scene";
import { PhysicsPoseProbe } from "./PhysicsPoseProbe";

import { ImpulseProbe } from "./ImpulseProbe";

import { MassImpulseProbe } from "./MassImpulseProbe";

import { RejectedPhysicsSpawn } from "./RejectedPhysicsSpawn";

import { PhysicsValidationProbe } from "./PhysicsValidationProbe";

registerComponents({ PhysicsPoseProbe, ImpulseProbe, MassImpulseProbe, RejectedPhysicsSpawn, PhysicsValidationProbe });
