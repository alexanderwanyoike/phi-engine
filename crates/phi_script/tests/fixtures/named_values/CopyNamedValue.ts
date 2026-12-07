import { Component } from "phi-engine/scene";
import { copyToEntity, namedValue } from "./namedValues";

/** Copies the named value that `value` names to the entity. */
export class CopyNamedValue extends Component {
  public value = "";

  override onUpdate(_dt: number): void {
    copyToEntity(this, namedValue(this.value));
  }
}
