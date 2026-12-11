import super::hooks::{Vertex, Surface, SurfaceInput, LightInput, LightOutput, default_vertex, default_surface, default_light};

fn hook_vertex(v: Vertex) -> Vertex {
    return default_vertex(v);
}

fn hook_surface(s: SurfaceInput) -> Surface {
    return default_surface(s);
}

fn hook_light(l: LightInput) -> LightOutput {
    return default_light(l);
}
