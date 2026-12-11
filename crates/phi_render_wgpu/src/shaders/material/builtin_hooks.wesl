import super::hooks::{Vertex, Surface, SurfaceInput, default_vertex, default_surface};

fn hook_vertex(v: Vertex) -> Vertex {
    return default_vertex(v);
}

fn hook_surface(s: SurfaceInput) -> Surface {
    return default_surface(s);
}
