import { Component, Entity, type SceneAccessor } from 'phi-engine/scene';

// @ts-expect-error Entity is only a type, so game code cannot make one with new Entity().
export type EntityClass = typeof Entity;

// @ts-expect-error markDestroyed() is an engine member of an entity.
export type MarkDestroyed = Entity['markDestroyed'];

// @ts-expect-error The component list is an engine member of an entity.
export type Components = Entity['components'];

// @ts-expect-error hasTransform2d is an engine member of an entity.
export type HasTransform2d = Entity['hasTransform2d'];

// @ts-expect-error hasTransform3d is an engine member of an entity.
export type HasTransform3d = Entity['hasTransform3d'];

// @ts-expect-error Entity.log() is an engine member. Component.log() is the game call.
export type EntityLog = Entity['log'];

// @ts-expect-error removeUi() is an engine member of a component.
export type RemoveUi = Component['removeUi'];

// @ts-expect-error destroySelf() is gone. this.entity.destroy() is the one way.
export type DestroySelf = Component['destroySelf'];

// @ts-expect-error scene.destroy() is gone. entity.destroy() is the one way.
export type SceneDestroy = SceneAccessor['destroy'];

export class EntityProbe extends Component {
  check(other: Entity, otherScene: SceneAccessor): void {
    // @ts-expect-error Phi sets the entity of a component, so a script cannot set it.
    this.entity = other;

    // @ts-expect-error Phi sets the scene of a component, so a script cannot set it.
    this.scene = otherScene;

    this.entity.visible = !other.visible;

    // @ts-expect-error visible takes only true and false.
    this.entity.visible = 'no';

    // @ts-expect-error isVisibleInTree is the result of the tree, so a script cannot set it.
    this.entity.isVisibleInTree = false;

    otherScene.spawn({ visible: false, children: [{ visible: false }] });

    this.log(`${other.name}: ${other.isVisibleInTree}`);
    other.destroy();
    this.entity.destroy();
  }
}
