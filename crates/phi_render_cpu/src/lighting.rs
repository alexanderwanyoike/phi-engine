use std::f32::consts::FRAC_1_PI;

use glam::Vec3;
#[cfg(test)]
use phi_render::LightList;
use phi_render::{FrameDesc, SpotCone, MAX_FRAME_LIGHTS, MAX_MESH_LIGHTS};
use phi_scene::Material3D;

#[derive(Clone, Copy)]
struct ResolvedLight {
    position: Vec3,
    radiance: Vec3,
    range_sq: f32,
    inv_range_sq: f32,
    spot: Option<(Vec3, SpotCone)>,
}

impl Default for ResolvedLight {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            radiance: Vec3::ZERO,
            range_sq: 0.0,
            inv_range_sq: 0.0,
            spot: None,
        }
    }
}

#[derive(Clone, Copy)]
struct CullSpot {
    direction: Vec3,
    cos_outer: f32,
    sin_outer: f32,
}

#[derive(Clone, Copy)]
struct PreparedLightEntry {
    min: Vec3,
    max: Vec3,
    resolved: ResolvedLight,
    cull_spot: Option<CullSpot>,
}

/// Active local lights precomputed once per frame for AABB + spot-cone culling and shading.
#[derive(Default)]
pub(crate) struct PreparedLocalLights {
    entries: Vec<PreparedLightEntry>,
}

impl PreparedLocalLights {
    pub fn prepare(&mut self, frame: &FrameDesc) {
        self.entries.clear();
        for light in frame.local_lights().take(MAX_FRAME_LIGHTS) {
            if light.intensity == 0.0 {
                continue;
            }
            let range = light.range.abs();
            let range_sq = range * range;
            let valid = range_sq > 0.0;
            if !valid {
                continue;
            }
            let extent = Vec3::splat(range);
            let cull_spot = light.spot.and_then(|(direction, cone)| {
                let direction = direction.normalize_or_zero();
                if direction == Vec3::ZERO {
                    None
                } else {
                    Some(CullSpot {
                        direction,
                        cos_outer: cone.cos_outer,
                        sin_outer: (1.0 - cone.cos_outer * cone.cos_outer).max(0.0).sqrt(),
                    })
                }
            });
            self.entries.push(PreparedLightEntry {
                min: light.position - extent,
                max: light.position + extent,
                resolved: ResolvedLight {
                    position: light.position,
                    radiance: Vec3::from(light.color.to_rgb_array()) * light.intensity,
                    range_sq,
                    inv_range_sq: range_sq.recip(),
                    spot: light.spot.map(|(axis, cone)| (-axis, cone)),
                },
                cull_spot,
            });
        }
    }

    fn collect_for_box(&self, min: Vec3, max: Vec3) -> ([ResolvedLight; MAX_MESH_LIGHTS], usize) {
        let mut lights = [ResolvedLight::default(); MAX_MESH_LIGHTS];
        let mut count = 0usize;
        if self.entries.is_empty() {
            return (lights, 0);
        }
        let mut box_sphere: Option<(Vec3, f32)> = None;
        for entry in &self.entries {
            if max.x < entry.min.x
                || min.x > entry.max.x
                || max.y < entry.min.y
                || min.y > entry.max.y
                || max.z < entry.min.z
                || min.z > entry.max.z
            {
                continue;
            }
            let nearest = entry.resolved.position.clamp(min, max);
            let in_range =
                nearest.distance_squared(entry.resolved.position) < entry.resolved.range_sq;
            if !in_range {
                continue;
            }
            if let Some(spot) = entry.cull_spot {
                let (box_centre, radius) = *box_sphere
                    .get_or_insert_with(|| ((min + max) * 0.5, ((max - min) * 0.5).length()));
                let centre = box_centre - entry.resolved.position;
                let axial = centre.dot(spot.direction);
                let in_front = axial >= -radius;
                if !in_front {
                    continue;
                }
                let radial = (centre - axial * spot.direction).length();
                let in_cone = radial * spot.cos_outer - axial * spot.sin_outer <= radius;
                if !in_cone {
                    continue;
                }
            }
            lights[count] = entry.resolved;
            count += 1;
            if count == MAX_MESH_LIGHTS {
                break;
            }
        }
        (lights, count)
    }
}

/// Frame-constant lighting values shared across all meshes in one 3D pass.
#[derive(Clone, Copy)]
pub(crate) struct FrameLighting {
    sun_direction: Vec3,
    sun_radiance: Vec3,
    sky: Vec3,
    ground: Vec3,
    fog: Vec3,
    fog_density: f32,
    fog_alpha: f32,
    camera_position: Vec3,
}

impl FrameLighting {
    pub fn new(frame: &FrameDesc) -> Self {
        Self {
            sun_direction: -frame.sun.direction.normalize_or_zero(),
            sun_radiance: Vec3::from(frame.sun.color.to_rgb_array()) * frame.sun.intensity,
            sky: Vec3::from(frame.environment.sky_ambient.to_rgb_array()),
            ground: Vec3::from(frame.environment.ground_ambient.to_rgb_array()),
            fog: Vec3::from(frame.environment.fog_color.to_rgb_array()),
            fog_density: frame.environment.fog_density,
            fog_alpha: frame.environment.fog_color.a,
            camera_position: frame.camera_3d.position,
        }
    }
}

/// The Basic level uses Lambert diffuse light, hemisphere ambient light and emissive materials.
/// The point-light range and attenuation match the engine's PBR shader.
pub(crate) struct Lighting {
    lights: [ResolvedLight; MAX_MESH_LIGHTS],
    light_count: usize,
    pub(crate) double_sided: bool,
    albedo: Vec3,
    emissive: Vec3,
    frame: FrameLighting,
}

impl Lighting {
    #[cfg(test)]
    pub fn new(frame: &FrameDesc, light_list: &LightList, material: &Material3D) -> Self {
        let mut lights = [ResolvedLight::default(); MAX_MESH_LIGHTS];
        let mut light_count = 0usize;
        for &index in light_list.indices() {
            let light = frame
                .local_light(usize::from(index))
                .expect("the light list index refers to a frame light");
            let range_sq = light.range * light.range;
            let valid = range_sq > 0.0;
            if !valid {
                continue;
            }
            lights[light_count] = ResolvedLight {
                position: light.position,
                radiance: Vec3::from(light.color.to_rgb_array()) * light.intensity,
                range_sq,
                inv_range_sq: range_sq.recip(),
                spot: light.spot.map(|(axis, cone)| (-axis, cone)),
            };
            light_count += 1;
        }
        Self {
            lights,
            light_count,
            double_sided: material.double_sided,
            albedo: Vec3::from(material.albedo.to_rgb_array()),
            emissive: Vec3::from(material.emissive.to_rgb_array()) * material.emissive_strength,
            frame: FrameLighting::new(frame),
        }
    }

    pub fn for_box(
        frame: FrameLighting,
        prepared: &PreparedLocalLights,
        world_box: Option<(Vec3, Vec3)>,
        material: &Material3D,
    ) -> Self {
        let (lights, light_count) = world_box
            .map(|(min, max)| prepared.collect_for_box(min, max))
            .unwrap_or_else(|| ([ResolvedLight::default(); MAX_MESH_LIGHTS], 0));
        Self {
            lights,
            light_count,
            double_sided: material.double_sided,
            albedo: Vec3::from(material.albedo.to_rgb_array()),
            emissive: Vec3::from(material.emissive.to_rgb_array()) * material.emissive_strength,
            frame,
        }
    }

    #[inline]
    pub fn shade(&self, position: Vec3, normal: Vec3) -> Vec3 {
        let normal = normal.normalize_or_zero();
        let mut direct = self.frame.sun_radiance * normal.dot(self.frame.sun_direction).max(0.0);
        for light in &self.lights[..self.light_count] {
            let to = light.position - position;
            let dist_squared = to.length_squared();
            if dist_squared >= light.range_sq {
                continue;
            }
            let inv_distance = dist_squared.sqrt().max(0.001).recip();
            let direction = to * inv_distance;
            let ndotl = normal.dot(direction);
            if ndotl <= 0.0 {
                continue;
            }
            let falloff = (1.0 - dist_squared * light.inv_range_sq).clamp(0.0, 1.0);
            let attenuation = falloff * falloff / (1.0 + dist_squared * 0.12);
            let spot_attenuation = light.spot.map_or(1.0, |(neg_axis, cone)| {
                cone.attenuation(neg_axis.dot(direction))
            });
            direct += light.radiance * (attenuation * spot_attenuation * ndotl);
        }

        let hemi = self
            .frame
            .ground
            .lerp(self.frame.sky, (normal.y * 0.5 + 0.5).clamp(0.0, 1.0));
        let color = self.albedo * (hemi + direct * FRAC_1_PI) + self.emissive;
        if self.frame.fog_density > 0.0 && self.frame.fog_alpha > 0.0 {
            let distance = self.frame.camera_position.distance(position);
            // Bevy's DistanceFog uses alpha to set the fog strength at long distances.
            let fog = 1.0 - (-distance * self.frame.fog_density).exp();
            color
                .lerp(self.frame.fog, (fog * self.frame.fog_alpha).clamp(0.0, 1.0))
                .max(Vec3::ZERO)
        } else {
            color.max(Vec3::ZERO)
        }
    }
}
