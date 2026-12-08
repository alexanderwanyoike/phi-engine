struct LineVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(@location(0) position: vec4<f32>, @location(1) color: vec4<f32>) -> LineVertex {
    return LineVertex(position, color);
}

@fragment
fn fs_main(vertex: LineVertex) -> @location(0) vec4<f32> {
    return vertex.color;
}
