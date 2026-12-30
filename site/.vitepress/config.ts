import vesper from '@shikijs/themes/vesper';
import { defineConfig } from 'vitepress';
import referenceSidebar from '../reference/typedoc-sidebar.json';

const repository = 'https://github.com/alexanderwanyoike/phi-engine';
const sdkSidebar = [
  { text: 'SDK overview', link: '/sdk' },
  { text: 'Reference', items: referenceSidebar },
];
const guideSidebar = [
  { text: 'Run and change a game', link: '/guide' },
  { text: 'Let TypeScript check your names', link: '/guide/typed-names' },
  { text: 'Show a HUD', link: '/guide/hud' },
  { text: 'Use your own fonts', link: '/guide/fonts' },
  { text: 'Add a pause menu', link: '/guide/pause-menu' },
  { text: 'Make a menu scene', link: '/guide/menu-scene' },
  { text: 'Add music and sound effects', link: '/guide/audio' },
  { text: 'Save the progress of the player', link: '/guide/saves' },
  { text: 'Keep the settings of the player', link: '/guide/settings' },
  { text: 'Make the gamepad vibrate', link: '/guide/vibration' },
  { text: 'Add 2D physics', link: '/guide/2d-physics' },
  { text: 'Add ragdolls and joints', link: '/guide/ragdolls' },
  { text: 'Add cloth', link: '/guide/cloth' },
  { text: 'Animate a 3D character', link: '/guide/animated-characters' },
  { text: 'Add particle effects', link: '/guide/particles' },
  { text: 'Add skies and materials', link: '/guide/skies-and-materials' },
  { text: 'Time events to animation frames', link: '/guide/animation-markers' },
];

export default defineConfig({
  title: 'Phi Engine',
  description:
    'Phi is an engine for 2D and 3D games. The engine is in Rust. You write your game in TypeScript.',
  base: '/phi-engine/',
  cleanUrls: true,
  // Dark only, because a dark surround shows the tones of rendered frames correctly.
  appearance: 'force-dark',
  srcExclude: ['README.md'],
  head: [
    ['meta', { name: 'theme-color', content: '#1a1a19' }],
    // Phi has no logo. An empty icon prevents a failed favicon request.
    ['link', { rel: 'icon', href: 'data:,' }],
  ],
  markdown: {
    // The contrast of Vesper comments is only 2.6 to 1.
    theme: { ...vesper, colorReplacements: { '#8b8b8b94': 'var(--phi-plaster)' } },
  },
  themeConfig: {
    siteTitle: 'Phi Engine',
    nav: [
      { text: 'Guide', link: '/guide', activeMatch: '^/guide(/|$)' },
      { text: 'Web', link: '/web' },
      { text: 'SDK', link: '/sdk', activeMatch: '^/(sdk|reference/)' },
      { text: 'Status', link: '/status' },
      { text: 'GitHub', link: repository },
    ],
    sidebar: { '/guide': guideSidebar, '/reference/': sdkSidebar, '/sdk': sdkSidebar },
    outline: { level: [2, 3] },
    search: { provider: 'local' },
  },
});
