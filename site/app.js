// Theme persistence (warm paper light default, optional dark drafting mode)
(function initTheme() {
  const saved = localStorage.getItem("phi-theme");
  if (saved === "dark") {
    document.documentElement.setAttribute("data-theme", "dark");
  }
  const btn = document.getElementById("theme-toggle");
  if (!btn) return;

  const syncLabel = () => {
    const isDark = document.documentElement.getAttribute("data-theme") === "dark";
    btn.textContent = isDark ? "Light paper" : "Dark slate";
  };
  syncLabel();

  btn.addEventListener("click", () => {
    const nextDark = document.documentElement.getAttribute("data-theme") !== "dark";
    if (nextDark) {
      document.documentElement.setAttribute("data-theme", "dark");
      localStorage.setItem("phi-theme", "dark");
    } else {
      document.documentElement.removeAttribute("data-theme");
      localStorage.setItem("phi-theme", "light");
    }
    syncLabel();
  });
})();

// Hero golden-ratio specimen switcher
const SPECIMENS = {
  runner3d: {
    img: "assets/crystal_runner_3d.png",
    alt: "Crystal Runner 3D hovercraft game rendered with GGX PBR and dynamic point lights",
    path: "examples/crystal_runner_3d",
    kicker: "3D Action Game",
    title: "Crystal Runner 3D",
    desc: "Pilot a hovering craft across a metallic skyway arena. Jump over patrolling sentinel obelisks, trigger speed bursts, and collect floating energy shards casting colored specular reflections across the floor.",
    input: "jump, boost, move_x, move_z",
    scripts: "4 OOP Component classes",
    renderer: "Forward+ PBR + 5-level HDR bloom",
    rustCode: "0 lines (pure phi.toml project)",
    cmd: "cargo run -p phi_cli -- run examples/crystal_runner_3d",
  },
  survivors2d: {
    img: "assets/neon_survivors.png",
    alt: "Neon Survivors 2D top-down arena shooter with analytical SDF sprites and HUD bars",
    path: "examples/neon_survivors",
    kicker: "2D Top-Down Shooter",
    title: "Neon Survivors",
    desc: "Survive escalating enemy waves with auto-targeting plasma fire, directional dash shockwaves, magnetic XP crystals, screen-space HUD bars, and procedural audio effects.",
    input: "shoot, dash, move_x, move_y",
    scripts: "7 OOP Component classes",
    renderer: "Analytical SDF + 5-level HDR bloom",
    rustCode: "0 lines (pure phi.toml project)",
    cmd: "cargo run -p phi_cli -- run examples/neon_survivors",
  },
};

document.querySelectorAll("[data-specimen]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const data = SPECIMENS[btn.dataset.specimen];
    if (!data) return;
    document.querySelectorAll("[data-specimen]").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");

    const img = document.getElementById("specimen-img");
    if (img) {
      img.src = data.img;
      img.alt = data.alt;
    }
    const set = (id, text) => {
      const el = document.getElementById(id);
      if (el) el.textContent = text;
    };
    set("specimen-path", data.path);
    set("specimen-kicker", data.kicker);
    set("specimen-title", data.title);
    set("specimen-desc", data.desc);
    set("specimen-input", data.input);
    set("specimen-scripts", data.scripts);
    set("specimen-renderer", data.renderer);
    set("specimen-rust", data.rustCode);
    set("specimen-cmd", data.cmd);
  });
});

// Interactive Frame Lifecycle Explorer
const STAGES = {
  pre: {
    title: "PreUpdate: gather hardware, RPC commands, and hot-reload changes",
    desc: "Before any game logic runs, Phi polls keyboard, mouse, and gamepads through the game's InputMap, drains live TCP JSON-RPC mutations from phi_rpc, and checks whether any TypeScript file changed on disk.",
    tags: ["phi_input::evaluate_frame", "phi_rpc::poll", "phi_script::check_hot_reload", "SceneCommand queue"],
    code: `// Triggered automatically before physics or gameplay ticks.
// Input bindings come straight from phi.toml:
[input.actions]
jump = [{ device = "key", code = "Space" }, { device = "gamepad", code = "South" }]`,
  },
  fixed: {
    title: "FixedUpdate: deterministic 60 Hz physics and simulation",
    desc: "Runs at a fixed 1/60 second step regardless of monitor refresh rate. Every TypeScript component receives onFixedUpdate(dt), and headless UDP servers advance authoritative player simulation here.",
    tags: ["Component.onFixedUpdate(dt)", "60 Hz fixed accumulator", "phi_net::NetServer::step"],
    code: `override onFixedUpdate(dt: number): void {
  const ix = Input.axis("move_x");
  const iz = Input.axis("move_z");
  this.transform3d.translate(ix * this.maxSpeed * dt, 0, iz * this.maxSpeed * dt);

  if (this.transform3d.y <= 0.86 && Input.actionJustPressed("jump")) {
    this.vy = this.jumpForce;
    Audio.play("jump");
  }
  this.vy -= 26.0 * dt;
  this.transform3d.y = Math.max(0.85, this.transform3d.y + this.vy * dt);
}`,
  },
  update: {
    title: "Update: per-frame behaviors, camera smoothing, and HUD",
    desc: "Newly spawned components execute onStart() once, followed by onUpdate(dt) on all active components. Use this stage for camera follow, animations, visual feedback, and HUD bar updates.",
    tags: ["Component.onStart()", "Component.onUpdate(dt)", "Component.onDestroy()"],
    code: `override onUpdate(dt: number): void {
  const p = this.transform3d.position;
  this.camPos = this.camPos.lerp(new Vector3(p.x * 0.72, p.y + 6.4, p.z + 11.2), dt * 6);
  Camera.set3D(this.camPos, new Vector3(p.x * 0.85, p.y + 0.6, p.z - 1.5), 50);

  Hud.setBars([
    { x: -0.95, y: 0.88, width: 0.34, height: 0.04, fill: this.hp / this.maxHp, color: Color.NEON_CYAN },
  ]);
}`,
  },
  post: {
    title: "PostUpdate: audio dispatch and input edge commit",
    desc: "Queued PlaySoundEvent requests synthesize and play procedural audio through rodio (or increment AudioStats headlessly), and current keyboard/mouse states commit to previous-frame buffers for just_pressed detection.",
    tags: ["phi_audio::PlaySoundEvent", "phi_input::end_frame", "Headless-safe"],
    code: `// Anywhere in onFixedUpdate or onUpdate:
Audio.play("pickup");
Audio.play("explosion");
Audio.play("jump");`,
  },
  render: {
    title: "Render: unified 2D and 3D wgpu HDR pipeline",
    desc: "3D PBR meshes and 2D analytical SDF sprites write linear HDR radiance into one Rgba16Float buffer, feeding a 5-level Call of Duty mip-chain bloom pass, ACES filmic tonemapping, vibrance/saturation grading, and crisp HUD bars.",
    tags: ["3D GGX PBR", "2D SDF Sprites", "5-Level Mip Bloom", "ACES + Vibrance", "Headless PNG"],
    code: `# Render any project headlessly on Vulkan without a display server:
cargo run -p phi_cli -- run examples/crystal_runner_3d \\
  --screenshot frame.png --frames 60`,
  },
};

document.querySelectorAll("[data-stage]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const info = STAGES[btn.dataset.stage];
    if (!info) return;
    document.querySelectorAll("[data-stage]").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");

    const title = document.getElementById("stage-title");
    const desc = document.getElementById("stage-desc");
    const tags = document.getElementById("stage-tags");
    const code = document.getElementById("stage-code");
    if (title) title.textContent = info.title;
    if (desc) desc.textContent = info.desc;
    if (code) code.textContent = info.code;
    if (tags) {
      tags.innerHTML = info.tags.map((t) => `<span>${t}</span>`).join("");
    }
  });
});

// Interactive Project File Explorer
const PROJECT_FILES = {
  manifest: {
    name: "examples/crystal_runner_3d/phi.toml",
    note: "Declares window dimensions, HDR bloom defaults, and custom input actions for this game.",
    code: `[project]
name = "Crystal Runner 3D"
entry_scene = "scenes/main.scene.json"
scripts_entry = "scripts/index.ts"

[window]
width = 1280
height = 720

[post_process]
bloom_enabled = true
bloom_threshold = 0.90
bloom_intensity = 0.50
saturation = 1.24
vibrance = 0.20

[input.actions]
jump  = [{ device = "key", code = "Space" }, { device = "gamepad", code = "South" }]
boost = [{ device = "key", code = "Shift" }, { device = "gamepad", code = "East" }]

[input.axes.move_x]
positive = [{ device = "key", code = "D" }, { device = "key", code = "Right" }]
negative = [{ device = "key", code = "A" }, { device = "key", code = "Left" }]
gamepad_axis = "LeftStickX"`,
  },
  scene: {
    name: "examples/crystal_runner_3d/scenes/main.scene.json",
    note: "Human-diffable JSON declaring starting cameras, lighting, entities, and attached scripts with initial props.",
    code: `{
  "version": 1,
  "camera3d": {
    "position": [0.0, 7.2, 13.5],
    "target": [0.0, 1.2, 0.0],
    "fov_y_degrees": 50.0
  },
  "entities": [
    {
      "name": "PlayerCraft",
      "tag": "player",
      "transform3d": { "position": [0, 0.85, 4], "rotation": [0, 0, 0, 1], "scale": [1.05, 0.52, 1.55] },
      "mesh3d": {
        "shape": "cube",
        "material": { "albedo": { "r": 0.08, "g": 0.9, "b": 1.0, "a": 1.0 }, "emissive_strength": 1.7 }
      },
      "point_light": { "color": { "r": 0.08, "g": 0.9, "b": 1.0, "a": 1.0 }, "intensity": 12.0, "radius": 15.0 },
      "scripts": [
        { "component": "HoverCraftController", "props": { "maxSpeed": 13.0, "jumpForce": 10.5 } }
      ]
    }
  ]
}`,
  },
  controller: {
    name: "examples/crystal_runner_3d/scripts/HoverCraftController.ts",
    note: "Object-oriented Component handling 60 Hz physics, jumping, boost bursts, camera follow, and HUD bars.",
    code: `import { Audio, Camera, Color, Component, Hud, Input, Vector3 } from "../../../sdk";

export class HoverCraftController extends Component {
  public maxSpeed = 13.0;
  public jumpForce = 10.5;
  public hp = 4;
  private vx = 0;
  private vy = 0;
  private vz = 0;

  override onFixedUpdate(dt: number): void {
    const ix = Input.axis("move_x");
    const iz = Input.axis("move_z");
    this.vx = (this.vx + ix * 42 * dt) * Math.exp(-5.5 * dt);
    this.vz = (this.vz + iz * 42 * dt) * Math.exp(-5.5 * dt);

    if (this.transform3d.y <= 0.88 && Input.actionJustPressed("jump")) {
      this.vy = this.jumpForce;
      Audio.play("jump");
    }
    this.vy -= 26.0 * dt;
    this.transform3d.translate(this.vx * dt, this.vy * dt, this.vz * dt);
    if (this.transform3d.y < 0.85) {
      this.transform3d.y = 0.85;
      this.vy = 0;
    }
    this.transform3d.rotZ = -ix * 0.25;
  }
}`,
  },
  shard: {
    name: "examples/crystal_runner_3d/scripts/EnergyShard.ts",
    note: "Queries the player entity via this.scene.findByName and calls typed methods via getComponent.",
    code: `import { Component, Time } from "../../../sdk";
import { HoverCraftController } from "./HoverCraftController";

export class EnergyShard extends Component {
  public baseY = 1.6;
  public phase = 0;
  public points = 10;

  override onFixedUpdate(_dt: number): void {
    const playerEntity = this.scene.findByName("PlayerCraft");
    if (!playerEntity) return;

    if (this.transform3d.position.distanceTo(playerEntity.transform3d.position) < 1.65) {
      playerEntity.getComponent(HoverCraftController)?.collectShard(this.points);
      this.transform3d.x = -this.transform3d.x * 0.85;
      this.transform3d.z = -this.transform3d.z * 0.85;
    }
  }

  override onUpdate(dt: number): void {
    this.transform3d.rotY += 2.2 * dt;
    this.transform3d.y = this.baseY + Math.sin(Time.elapsed * 3.2 + this.phase) * 0.35;
  }
}`,
  },
  index: {
    name: "examples/crystal_runner_3d/scripts/index.ts",
    note: "Single entry point registering every Component class so JSON scenes can instantiate them by name.",
    code: `import { registerComponents } from "../../../sdk";
import { ArenaManager } from "./ArenaManager";
import { EnergyShard } from "./EnergyShard";
import { HoverCraftController } from "./HoverCraftController";
import { PatrolSentinel } from "./PatrolSentinel";

registerComponents({
  HoverCraftController,
  EnergyShard,
  PatrolSentinel,
  ArenaManager,
});`,
  },
};

document.querySelectorAll("[data-file]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const f = PROJECT_FILES[btn.dataset.file];
    if (!f) return;
    document.querySelectorAll("[data-file]").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");

    const name = document.getElementById("file-name");
    const note = document.getElementById("file-note");
    const code = document.getElementById("file-code");
    if (name) name.textContent = f.name;
    if (note) note.textContent = f.note;
    if (code) code.textContent = f.code;
  });
});

// Copy buttons on code plates
document.querySelectorAll(".copy-btn").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const pre = btn.parentElement?.querySelector("pre");
    if (!pre) return;
    try {
      await navigator.clipboard.writeText(pre.innerText);
      const prev = btn.textContent;
      btn.textContent = "Copied";
      setTimeout(() => {
        btn.textContent = prev;
      }, 1300);
    } catch {
      btn.textContent = "Failed";
    }
  });
});
