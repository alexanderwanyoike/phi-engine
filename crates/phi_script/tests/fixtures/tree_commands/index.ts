import { registerComponents } from 'phi-engine/scene';
import { BuildTree } from './BuildTree';
import { RejectParent } from './RejectParent';
import { RetryTree } from './RetryTree';
import { ObserveMissing } from './ObserveMissing';
import { SpawnUnderOwner } from './SpawnUnderOwner';

import { ReparentAndRetry } from './ReparentAndRetry';
import { SpawnDetach } from './SpawnDetach';
import { RejectAndDestroy } from './RejectAndDestroy';
import { RejectSibling } from './RejectSibling';
import { SpawnOwnTree } from './SpawnOwnTree';
import { DestroyStaleTree } from './DestroyStaleTree';
import { RetryCycle } from './RetryCycle';
import { RejectStaleCycle } from './RejectStaleCycle';
import { WatchSpawned } from './WatchSpawned';
import { FailAfterCommands } from './FailAfterCommands';

registerComponents({
  BuildTree,
  RejectParent,
  RetryTree,
  ObserveMissing,
  SpawnUnderOwner,
  ReparentAndRetry,
  SpawnDetach,
  RejectAndDestroy,
  RejectSibling,
  SpawnOwnTree,
  DestroyStaleTree,
  RetryCycle,
  RejectStaleCycle,
  WatchSpawned,
  FailAfterCommands,
});
