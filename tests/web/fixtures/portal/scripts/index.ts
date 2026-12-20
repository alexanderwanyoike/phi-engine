import { Time } from 'phi-engine/game';
import { Color, Quaternion, Vector3 } from 'phi-engine/math';
import { Camera, TextureCamera3D, ViewLayer } from 'phi-engine/render';
import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

const HalfTurn = Quaternion.fromAxisAngle(Vector3.Up, Math.PI);

class PortalView extends Component {
  override onStart(): void {
    const lens = this.get(TextureCamera3D);
    const surface = this.scene.findByName('Portal surface')?.get(Mesh3D);
    if (!lens || !surface) throw new Error('The view needs its camera and surface.');
    const eye = Camera.main3D;
    Camera.set3D(eye.position.clone(), eye.target.clone(), { layers: ['display'] });
    lens.target = 'feed';
    lens.layers = ['remote'];
    surface.albedo = Color.Black.clone();
    surface.emissive = Color.White.clone();
    surface.emissiveStrength = 1;
    surface.emissiveTexture = { renderTexture: 'feed' };
    surface.textureMapping = 'screen';
    surface.unlit = true;
  }

  override onUpdate(): void {
    const near = this.scene.findByName('Near portal');
    const far = this.scene.findByName('Far portal');
    const lens = this.get(TextureCamera3D);
    if (!near || !far || !lens) throw new Error('The view needs two portals.');
    const eye = Camera.main3D;
    const nearTurn = near.worldTransform3d.rotation;
    const farTurn = far.worldTransform3d.rotation;
    const turn = farTurn.multiply(HalfTurn).multiply(nearTurn.inverse());
    const eyeTurn = Quaternion.lookRotation(eye.target.sub(eye.position), eye.up);
    const offset = eye.position.sub(near.worldTransform3d.position);
    this.transform3d.position = far.worldTransform3d.position.add(turn.rotate(offset));
    this.transform3d.rotation = turn.multiply(eyeTurn);
    lens.clipPlane =
      Time.frame >= 3
        ? {
            point: far.worldTransform3d.position,
            normal: farTurn.rotate(new Vector3(0, 0, -1)),
          }
        : null;
    if (Time.frame >= 5) {
      const green = this.scene.findByName('Feed green')?.get(ViewLayer);
      if (!green) throw new Error('The sphere needs a view layer.');
      green.name = 'display';
    }
  }
}

registerComponents({ PortalView });
