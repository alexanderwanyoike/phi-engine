import { Color, type Vector2, type Vector3 } from "phi-engine/math";
import { Component } from "phi-engine/scene";
import { copyToEntity, namedValue } from "./namedValues";

/**
 * A plain write outside a class body. A class body is always strict code, but this function is
 * strict only when the host runs the bundle in strict mode.
 */
function writeFirstField(named: Vector2 | Vector3 | Color): void {
  if (named instanceof Color) named.r = 2;
  else named.x = 2;
}

/**
 * Writes 2 to the first field of the named value that `value` names in its first update. Each
 * update then copies the named value to the entity.
 */
export class WriteNamedValue extends Component {
  public value = "";

  private wrote = false;

  override onUpdate(_dt: number): void {
    const named = namedValue(this.value);
    if (!this.wrote) {
      this.wrote = true;
      writeFirstField(named);
    }
    copyToEntity(this, named);
  }
}
