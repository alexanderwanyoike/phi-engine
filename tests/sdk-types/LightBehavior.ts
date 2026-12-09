import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

export class LightBehavior extends Component {
  color = Color.White;

  intensity = 1;

  radius = 2;
}
