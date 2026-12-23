import { registerComponents } from 'phi-engine/scene';
import { FailedPulse } from './FailedPulse';
import { PausedPulse } from './PausedPulse';
import { PulseMessages } from './PulseMessages';
import { PulseOnce } from './PulseOnce';
import { PulseOnStart } from './PulseOnStart';
import { PulseOnPress } from './PulseOnPress';
import { ReadStatus } from './ReadStatus';
import { SceneChange } from './SceneChange';
import { StopLater } from './StopLater';
import { ThrowingDestroy } from './ThrowingDestroy';

registerComponents({
  FailedPulse,
  PausedPulse,
  PulseMessages,
  PulseOnce,
  PulseOnStart,
  PulseOnPress,
  ReadStatus,
  SceneChange,
  StopLater,
  ThrowingDestroy,
});
