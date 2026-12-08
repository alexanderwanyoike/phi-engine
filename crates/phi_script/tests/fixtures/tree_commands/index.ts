import { registerComponents } from 'phi-engine/scene';
import { BuildTree } from './BuildTree';
import { RejectParent } from './RejectParent';
import { RetryTree } from './RetryTree';
import { ObserveMissing } from './ObserveMissing';
import { SpawnUnderOwner } from './SpawnUnderOwner';

registerComponents({ BuildTree, RejectParent, RetryTree, ObserveMissing, SpawnUnderOwner });
