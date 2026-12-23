import { withBase } from 'vitepress';
import { defineComponent, h, nextTick, ref } from 'vue';

/**
 * Shows its content and the controls to open the web build of a game. Play starts the game at
 * once. Controls and settings opens its start panel. The page downloads no game file before
 * either choice, and the game keeps its strict content security policy, its keys and its
 * styles apart from the site.
 */
export default defineComponent({
  name: 'GameFrame',
  props: {
    /** The site path of the folder that `phi build --web` made. */
    src: { type: String, required: true },
    /** The name of the game, which is also the accessible name of the frame. */
    title: { type: String, required: true },
  },
  setup(props, { slots }) {
    const launchMode = ref<'play' | 'settings' | null>(null);
    const frame = ref<HTMLIFrameElement | null>(null);

    const launch = async (mode: 'play' | 'settings') => {
      launchMode.value = mode;
      await nextTick();
      // The controls are gone, so the focus goes to the game frame.
      frame.value?.focus();
    };

    return () =>
      launchMode.value !== null
        ? h('iframe', {
            ref: frame,
            class: 'game-frame',
            // ?play skips the start panel and its renderer settings.
            src: withBase(launchMode.value === 'play' ? `${props.src}?play` : props.src),
            title: props.title,
            allow: 'gamepad; fullscreen',
          })
        : h('div', { class: 'game-poster' }, [
            slots.default?.(),
            h('div', { class: 'game-actions' }, [
              h(
                'button',
                { type: 'button', class: 'action-primary', onClick: () => launch('play') },
                `Play ${props.title}`,
              ),
              h(
                'button',
                { type: 'button', class: 'action-secondary', onClick: () => launch('settings') },
                'Controls and settings',
              ),
            ]),
          ]);
  },
});
