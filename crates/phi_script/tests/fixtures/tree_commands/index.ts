import { registerComponents } from 'phi-engine/scene';
import { BuildTree } from './BuildTree';
import { RejectParent } from './RejectParent';
import { RetryTree } from './RetryTree';

registerComponents({ BuildTree, RejectParent, RetryTree });
