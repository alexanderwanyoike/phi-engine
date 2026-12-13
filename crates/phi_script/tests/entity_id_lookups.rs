//! Tests that the desktop script engine finds entity ids in a Set no slower than keys that
//! hash well. Maps and Sets share one hash, so this also covers Maps.
//!
//! The runtime keeps entities, values and hook lists in Maps and Sets keyed by entity id, and
//! reads them for each entity in each phase. An id is `generation << 32 | index`, so QuickJS
//! keeps it as a float64. The hash of quickjs-ng 0.8 took its bucket bits from `index >> 12`
//! only, so all ids with an index under 4096 went to one bucket. Each lookup then read the
//! whole chain, and one phase cost O(N^2) for a game of a few thousand entities.
#![cfg(not(target_arch = "wasm32"))]

use phi_core::Entity;
use rquickjs::{Context, Function, Runtime};

const ENTITIES: u32 = 20_000;
/// The best run of each key set is compared, so one stall on a loaded CI runner does not fail it.
const RUNS: usize = 3;

const TIME_LOOKUPS: &str = r"
(keys) => {
  const start = Date.now();
  const set = new Set(keys);
  let found = 0;
  for (const key of keys) if (set.has(key)) found += 1;
  if (found !== keys.length) throw new Error(`found ${found} of ${keys.length} keys`);
  return Date.now() - start;
}
";

fn best_lookup_ms(keys: &[f64]) -> f64 {
    let runtime = Runtime::new().expect("a QuickJS runtime");
    let context = Context::full(&runtime).expect("a QuickJS context");
    context.with(|ctx| {
        let time: Function = ctx.eval(TIME_LOOKUPS).expect("the timing function");
        (0..RUNS)
            .map(|_| -> f64 { time.call((keys.to_vec(),)).expect("the lookup time") })
            .fold(f64::INFINITY, f64::min)
    })
}

#[test]
fn entity_ids_are_found_as_fast_as_keys_that_hash_well() {
    // Lossless: script ids stay below 2^53, which the runtime also assumes.
    let entity_ids: Vec<f64> = (0..ENTITIES)
        .map(|index| {
            Entity {
                index,
                generation: 1,
            }
            .to_u64() as f64
        })
        .collect();
    // Scaling fills the low bits of the mantissa, which even the old hash spreads well.
    let spread_keys: Vec<f64> = entity_ids.iter().map(|id| id * 1.000_000_1).collect();

    let ids_ms = best_lookup_ms(&entity_ids);
    let spread_ms = best_lookup_ms(&spread_keys);

    // A 10 ms floor keeps the clock resolution of Date.now from failing a fast machine. The
    // colliding hash was about 70 times slower, so a limit of 4 times keeps a wide margin.
    assert!(
        ids_ms <= 4.0 * spread_ms.max(10.0),
        "{ENTITIES} entity ids took {ids_ms} ms, keys that hash well took {spread_ms} ms"
    );
}
