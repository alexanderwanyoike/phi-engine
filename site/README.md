# Phi Engine website

This website uses VitePress. TypeDoc makes the SDK reference from `../sdk`. Code samples come from `../examples/lampwarden`.

## Commands

First run `yarn install` at the repository root. The type check and TypeDoc read the Lampwarden scripts, which import the `phi-engine` package from the root `node_modules`.

Then run these commands in `site/`:

```bash
yarn install
yarn dev
yarn format:check && yarn typecheck && yarn lint && yarn build
```

Restart `yarn preview` after each build. It lists the files only when it starts.

## Play Lampwarden on the site

The home page opens the web build of Lampwarden in a frame after Play. Git does not keep this build. To make it in `public/play/lampwarden/`, install the tools in [Build a web game](./web.md), and then run this command:

```bash
yarn build:game
```

The browser test starts Lampwarden on the built site. It starts its own preview server. Run it after `yarn build:game` and `yarn build`:

```bash
yarn playwright install chromium
yarn test
```

## Update the game images

The images in `public/lampwarden/` must come from a real game. Do not change the scene or the images.

1. In a temporary copy of the repository, set the window in `examples/lampwarden/phi.toml` to 2048 by 1280 pixels.
2. Run `phi run examples/lampwarden --mcp`. This does not open a window or a port.
3. Play with `playtest_inject_input` and `playtest_step_frames`. Save the frames with `render_capture_viewport`.
4. Change `chase` and `three` to 1600 by 1000 pixels. Change `start` and `dawn` to 1200 by 750 pixels. Do not crop them.
5. Save them as WebP files with a quality of 90.
