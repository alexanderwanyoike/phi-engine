use std::path::Path;

/// Scaffolds a clean, immediately runnable Phi game project (`phi.toml`, `scenes/main.scene.json`,
/// and object-oriented TypeScript `Component` scripts).
pub fn create_project(
    target_dir: &Path,
    is_3d: bool,
    sdk_import_path: &str,
) -> std::io::Result<()> {
    let name = target_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("phi_game");

    std::fs::create_dir_all(target_dir.join("scenes"))?;
    std::fs::create_dir_all(target_dir.join("scripts"))?;

    if is_3d {
        write_3d_template(target_dir, name, sdk_import_path)?;
    } else {
        write_2d_template(target_dir, name, sdk_import_path)?;
    }

    Ok(())
}

fn write_2d_template(dir: &Path, name: &str, sdk: &str) -> std::io::Result<()> {
    let manifest = format!(
        r#"[project]
name = "{name}"
entry_scene = "scenes/main.scene.json"
scripts_entry = "scripts/index.ts"

[window]
width = 1280
height = 720

[post_process]
bloom_enabled = true
bloom_threshold = 0.85
bloom_intensity = 0.50
bloom_knee = 0.35
exposure = 1.10
saturation = 1.24
vibrance = 0.20
contrast = 1.05

[input.actions]
action = [{{ device = "key", code = "Space" }}, {{ device = "gamepad", code = "South" }}]

[input.axes.move_x]
positive = [{{ device = "key", code = "D" }}, {{ device = "key", code = "Right" }}]
negative = [{{ device = "key", code = "A" }}, {{ device = "key", code = "Left" }}]
gamepad_axis = "LeftStickX"

[input.axes.move_y]
positive = [{{ device = "key", code = "W" }}, {{ device = "key", code = "Up" }}]
negative = [{{ device = "key", code = "S" }}, {{ device = "key", code = "Down" }}]
gamepad_axis = "LeftStickY"
"#
    );

    let scene = r#"{
  "version": 1,
  "camera2d": {
    "position": [0.0, 0.0],
    "half_height": 11.0,
    "clear_color": { "r": 0.02, "g": 0.025, "b": 0.04, "a": 1.0 },
    "show_grid": true
  },
  "entities": [
    {
      "name": "Player",
      "tag": "player",
      "transform2d": { "position": [0.0, 0.0], "rotation": 0.0, "scale": [0.9, 0.75], "z": 1.0 },
      "sprite2d": {
        "color": { "r": 0.08, "g": 0.90, "b": 1.0, "a": 1.0 },
        "emissive": 3.0,
        "shape": "triangle",
        "visible": true
      },
      "scripts": [
        { "component": "PlayerController", "props": { "speed": 8.0 } }
      ]
    }
  ]
}
"#;

    let player_ts = format!(
        r#"import {{ Audio, Camera, Component, Input }} from "{sdk}";

export class PlayerController extends Component {{
  public speed = 8.0;

  override onStart(): void {{
    this.log("PlayerController started");
  }}

  override onFixedUpdate(dt: number): void {{
    const move = Input.vector("move_x", "move_y");
    this.transform2d.translate(move.x * this.speed * dt, move.y * this.speed * dt);
    if (move.lengthSquared() > 0.01) {{
      this.transform2d.rotation = move.angle();
    }}
  }}

  override onUpdate(_dt: number): void {{
    if (Input.actionJustPressed("action")) {{
      Audio.play("shoot");
    }}
    Camera.set2D(this.transform2d.x * 0.5, this.transform2d.y * 0.5, 11.0);
  }}
}}
"#
    );

    let index_ts = format!(
        r#"import {{ registerComponents }} from "{sdk}";
import {{ PlayerController }} from "./PlayerController";

registerComponents({{
  PlayerController,
}});
"#
    );

    std::fs::write(dir.join("phi.toml"), manifest)?;
    std::fs::write(dir.join("scenes/main.scene.json"), scene)?;
    std::fs::write(dir.join("scripts/PlayerController.ts"), player_ts)?;
    std::fs::write(dir.join("scripts/index.ts"), index_ts)?;
    Ok(())
}

fn write_3d_template(dir: &Path, name: &str, sdk: &str) -> std::io::Result<()> {
    let manifest = format!(
        r#"[project]
name = "{name}"
entry_scene = "scenes/main.scene.json"
scripts_entry = "scripts/index.ts"

[window]
width = 1280
height = 720

[post_process]
bloom_enabled = true
bloom_threshold = 0.90
bloom_intensity = 0.52
bloom_knee = 0.35
exposure = 1.12
saturation = 1.26
vibrance = 0.22
contrast = 1.06

[input.actions]
jump = [{{ device = "key", code = "Space" }}, {{ device = "gamepad", code = "South" }}]

[input.axes.move_x]
positive = [{{ device = "key", code = "D" }}, {{ device = "key", code = "Right" }}]
negative = [{{ device = "key", code = "A" }}, {{ device = "key", code = "Left" }}]
gamepad_axis = "LeftStickX"

[input.axes.move_z]
positive = [{{ device = "key", code = "S" }}, {{ device = "key", code = "Down" }}]
negative = [{{ device = "key", code = "W" }}, {{ device = "key", code = "Up" }}]
gamepad_axis = "LeftStickY"
"#
    );

    let scene = r#"{
  "version": 1,
  "camera3d": {
    "position": [0.0, 6.5, 11.0],
    "target": [0.0, 1.0, 0.0],
    "up": [0.0, 1.0, 0.0],
    "fov_y_degrees": 50.0,
    "near": 0.1,
    "far": 200.0,
    "sky_zenith": { "r": 0.03, "g": 0.045, "b": 0.10, "a": 1.0 },
    "sky_horizon": { "r": 0.10, "g": 0.08, "b": 0.18, "a": 1.0 }
  },
  "entities": [
    {
      "name": "Floor",
      "tag": "world",
      "transform3d": { "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [36.0, 1.0, 36.0] },
      "mesh3d": {
        "shape": "plane",
        "material": {
          "albedo": { "r": 0.10, "g": 0.13, "b": 0.18, "a": 1.0 },
          "metallic": 0.72,
          "roughness": 0.28,
          "emissive": { "r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0 },
          "emissive_strength": 0.0
        },
        "visible": true
      }
    },
    {
      "name": "Player",
      "tag": "player",
      "transform3d": { "position": [0.0, 0.8, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 0.6, 1.4] },
      "mesh3d": {
        "shape": "cube",
        "material": {
          "albedo": { "r": 0.12, "g": 0.88, "b": 1.0, "a": 1.0 },
          "metallic": 0.3,
          "roughness": 0.2,
          "emissive": { "r": 0.12, "g": 0.88, "b": 1.0, "a": 1.0 },
          "emissive_strength": 1.8
        },
        "visible": true
      },
      "point_light": {
        "color": { "r": 0.12, "g": 0.88, "b": 1.0, "a": 1.0 },
        "intensity": 10.0,
        "radius": 14.0
      },
      "scripts": [
        { "component": "PlayerController", "props": { "speed": 10.0, "jumpForce": 9.5 } }
      ]
    }
  ]
}
"#;

    let player_ts = format!(
        r#"import {{ Audio, Camera, Component, Input, Vector3 }} from "{sdk}";

export class PlayerController extends Component {{
  public speed = 10.0;
  public jumpForce = 9.5;
  private vy = 0;

  override onFixedUpdate(dt: number): void {{
    const ix = Input.axis("move_x");
    const iz = Input.axis("move_z");
    this.transform3d.translate(ix * this.speed * dt, 0, iz * this.speed * dt);

    if (this.transform3d.y <= 0.81 && Input.actionJustPressed("jump")) {{
      this.vy = this.jumpForce;
      Audio.play("jump");
    }}
    this.vy -= 24.0 * dt;
    this.transform3d.y += this.vy * dt;
    if (this.transform3d.y < 0.8) {{
      this.transform3d.y = 0.8;
      this.vy = 0;
    }}
  }}

  override onUpdate(_dt: number): void {{
    const p = this.transform3d.position;
    Camera.set3D(new Vector3(p.x, p.y + 6.0, p.z + 10.5), new Vector3(p.x, p.y + 0.5, p.z));
  }}
}}
"#
    );

    let index_ts = format!(
        r#"import {{ registerComponents }} from "{sdk}";
import {{ PlayerController }} from "./PlayerController";

registerComponents({{
  PlayerController,
}});
"#
    );

    std::fs::write(dir.join("phi.toml"), manifest)?;
    std::fs::write(dir.join("scenes/main.scene.json"), scene)?;
    std::fs::write(dir.join("scripts/PlayerController.ts"), player_ts)?;
    std::fs::write(dir.join("scripts/index.ts"), index_ts)?;
    Ok(())
}
