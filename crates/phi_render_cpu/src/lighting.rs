use std::f32::consts::FRAC_1_PI;

use glam::Vec3;
use phi_render::{FrameDesc, LightList};
use phi_scene::Material3D;

/// The Basic level uses Lambert diffuse light, hemisphere ambient light and emissive materials.
/// The point-light range and attenuation match the engine's PBR shader.
pub(crate) struct Lighting<'a> {
    frame: &'a FrameDesc,
    lights: &'a LightList,
    pub(crate) double_sided: bool,
    unlit: bool,
    albedo: Vec3,
    emissive: Vec3,
    sun_direction: Vec3,
    sun_radiance: Vec3,
    sky: Vec3,
    ground: Vec3,
    fog: Vec3,
}

impl<'a> Lighting<'a> {
    pub fn new(frame: &'a FrameDesc, lights: &'a LightList, material: &Material3D) -> Self {
        Self {
            frame,
            lights,
            double_sided: material.double_sided,
            unlit: material.unlit,
            albedo: Vec3::from(material.albedo.to_rgb_array()),
            emissive: Vec3::from(material.emissive.to_rgb_array()) * material.emissive_strength,
            sun_direction: -frame.sun.direction.normalize_or_zero(),
            sun_radiance: Vec3::from(frame.sun.color.to_rgb_array()) * frame.sun.intensity,
            sky: Vec3::from(frame.environment.sky_ambient.to_rgb_array()),
            ground: Vec3::from(frame.environment.ground_ambient.to_rgb_array()),
            fog: Vec3::from(frame.environment.fog_color.to_rgb_array()),
        }
    }

    pub fn shade(&self, position: Vec3, normal: Vec3) -> Vec3 {
        if self.unlit {
            return self.fogged(self.albedo + self.emissive, position);
        }
        let normal = normal.normalize_or_zero();
        let mut direct = self.sun_radiance * normal.dot(self.sun_direction).max(0.0);
        for &index in self.lights.indices() {
            let light = self
                .frame
                .local_light(usize::from(index))
                .expect("the light list index refers to a frame light");
            let to = light.position - position;
            let dist_squared = to.length_squared();
            let range = light.range;
            if dist_squared >= range * range {
                continue;
            }
            let distance = dist_squared.sqrt();
            let direction = to / distance.max(0.001);
            let falloff = (1.0 - dist_squared / (range * range)).clamp(0.0, 1.0);
            let attenuation = falloff * falloff / (1.0 + dist_squared * 0.12);
            let spot_attenuation = light
                .spot
                .map_or(1.0, |(axis, cone)| cone.attenuation((-axis).dot(direction)));
            let radiance = Vec3::from(light.color.to_rgb_array())
                * light.intensity
                * attenuation
                * spot_attenuation;
            direct += radiance * normal.dot(direction).max(0.0);
        }

        let hemi = self
            .ground
            .lerp(self.sky, (normal.y * 0.5 + 0.5).clamp(0.0, 1.0));
        let color = self.albedo * (hemi + direct * FRAC_1_PI) + self.emissive;
        self.fogged(color, position)
    }

    fn fogged(&self, color: Vec3, position: Vec3) -> Vec3 {
        color
            .lerp(self.fog, fog_amount(self.frame, position))
            .max(Vec3::ZERO)
    }
}

/// The amount of fog at a world position, from 0 to 1, as `fog_amount` in `view.wesl`.
pub(crate) fn fog_amount(frame: &FrameDesc, position: Vec3) -> f32 {
    let environment = &frame.environment;
    let distance = frame.camera_3d.position.distance(position);
    // Bevy's DistanceFog uses alpha to set the fog strength at long distances.
    let fog = 1.0 - (-distance * environment.fog_density).exp();
    (fog * environment.fog_color.a).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use phi_core::{Color, World};
    use phi_scene::{Camera3D, DirectionalLight, Environment};

    use super::*;

    #[test]
    fn an_unlit_material_gives_its_base_and_emissive_colours_with_fog() {
        let mut world = World::new();
        world.insert_resource(Camera3D {
            position: Vec3::new(0.0, 0.0, 4.0),
            target: Vec3::ZERO,
            ..Default::default()
        });
        world.insert_resource(DirectionalLight {
            direction: Vec3::NEG_Z,
            intensity: 3.0,
            ..Default::default()
        });
        world.insert_resource(Environment {
            sky_ambient: Color::rgb(0.5, 0.5, 0.5),
            ground_ambient: Color::rgb(0.3, 0.3, 0.3),
            fog_color: Color::rgb(1.0, 0.0, 1.0),
            fog_density: 0.1,
            ..Default::default()
        });
        let frame = FrameDesc::extract(&world);
        let material = Material3D {
            albedo: Color::rgb(0.2, 0.4, 0.1),
            emissive: Color::rgb(0.1, 0.0, 0.0),
            emissive_strength: 2.0,
            unlit: true,
            ..Default::default()
        };
        let lights = LightList::default();
        let shaded = Lighting::new(&frame, &lights, &material).shade(Vec3::ZERO, Vec3::Z);
        let expected =
            Vec3::new(0.4, 0.4, 0.1).lerp(Vec3::new(1.0, 0.0, 1.0), fog_amount(&frame, Vec3::ZERO));
        assert!(
            shaded.abs_diff_eq(expected, 1e-5),
            "{shaded} is not {expected}"
        );
    }
}
