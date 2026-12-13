import game::material::screen;
import phi::screen::{ScreenInput, frame, color_at, image_size};

@vertex
fn vs_fullscreen(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let pos = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(pos * 2. - 1., 0., 1.);
}

@fragment
fn fs_screen(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = pos.xy;
    return screen(ScreenInput(pixel / image_size(), pixel, image_size(), color_at(pixel), frame.time));
}
