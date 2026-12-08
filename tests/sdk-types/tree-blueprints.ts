import { Component, type SceneAccessor } from 'phi-engine/scene';

class Speed extends Component {
  speed = 0;
}
declare const scene: SceneAccessor;

scene.spawn({ children: [{ components: [{ type: Speed, props: { speed: 2 } }] }] });

scene.spawn({
  children: [
    {
      children: [
        {
          components: [
            {
              type: Speed,
              // @ts-expect-error The props must belong to Speed.
              props: { speel: 2 },
            },
          ],
        },
      ],
    },
  ],
});
