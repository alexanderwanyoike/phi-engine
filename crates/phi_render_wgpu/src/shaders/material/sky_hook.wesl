import super::super::sky::{SkyInput, default_sky};

fn hook_sky(input: SkyInput) -> vec3<f32> {
    return default_sky(input);
}
