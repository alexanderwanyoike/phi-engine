import vesper from '@shikijs/themes/vesper';
import { defineConfig } from 'vitepress';
import referenceSidebar from '../reference/typedoc-sidebar.json';

const repository = 'https://github.com/alexanderwanyoike/phi-engine';
const sdkSidebar = [
  { text: 'SDK overview', link: '/sdk' },
  { text: 'Reference', items: referenceSidebar },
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
    // The contrast of Vesper comments is only 2.6 to 1. This is the plaster colour in tokens.css.
    theme: { ...vesper, colorReplacements: { '#8b8b8b94': '#aca79d' } },
  },
  themeConfig: {
    siteTitle: 'Phi Engine',
    nav: [
      { text: 'Guide', link: '/guide' },
      { text: 'SDK', link: '/sdk', activeMatch: '^/(sdk|reference/)' },
      { text: 'Status', link: '/status' },
      { text: 'GitHub', link: repository },
    ],
    sidebar: { '/reference/': sdkSidebar, '/sdk': sdkSidebar },
    outline: { level: [2, 3] },
    search: { provider: 'local' },
  },
});
