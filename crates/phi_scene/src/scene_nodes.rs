use std::fmt::Write as _;

/// Visits each node with its JSON path in the scene file.
pub(crate) fn visit_nodes<Node, Error>(
    roots: &[Node],
    children: impl Fn(&Node) -> &[Node],
    mut visit: impl FnMut(&Node, &str) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut path = String::from("entities");
    let mut levels = vec![(roots.iter().enumerate(), path.len())];

    while let Some((siblings, prefix_length)) = levels.last_mut() {
        path.truncate(*prefix_length);
        let Some((index, node)) = siblings.next() else {
            levels.pop();
            continue;
        };
        write!(&mut path, "[{index}]").expect("writing an entity index to a string cannot fail");
        visit(node, &path)?;

        let children = children(node);
        if !children.is_empty() {
            path.push_str(".children");
            levels.push((children.iter().enumerate(), path.len()));
        }
    }
    Ok(())
}
