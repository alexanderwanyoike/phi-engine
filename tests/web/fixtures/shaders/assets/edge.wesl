import phi::screen::{ScreenInput, depth_at, has_depth};

struct Params { blue: f32 }
@group(3) @binding(10) var<uniform> params: Params;

fn screen(s: ScreenInput) -> vec4<f32> {
    if has_depth() && depth_at(s.pixel) > 20. {
        return vec4<f32>(0.,0.,params.blue,1.);
    }
    return s.color;
}
