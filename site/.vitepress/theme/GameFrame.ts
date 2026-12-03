import { withBase } from 'vitepress';
import { defineComponent, h, nextTick, ref } from 'vue';

/**
 * Shows its content and a Play button. Play replaces them with a frame that opens the web build
 * of a game. The page thus downloads no game file before Play, and the game keeps its strict
 * content security policy, its keys and its styles apart from the site.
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
    const playing = ref(false);
    const frame = ref<HTMLIFrameElement | null>(null);

    const play = async () => {
      playing.value = true;
      await nextTick();
      // The Play button is gone, so the focus goes into the game and not to the page.
      frame.value?.focus();
    };

    return () =>
      playing.value
        ? h('iframe', {
            ref: frame,
            class: 'game-frame',
            // The player selected Play here, so ?play tells the loader not to ask again.
            src: withBase(`${props.src}?play`),
            title: props.title,
            allow: 'gamepad',
          })
        : h('div', { class: 'game-poster' }, [
            slots.default?.(),
            h(
              'button',
              { type: 'button', class: 'action-primary', onClick: play },
              `Play ${props.title}`,
            ),
          ]);
  },
});
