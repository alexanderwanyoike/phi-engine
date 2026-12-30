import { registerComponents } from "phi-engine/scene";
import { BoneReader } from "./BoneReader";
import { ReadAndThrowOnSignal } from "./ReadAndThrowOnSignal";
import { ReadAtSceneEnd } from "./ReadAtSceneEnd";
import { ReadOnSignal } from "./ReadOnSignal";
import { ReplaceOnSignal } from "./ReplaceOnSignal";
import { countUpdates } from "./updateCounts";
import { UpdateWatch } from "./UpdateWatch";
import { WriteAndThrowOnSignal } from "./WriteAndThrowOnSignal";
import { WriteOnSignal } from "./WriteOnSignal";

registerComponents({
  BoneReader,
  ReadAndThrowOnSignal,
  ReadAtSceneEnd,
  ReadOnSignal,
  ReplaceOnSignal,
  UpdateWatch,
  WriteAndThrowOnSignal,
  WriteOnSignal,
});
countUpdates();
