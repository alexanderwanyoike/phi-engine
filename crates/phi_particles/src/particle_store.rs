/// The live particles of one emitter, one `Vec` for each field as in bevy_enoki, in spawn order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleStore {
    age: Vec<f32>,
}

impl ParticleStore {
    pub fn len(&self) -> usize {
        self.age.len()
    }

    pub fn is_empty(&self) -> bool {
        self.age.is_empty()
    }

    pub fn ages(&self) -> &[f32] {
        &self.age
    }

    pub(crate) fn push(&mut self, age: f32) {
        self.age.push(age);
    }

    pub(crate) fn add_age(&mut self, dt: f32) {
        for age in &mut self.age {
            *age += dt;
        }
    }
}
