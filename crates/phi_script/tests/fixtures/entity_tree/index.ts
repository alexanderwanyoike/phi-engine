import { Component, registerComponents, type Entity } from 'phi-engine/scene';

class TreeReader extends Component {
  private leaf: Entity | null = null;

  override onStart(): void {
    const [first, second] = this.entity.children;
    this.leaf = this.entity.findChild('leaf');
    const ordered = first?.name === 'first' && second?.name === 'second';
    const linked = first?.parent === this.entity && this.entity.parent === null;
    const found = this.leaf?.parent === first && this.entity.findChild('missing') === null;
    this.transform2d.x = Number(ordered && linked && found);
  }

  override onUpdate(): void {
    if (this.leaf && !this.leaf.isAlive && this.entity.findChild('leaf') === null) {
      this.transform2d.y = this.entity.children.length;
    }
  }
}

class RemoveLeaf extends Component {
  override onDestroy(): void {
    this.entity.findChild('leaf')?.destroy();
  }
}

class CountLeafRemoval extends Component {
  override onDestroy(): void {
    const reader = this.scene.findByName('reader');
    if (reader) reader.transform2d.rotation += 1;
  }
}

class RetryOrderReader extends Component {
  private originalFirst: Entity | null = null;

  override onStart(): void {
    const [first] = this.entity.children;
    this.originalFirst = first ?? null;
    throw new Error('The first step fails after the tree links arrive.');
  }

  override onUpdate(): void {
    const [first, second] = this.entity.children;
    this.transform2d.x = Number(first?.name === 'second' && second === this.originalFirst);
  }
}

registerComponents({ TreeReader, RemoveLeaf, CountLeafRemoval, RetryOrderReader });
