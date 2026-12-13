use phi_core::{Entity, Mat4, Name, Time, Vec3, World};
use phi_scene::{GlobalTransform3D, SkinnedMesh3D};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Default)]
struct Fabric {
    panels: HashMap<Entity, Panel>,
    offsets: HashMap<Entity, Vec3>,
}

#[derive(Default)]
struct Panel {
    pos: Vec<Vec3>,
    old: Vec<Vec3>,
    previous: Vec<Vec3>,
    remainder: f32,
}

pub(crate) fn displace(world: &World, joint: Entity, mut matrix: Mat4) -> Mat4 {
    if let Some(delta) = world
        .get_resource::<Fabric>()
        .and_then(|state| state.offsets.get(&joint))
    {
        matrix.w_axis += delta.extend(0.0);
    }
    matrix
}

pub(crate) fn simulate(world: &mut World) {
    let Some(time) = world.get_resource::<Time>() else {
        return;
    };
    if time.paused.is_some() {
        return;
    }
    let (dt, clock) = (time.delta, time.elapsed as f32);
    let mut state = world.remove_resource::<Fabric>().unwrap_or_default();
    state.offsets.clear();
    let mut live = HashSet::new();
    for (_, skin) in world.query::<SkinnedMesh3D>() {
        let mut sheets = BTreeMap::<&str, BTreeMap<usize, (Entity, Vec3)>>::new();
        for &joint in &skin.joints {
            let Some(name) = world.get_component::<Name>(joint) else {
                continue;
            };
            let Some((id, index)) = name
                .0
                .strip_prefix("Fabric_")
                .and_then(|n| n.split_once('_'))
            else {
                continue;
            };
            let Ok(i) = index.parse() else { continue };
            let Some(t) = world.get_component::<GlobalTransform3D>(joint) else {
                continue;
            };
            sheets
                .entry(id)
                .or_default()
                .insert(i, (joint, t.0.translation.into()));
        }
        for (index, grid) in sheets.values().enumerate() {
            if grid.len() <= PIN
                || !grid.len().is_multiple_of(3)
                || !grid.keys().copied().eq(0..grid.len())
            {
                continue;
            }
            let key = grid[&0].0;
            if !live.insert(key) {
                continue;
            }
            let panel = state.panels.entry(key).or_default();
            let rest: Vec<_> = grid.values().map(|p| p.1).collect();
            panel.step(&rest, dt, clock + index as f32 * 0.31);
            for ((joint, p), q) in grid.values().zip(&panel.pos).skip(PIN) {
                state.offsets.insert(*joint, *q - *p);
            }
        }
    }
    state.panels.retain(|key, _| live.contains(key));
    world.insert_resource(state);
}

const STEP: f32 = 1.0 / 120.0;
const PIN: usize = 9;

impl Panel {
    fn step(&mut self, target: &[Vec3], dt: f32, clock: f32) {
        if self.pos.len() != target.len() || self.previous[0].distance(target[0]) > 1.5 || dt > 0.12
        {
            self.pos = target.to_vec();
            self.old = self.pos.clone();
            self.previous = self.pos.clone();
            self.remainder = 0.0;
            return;
        }
        self.remainder += dt;
        let steps = (self.remainder / STEP) as usize;
        if steps == 0 {
            return;
        }
        self.remainder -= steps as f32 * STEP;
        let mut rest = self.previous.clone();
        let mut links = Vec::new();
        for i in 0..rest.len() {
            for (jump, stiffness) in [
                (1, 1.0),
                (3, 1.0),
                (4, 0.7),
                (2, 0.65),
                (6, 0.5),
                (12, 0.28),
            ] {
                if (jump == 1 || jump == 4) && i % 3 == 2 {
                    continue;
                }
                if jump == 2 && i % 3 == 0 {
                    continue;
                }
                let j = i + jump;
                if j >= rest.len() || j < PIN {
                    continue;
                }
                links.push((i, j, target[i].distance(target[j]), stiffness));
            }
        }
        let velocity = (target[1] - self.previous[1]) / (steps as f32 * STEP);
        let speed = velocity.with_y(0.).length().min(10.);
        for step in 1..=steps {
            for ((p, a), b) in rest.iter_mut().zip(&self.previous).zip(target) {
                *p = a.lerp(*b, step as f32 / steps as f32);
            }
            self.pos[..PIN].copy_from_slice(&rest[..PIN]);
            let back = (rest[rest.len() - 2] - rest[1])
                .with_y(0.)
                .normalize_or_zero();
            let side = back.cross(Vec3::Y);
            for i in PIN..rest.len() {
                let p = self.pos[i];
                let u = i as f32 / rest.len() as f32;
                let phase = clock * 9.2 - u * 6.7;
                let gust = (clock * 3.3 - u * 2.4).sin();
                let flutter = (phase.sin() + 0.4 * (phase * 1.8).sin()) * u;
                let force = Vec3::Y * (-8.4 + 2.1 * gust + flutter * (4.4 + speed * 1.65))
                    + back * (3.2 + gust * 2.8 + speed * 1.5)
                    + side * (4.5 * gust + flutter * (3.2 + speed) + speed * 0.85);
                self.pos[i] += (p - self.old[i]) * 0.978 + force * STEP * STEP;
                self.old[i] = p;
            }
            for _ in 0..9 {
                for &(i, j, len, k) in &links {
                    let delta = self.pos[j] - self.pos[i];
                    let fix = delta.normalize_or_zero() * (delta.length() - len) * k;
                    if i < PIN {
                        self.pos[j] -= fix;
                    } else {
                        self.pos[i] += fix * 0.5;
                        self.pos[j] -= fix * 0.5;
                    }
                }
                for i in PIN..rest.len() {
                    let along = (self.pos[i] - rest[1]).dot(back);
                    let min = (rest[i] - rest[1]).length().min(0.18) * 0.85;
                    self.pos[i] += back * (min - along).max(0.0);
                    let crown = rest[1] + Vec3::Y * 0.21;
                    let delta = self.pos[i] - crown;
                    let radius = 0.31 * ((i - PIN) as f32 / 24.).min(1.);
                    self.pos[i] += delta.normalize_or_zero() * (radius - delta.length()).max(0.);
                }
            }
        }
        self.previous.copy_from_slice(target);
    }
}
