# Agentic MCP Specification (`phi_mcp`)

Phi Engine is built to be **first-class controllable by AI agents** via the **Model Context Protocol (MCP)** over JSON-RPC 2.0 (`stdio` or local TCP).

## Core Principle

Every visual editor action maps to a `phi_scene::SceneCommand`. `phi_mcp` exposes those exact commands as MCP tools, plus visual inspection (`render_capture_viewport`) and deterministic playtesting (`playtest_inject_input`, `playtest_step_frames`).

## Available MCP Tools (v0.1)

| Tool Name | Purpose |
| :--- | :--- |
| `engine_get_state` | Returns frame count, elapsed time, entity count, camera state, and current `PostProcessSettings`. |
| `scene_list_entities` | Lists all entities in the active world with IDs, names, tags, 2D/3D transforms, and sprite/emissive properties. |
| `scene_spawn_entity` | Spawns a new entity with name, tag, position, scale, rotation, shape (`quad`, `circle`, `ring`, `diamond`, `triangle`), RGBA color, and HDR `emissive` glow intensity. |
| `scene_update_entity` | Updates transform, color, shape, or emissive intensity of an existing entity live. |
| `scene_despawn_entity` | Removes an entity from the world by ID. |
| `scene_export_json` | Exports the entire active scene as a clean JSON document. |
| `render_set_post_process` | Live-tunes `bloom_enabled`, `bloom_threshold`, `bloom_intensity`, `saturation`, `vibrance`, `exposure`, and `contrast`. |
| `render_capture_viewport` | Renders the live scene through the real `wgpu` HDR + Bloom + Color Grading pipeline to a PNG file and returns its path and dimensions so the agent can visually inspect it. |
| `playtest_inject_input` | Injects synthetic movement (`move_x`, `move_y`), `fire`, `dash`, and `aim` inputs for automated playtesting. |
| `playtest_step_frames` | Steps the engine simulation deterministically by `N` frames at a fixed `dt` (default `1/60s`). |

## Example Agent Visual Feedback Loop

```text
Agent                          Phi Engine (MCP Server)
  │                                      │
  ├─ scene_spawn_entity (neon boss) ────▶│ Spawns boss with emissive = 3.5
  ├─ render_set_post_process (bloom) ───▶│ Adjusts bloom_intensity = 0.65
  ├─ playtest_step_frames (count: 30) ──▶│ Advances simulation 0.5s
  ├─ render_capture_viewport ───────────▶│ Renders HDR + Bloom PNG via wgpu
  │◀── returns /tmp/phi_frame.png ───────┤
  │  (Agent inspects PNG visually!)      │
  ├─ render_set_post_process (tune) ────▶│ Refines saturation & bloom
```

## Transport

* **`stdio` mode (`--mcp`)**: Newline-delimited JSON-RPC 2.0 on stdin/stdout (logs go strictly to `stderr` so stdout stays clean MCP protocol traffic). Works directly with any MCP-compatible host (Antigravity, Claude Desktop, Cursor, etc.).
* **Future (Milestone 2)**: Local TCP/WebSocket sidecar mode so an MCP agent can attach live to a running windowed editor session!
