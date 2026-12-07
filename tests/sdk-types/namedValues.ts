import { Color, Vector2, Vector3 } from 'phi-engine/math';

// @ts-expect-error Vector2.Right is a named value, so it is read-only.
Vector2.Right.x = 2;

// @ts-expect-error Vector3.Up is a named value, so it is read-only.
Vector3.Up.y = 2;

// @ts-expect-error Color.White is a named value, so it is read-only.
Color.White.a = 0.5;

const right: Vector2 = Vector2.Right.clone();
right.x = 2;

const up: Vector3 = Vector3.Up.scale(2);
up.y = 3;

const white: Color = Color.White.withAlpha(0.5);
white.a = 0.25;
