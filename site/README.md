# Phi Engine website

This website uses VitePress. TypeDoc makes the SDK reference from `../sdk`. Code samples come from `../examples/still_life`.

## Commands

Run these commands in `site/`:

```bash
yarn install
yarn dev
yarn format:check && yarn typecheck && yarn lint && yarn build
```

Restart `yarn preview` after each build. It lists the files only when it starts.

## Update the home page image

1. In a temporary copy of the repository, set the window in `examples/still_life/phi.toml` to 2048 by 1280 pixels.
2. Save a frame: `cargo run -p phi_cli -- run examples/still_life --screenshot frame.png --frames 2`
3. Change the size to 1536 by 960 pixels, then crop the height to 949 pixels from the centre. The result has the golden ratio.
4. Save it as `public/still-life.webp` with a quality of 90.
