import { registerComponents } from "phi-engine/scene";
import { BoneReader } from "./BoneReader";
import { ReadAtSceneEnd } from "./ReadAtSceneEnd";
import { ReadOnSignal } from "./ReadOnSignal";
import { WriteAndThrowOnSignal } from "./WriteAndThrowOnSignal";
import { WriteOnSignal } from "./WriteOnSignal";

registerComponents({
  BoneReader,
  ReadAtSceneEnd,
  ReadOnSignal,
  WriteAndThrowOnSignal,
  WriteOnSignal,
});
