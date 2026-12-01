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

[Build your first scene](./guide){.action-primary}
[See what works](./status){.action-secondary}

</div>
</div>

<figure>
<img src="/still-life.webp" width="1536" height="949" fetchpriority="high" alt="A clay sphere on a tall plinth, with a brass pyramid and a sage cylinder on a low plinth. A small dark sphere and a sand-coloured block are on the floor." />
<figcaption>Phi rendered this scene from <code>examples/still_life</code>. The frame was 2048 pixels wide before we made it smaller.</figcaption>
</figure>
</section>

<section class="row major-first">
<div class="intro">

## Add behaviour with a component

The pyramid has one component. It reads the `turn` axis. For each second of game time, it updates the rotation of the pyramid 60 times.

`phi.toml` connects the axis to keys and a gamepad stick. Run the scene, then press A or D to turn the pyramid.

</div>

::: code-group

<<< ../examples/still_life/scripts/Turntable.ts [Turntable.ts]

<<< ../examples/still_life/phi.toml [phi.toml]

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
<div><dt>scripts/Turntable.ts</dt><dd>The component that turns the pyramid</dd></div>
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

## Run the still life

Do not browse the web while a game window is open. Close programs that you do not trust before you open the window, and keep them closed. The [status page](./status) gives the reason.

Install Rust and Bun first. The [guide](./guide) lists the packages that Ubuntu and Debian need.

</div>

```bash
git clone https://github.com/alexanderwanyoike/phi-engine.git
cd phi-engine
cargo run -p phi_cli -- run examples/still_life
```

</section>

</main>
