---
layout: page
title: Rust game engine with TypeScript scripts
pageClass: home
---

<main class="vp-doc">

<section class="row hero">
<div class="intro">

# A Rust game engine you script in TypeScript {#top}

Phi is an engine for 2D and 3D games. Put your scenes in JSON files and your game logic in TypeScript. The Rust engine does the rendering, input and sound.

Phi is in early development, and its API will change.

<div class="actions">

[Run and change the game](./guide){.action-primary}
[See what works](./status){.action-secondary}

</div>
</div>

<figure>
<img src="/lampwarden/chase.webp" width="1600" height="1000" fetchpriority="high" alt="A warden in a red coat carries a lantern across a dark courtyard. A grey Gloom is beside the warden. A fire and two lamps are burning." />
<figcaption>Lampwarden, a game made with Phi. The Gloom beside the warden takes oil from the lantern.</figcaption>
</figure>
</section>

<section class="row play">
<div class="intro">

## Keep all five lamps burning

Light all the lamps at the same time to bring the dawn. Each lamp burns for a limited time. There are three nights, and each night is more difficult.

Your lantern uses oil all the time. Go back to the fire to fill it. Glooms take your oil in the dark, but they stay out of the light of the fire and burning lamps.

</div>

<div class="frames">
<figure>
<img src="/lampwarden/three.webp" width="1600" height="1000" loading="lazy" alt="The warden stands beside a burning lamp with a Gloom near it. Three of the five lamp markers are on." />
<figcaption>The bars at the top left show the oil and the lamps. Here, three lamps are burning.</figcaption>
</figure>
<figure>
<img src="/lampwarden/start.webp" width="1200" height="750" loading="lazy" alt="The warden stands beside the fire in a dark courtyard. No lamps are burning." />
<figcaption>The start of the first night</figcaption>
</figure>
<figure>
<img src="/lampwarden/dawn.webp" width="1200" height="750" loading="lazy" alt="The courtyard is bright. All five lamp markers are on." />
<figcaption>The first dawn</figcaption>
</figure>

A test program played the game to make these images. We saved the frames at 2048 by 1280 pixels, then made them smaller.

</div>
</section>

<section class="row major-first">
<div class="intro">

## Write the game in components

The fire has one component. It fills the lantern when the warden is near, and it makes the light flicker.

Movement and game rules run in `onFixedUpdate`, 60 times for each second of game time. Visual changes run in `onUpdate`, one time for each frame. `phi.toml` connects the controls to keys and a gamepad.

</div>

::: code-group

<<< ../examples/lampwarden/scripts/Hearth.ts [Hearth.ts]

<<< ../examples/lampwarden/phi.toml [phi.toml]

:::

</section>

<section class="row">
<div class="intro">

## Keep each game in one folder

You can read all the project files as text and compare their changes in Git. Your game does not need its own Rust code.

</div>

<dl class="files">
<div><dt>phi.toml</dt><dd>The window size, start scene and input controls</dd></div>
<div><dt>scenes/main.scene.json</dt><dd>The camera, lights, objects and materials</dd></div>
<div><dt>scripts/Hearth.ts</dt><dd>The component for the fire</dd></div>
<div><dt>scripts/index.ts</dt><dd>The list of components that the scene can use</dd></div>
</dl>
</section>

<section class="row state">
<div>

## What you can use now

- 2D shapes and 3D primitives
- Metallic and rough materials
- One sun and up to 16 point lights
- Bloom, exposure and colour controls
- Keyboard and mouse controls
- Image capture without a window

</div>

<div class="planned">

## What is not built yet

- Textures and model files
- Shadows and anti-aliasing
- Physics
- Text on the screen
- A visual editor
- Browser builds

</div>
</section>

<section class="row run">
<div class="intro">

## Run Lampwarden

Do not browse the web while a game window is open. Close programs that you do not trust before you open the window, and keep them closed. The [status page](./status) gives the reason.

Install Rust and Bun first. The [guide](./guide) lists the packages that Ubuntu and Debian need.

Move with WASD or the arrow keys. Hold Shift to sprint, and hold Space near a lamp to light it. You cannot play the game in a browser yet.

</div>

```bash
git clone https://github.com/alexanderwanyoike/phi-engine.git
cd phi-engine
cargo run -p phi_cli -- run examples/lampwarden
```

</section>

</main>
