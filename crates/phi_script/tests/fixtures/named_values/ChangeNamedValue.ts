import { Component } from "phi-engine/scene";
import { copyToEntity, namedValue } from "./namedValues";

/**
 * Tries to set each field of the named value that `value` names to 2 in its first update. Each
 * update then copies the named value to the entity.
 */
export class ChangeNamedValue extends Component {
  public value = "";

  private tried = false;

  override onUpdate(_dt: number): void {
    const named = namedValue(this.value);
    if (!this.tried) {
      this.tried = true;
      Object.assign(named, Object.fromEntries(Object.keys(named).map((key) => [key, 2])));
    }
    copyToEntity(this, named);
  }
}
