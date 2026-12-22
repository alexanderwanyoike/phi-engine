/// The known name a user most likely meant, as `nearestField` of the SDK finds it.
pub fn nearest_name<'a>(name: &str, known: &[&'a str]) -> Option<&'a str> {
    // An edit distance of 3 or more is a different word, not a misspelling.
    known
        .iter()
        .map(|candidate| (strsim::levenshtein(name, candidate), *candidate))
        .filter(|(distance, _)| *distance < 3)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

/// "It has a, b." with "Did you mean a?" for a near name, or `empty` when `known` is empty.
pub fn known_names_hint(name: &str, known: &[&str], empty: &str) -> String {
    if known.is_empty() {
        return empty.to_owned();
    }
    let list = format!("It has {}.", known.join(", "));
    match nearest_name(name, known) {
        Some(nearest) => format!("{list} Did you mean {nearest}?"),
        None => list,
    }
}
