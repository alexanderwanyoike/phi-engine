/// The value at life fraction `t` of keys in the order of their times. The blend between two
/// keys is linear, and outside the keys the nearest key gives the value.
///
/// # Panics
/// If `keys` is empty. The loader refuses a curve or a gradient with no keys.
pub(crate) fn sample_keys<T: Copy>(keys: &[(f32, T)], t: f32, blend: impl Fn(T, T, f32) -> T) -> T {
    let after = keys.partition_point(|(time, _)| *time <= t);
    if after == 0 {
        return keys[0].1;
    }
    let (start, from) = keys[after - 1];
    match keys.get(after) {
        Some(&(end, to)) => blend(from, to, (t - start) / (end - start)),
        None => from,
    }
}
