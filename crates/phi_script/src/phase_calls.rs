use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use phi_core::{Entity, EntityHashMap};
use phi_render::DisplayControl;

use crate::physics_worlds::PhysicsWorlds;
use crate::script_phase::ScriptPhase;

pub(crate) struct PhaseContext {
    pub world_reads: crate::world_reads::WorldReads,
    pub local_reads: crate::local_reads::LocalReads,
    pub physics: PhysicsWorlds,
    pub display: DisplayControl,
    pub phase: ScriptPhase,
    pub fixed_dt: f32,
    pub js_to_world: HashMap<i64, Entity>,
    pub world_to_js: EntityHashMap<i64>,
}

#[derive(Clone, Default)]
pub(crate) struct PhaseCalls(pub(crate) Rc<RefCell<Option<PhaseContext>>>);

impl PhaseCalls {
    pub(crate) fn with_context<T>(
        &self,
        context: PhaseContext,
        run: impl FnOnce() -> T,
    ) -> (T, PhaseContext) {
        let old = self.0.replace(Some(context));
        assert!(old.is_none(), "a script phase cannot be nested");
        let result = run();
        let context = self.0.take().expect("the script phase owns its context");
        (result, context)
    }

    pub(crate) fn world_transform(&self, id: f64) -> String {
        let slot = self.0.borrow();
        let result = slot
            .as_ref()
            .ok_or("World transforms need an active script phase.")
            .map(|context| {
                context
                    .world_reads
                    .read(id as i64)
                    .map(|pose| pose.wire())
                    .unwrap_or_default()
            });
        serde_json::to_string(&result).expect("world transforms contain only JSON values")
    }

    /// `null` outside a phase and for an entity whose transform Rust does not give on demand, so
    /// the scripts keep the transform that they have.
    pub(crate) fn local_transform(&self, id: f64) -> String {
        let slot = self.0.borrow();
        let read = slot
            .as_ref()
            .and_then(|context| context.local_reads.read(id as i64));
        serde_json::to_string(&read).expect("local transforms contain only JSON values")
    }
}
