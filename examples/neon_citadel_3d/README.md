# Neon Citadel 3D (3D PBR + HDR Bloom Showcase)

Demonstrates Phi Engine's potato-friendly **3D Forward+ PBR renderer** sharing the exact same `Rgba16Float` HDR mip-chain bloom & ACES/saturation color-grading pipeline as 2D games.

## Features Exercised
- Procedural 3D primitives (`Plane`, `Cube`, `Cylinder`, `Sphere`, `Pyramid`)
- Cook-Torrance GGX PBR shading (`metallic`, `roughness`, `albedo`, `emissive`)
- Directional sun + stylized hemisphere sky/ground ambient bounce
- Orbiting dynamic `PointLight` emitters illuminating dark metallic citadel pillars
- Live local JSON-RPC server (`127.0.0.1:7742`) — spawn new 3D meshes or tune bloom while watching!

## Running
```bash
# Interactive 3D viewport (WASD/Arrows orbit & zoom, +/- adjusts bloom live)
cargo run -p neon_citadel_3d

# Render a headless 1280x720 3D PBR + Bloom screenshot
cargo run -p neon_citadel_3d -- --screenshot neon_citadel_3d.png --frames 60
```
