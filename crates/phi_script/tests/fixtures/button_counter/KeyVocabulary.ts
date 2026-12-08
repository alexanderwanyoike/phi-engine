import { Key } from "phi-engine/input";
import { Component } from "phi-engine/scene";

export class KeyVocabulary extends Component {
  public expected: string[] = [];

  override onStart(): void {
    const names = Object.values(Key);
    if (names.length !== this.expected.length || names.some((name, i) => name !== this.expected[i])) {
      throw new Error(`Key values must match the order of KeyCode::ALL. Got ${JSON.stringify(names)}.`);
    }
    if (!Object.isFrozen(Key)) throw new Error("Key must be frozen");
  }
}
