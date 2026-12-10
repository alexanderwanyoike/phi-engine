// The exports map of the package has no path to this file, so game code cannot name these keys.

export const entity = Symbol('entity');

export const scene = Symbol('scene');

export const removeUi = Symbol('removeUi');

export const setEntityParent = Symbol('setEntityParent');

export const answer = Symbol('answer');

export const setEntityWorldTransforms = Symbol('setEntityWorldTransforms');
export const queueEntityWorldPosition = Symbol('queueEntityWorldPosition');

export const engineData = Symbol('engineData');

export const queueEntityParent = Symbol('queueEntityParent');

export const physicsRotation = Symbol('physicsRotation');

export const physicsVelocity = Symbol('physicsVelocity');

export const bindCharacter = Symbol('bindCharacter');
export const attachComponent = Symbol('attachComponent');
export const markEntityDestroyed = Symbol('markEntityDestroyed');
export const componentName = Symbol('componentName');
export const fromSpriteSnapshot = Symbol('fromSpriteSnapshot');

export const readTransformOptions = Symbol('readTransformOptions');
export const bindTransformOwner = Symbol('bindTransformOwner');
export const setRawTransform2d = Symbol('setRawTransform2d');
export const setRawTransform3d = Symbol('setRawTransform3d');
export const markTransform2dDirty = Symbol('markTransform2dDirty');
export const markTransform3dDirty = Symbol('markTransform3dDirty');
export const watchEntityData = Symbol('watchEntityData');
export const bindDataOwner = Symbol('bindDataOwner');
export const markDataDirty = Symbol('markDataDirty');
export const rawColor = Symbol('rawColor');
export const rawEmissive = Symbol('rawEmissive');
export const packTransform2d = Symbol('packTransform2d');
export const packTransform3d = Symbol('packTransform3d');
export const clearTransformDirty = Symbol('clearTransformDirty');
export const setEntityWorld3dFlat = Symbol('setEntityWorld3dFlat');
export const DATA_SPRITE = 1;
export const DATA_MESH = 2;
export const DATA_POINT = 4;
export const DATA_SPOT = 8;
export const DATA_PHYSICS = 16;

export const updateEntityName = Symbol('updateEntityName');
export const updateEntityTag = Symbol('updateEntityTag');
export const onComponentAttached = Symbol('onComponentAttached');
