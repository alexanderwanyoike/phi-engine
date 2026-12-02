import type { Theme } from 'vitepress';
import DefaultTheme from 'vitepress/theme-without-fonts';
import '@fontsource-variable/hanken-grotesk/index.css';
import '@fontsource/ibm-plex-mono/400.css';
import './tokens.css';
import './base.css';
import './home.css';

export default { extends: DefaultTheme } satisfies Theme;
