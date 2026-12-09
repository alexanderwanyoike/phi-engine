import { Input, Press } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

class Jumper extends Component {
  private velocity = 0;

  override onFixedUpdate(): void {
    // Integer motion in each fixed step makes equality exact on desktop and web.
    this.velocity -= 1;
    this.transform2d.y = Math.max(0, this.transform2d.y + this.velocity);
    if (this.transform2d.y === 0) {
      this.velocity = 0;
      if (Input.action('jump', Press.PressedWithin(0.12))) {
        this.velocity = 6;
        this.transform2d.y = this.velocity;
      }
    }
  }
}

registerComponents({ Jumper });
