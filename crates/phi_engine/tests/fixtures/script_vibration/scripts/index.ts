import { registerComponents } from 'phi-engine/scene';
import { FailedPulse } from './FailedPulse';
import { PulseMessages } from './PulseMessages';
import { PulseOnce } from './PulseOnce';
import { PulseOnPress } from './PulseOnPress';
import { ReadStatus } from './ReadStatus';
import { SceneChange } from './SceneChange';
import { StopLater } from './StopLater';

registerComponents({
  FailedPulse,
  PulseMessages,
  PulseOnce,
  PulseOnPress,
  ReadStatus,
  SceneChange,
  StopLater,
});
