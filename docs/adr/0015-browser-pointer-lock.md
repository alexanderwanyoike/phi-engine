# ADR 0015: Phi reports the browser pointer lock

- **Status**: Accepted
- **Date**: 2026-12-08

## Context

Winit 0.30.13 requests browser pointer lock without options. It does not report the lock promise or the browser's lock change events. The game must know if the browser accepted the request.

## Decision

The engine owns the pointer lock on the web. It listens for trusted canvas clicks and key presses. It calls `requestPointerLock` with `unadjustedMovement` and retries without that option only on `NotSupportedError`. Older browsers can report the result through the document events alone.

The document's `pointerlockchange` and `pointerlockerror` events go through `HostEvent::PointerLock`. A game reads `Cursor.Pending` until the document confirms the lock. The host releases the lock for free and hidden modes, menus and loss of focus. It removes its listeners when the game stops. Winit still gives mouse movement.

## Consequences

The browser can refuse a request. The game waits for the next player input and does not request the lock on each frame. Chrome on Linux uses adjusted motion when raw motion is not available. A sandboxed iframe must permit pointer lock.

Winit 0.31 adds a raw motion option. When Phi upgrades, check if winit can report the lock result and replace this module.

## Sources

- [Winit 0.30.13 browser canvas](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/web/web_sys/canvas.rs)
- [MDN Pointer Lock API](https://developer.mozilla.org/en-US/docs/Web/API/Pointer_Lock_API)
- [MDN requestPointerLock](https://developer.mozilla.org/en-US/docs/Web/API/Element/requestPointerLock)
- [Pointer Lock 2.0](https://w3c.github.io/pointerlock/)
