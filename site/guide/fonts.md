---
title: Use your own fonts
---

# Use your own fonts

A game can show its text in its own font files, with an outline, and with a glow in a bloom layer. This page uses two games:

- Neon Survivors (2D) shows its HUD in Exo 2. The score has an outline, and a level up shows a glowing callout.
- Lampwarden (3D) shows its title in Bangers, with an outline, in a bloom layer above the 3D scene. Its HUD shows the night in Bangers.

The code on this page is the code of the games in `examples/neon_survivors` and `examples/lampwarden`. CI runs these games and checks their fonts, so the code is always correct for this version of Phi.

![The Lampwarden title in Bangers, with an outline and a glow](/guide/fonts-lampwarden-title.webp)

## Add the font files

Put each font file in the project, for example in a `fonts/` folder, and list it in the `[ui]` table of `phi.toml`. This is the table of Neon Survivors:

```toml
[ui]
fonts = ["fonts/Exo2-Regular.ttf", "fonts/Exo2-Bold.ttf"]
```

- Each file is a `.ttf` or `.otf` file with one face. A collection (`.ttc` or `.otc`) stops the game with an error.
- Each face of a family is its own file, such as `Exo2-Regular.ttf` and `Exo2-Bold.ttf`. Two files with the same family, weight, style and width stop the game with an error.
- A variable font file is one face, and Phi uses its default instance. To use other weights, make a static file for each weight. Neon Survivors made its two Exo 2 files from the variable file with the [fontTools](https://fonttools.readthedocs.io/) instancer:

```bash
fonttools varLib.instancer Exo2-Variable.ttf wght=700 --update-name-table -o fonts/Exo2-Bold.ttf
```

- Phi reads `phi.toml` and the font files when the game starts. Restart the game after you add a font. A missing file stops the game, and the error gives its path.
- Phi never uses the fonts of the computer, so the text is the same on each system and in the browser.

If the selected face does not have a letter, the letter comes from Hanken Grotesk first. Then it comes from the face that is nearest in weight, width and style, and for equal faces from the first in the order of `phi.toml`. So a letter that the font does not have still shows if Hanken Grotesk or another project font has it.

Run `phi types` after you change the list. `phi-names.d.ts` then has the paths of your fonts, and TypeScript knows them as the type `FontPath`. A misspelt path is a TypeScript error.

## Select a font

The `font` option of a `Text` selects a font file of `[ui] fonts`. `null` selects the engine font, Hanken Grotesk. `Theme.font` is the default font of new texts, button labels and controls.

Neon Survivors keeps the paths of its fonts in one file:

<<< ../../examples/neon_survivors/scripts/hudFonts.ts

It sets `Theme.font` one time, in `scripts/index.ts`, before Phi starts the components:

<<< ../../examples/neon_survivors/scripts/index.ts

Lampwarden uses the engine font for its menus and Bangers only for the title and the night. It keeps the path in one file, so the title and the HUD use the same path:

<<< ../../examples/lampwarden/scripts/displayFont.ts

## Set the size

The `size` of a `Text` is a token (`body`, `heading` or `title`) or a letter height in UI units from 18 to 160, such as `64` for a title screen. The letter height is the height of a capital letter, so a size gives capitals of the same height in each font. All sizes grow with the text size that the player selects in the settings.

A size outside 18 to 160 gives a `RangeError` at the script line. There are no smaller sizes, so all text is easy to read.

## Add an outline

The `outline` of a `Text` is a line around each letter, with a `width` in UI units (above 0 and up to 16) and a `color`. The outline does not change the layout, and it grows with the letters. Use an outline to keep text clear over a busy scene.

The score of Neon Survivors is white with a thin magenta outline:

<<< ../../examples/neon_survivors/scripts/PlayerHud.ts#score

A wide outline on small letters covers the letters. Make the outline about one tenth of the size or less, and look at the game at the smallest window size.

The contrast report of the interface (`contrast_report()` in Rust tests) checks a text with an outline against its outline colour, because the outline is next to each letter.

## Make text glow

A layer with `bloom: true` draws into the scene before the bloom of the scene, so its bright pixels glow. The `emissive` of a `Text` in such a layer multiplies its colour. A value above 1 makes the text glow more.

This is the level-up callout of Neon Survivors:

<<< ../../examples/neon_survivors/scripts/LevelUpCallout.ts

This is the title of Lampwarden. The title has its own bloom layer, and the menu is in a layer without bloom:

<<< ../../examples/lampwarden/scripts/TitleMenu.ts

- The scene must have bloom. In Lampwarden, the `post_process` of `scenes/title.scn` has `bloom_enabled` and a `bloom_threshold` of 1. Only a colour above the threshold glows, so the title uses an `emissive` of 1.4. A larger value also makes the outline glow, and then the dark edge of the letters does not show.
- A bloom layer draws under all layers without bloom. A panel of a layer without bloom covers the glowing text, so put glowing text in its own layer.
- The tone map and the colour grade of the scene also change the colours of a bloom layer. FXAA makes the edges of its text a little softer.
- `emissive` has no effect in a layer without bloom. It is 1 by default.
- The Basic render level has no bloom. It draws a bloom layer as a normal layer and ignores `emissive`, so the text has its own colour.

![The Neon Survivors HUD in Exo 2 with the glowing level-up callout](/guide/fonts-neon-survivors.webp)

## Include the licence

A font file has a licence. Use only a font whose licence lets you put it in your game, such as the SIL Open Font License (OFL). Exo 2 and Bangers use the OFL.

Put the licence file next to the font, with the name `<family>-OFL.txt` or `<family>-LICENSE.txt`. The family is the file name up to the first `-`, so `fonts/Exo2-OFL.txt` is the licence of `fonts/Exo2-Regular.ttf` and `fonts/Exo2-Bold.ttf`. `phi build --web` copies the licence file with the fonts. See [Publish to the web](/web).

The OFL lets you change a font, as Neon Survivors did with the instancer. A changed font keeps the OFL. If the licence has a Reserved Font Name, a changed font must not use that name.

## Do it in your project

1. Put the font files and their licence files in `fonts/`, and list the fonts in the `[ui]` table of `phi.toml`.
2. Run `phi types`.
3. Set `Theme.font` in `scripts/index.ts`, or give a `font` to each `Text` that needs it.
4. Give the text a `size`, an `outline` and, in a bloom layer, an `emissive`.
5. Run the game, or save an image of it on each render level:

```bash
phi run . --screenshot full.png --frames 60 --render-level full
phi run . --screenshot basic.png --frames 60 --render-level basic
```
