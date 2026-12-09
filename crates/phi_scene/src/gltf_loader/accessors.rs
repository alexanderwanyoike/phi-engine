use gltf::accessor::{DataType, Dimensions};
use gltf::mesh::Semantic;

/// Check the ranges and formats that the gltf reader expects before it reads the data.
pub(super) fn validate(primitive: &gltf::Primitive<'_>, buffers: &[Vec<u8>]) -> Result<(), String> {
    for (semantic, accessor) in primitive.attributes() {
        let (dimensions, valid_types): (_, &[_]) = match semantic {
            Semantic::Positions | Semantic::Normals => (Dimensions::Vec3, &[DataType::F32]),
            Semantic::Tangents => (Dimensions::Vec4, &[DataType::F32]),
            Semantic::TexCoords(0 | 1) => (
                Dimensions::Vec2,
                &[DataType::F32, DataType::U8, DataType::U16],
            ),
            _ => continue,
        };
        check_format(&accessor, dimensions, valid_types)?;
        check_storage(&accessor, buffers)?;
    }
    if let Some(accessor) = primitive.indices() {
        check_format(
            &accessor,
            Dimensions::Scalar,
            &[DataType::U8, DataType::U16, DataType::U32],
        )?;
        check_storage(&accessor, buffers)?;
    }
    Ok(())
}

fn check_format(
    accessor: &gltf::Accessor<'_>,
    dimensions: Dimensions,
    types: &[DataType],
) -> Result<(), String> {
    if accessor.dimensions() != dimensions
        || !types.contains(&accessor.data_type())
        || accessor.count() == 0
    {
        return Err(format!(
            "Invalid format or count of accessor {}",
            accessor.index()
        ));
    }
    Ok(())
}

fn check_storage(accessor: &gltf::Accessor<'_>, buffers: &[Vec<u8>]) -> Result<(), String> {
    if let Some(view) = accessor.view() {
        check_range(
            &view,
            accessor.offset(),
            accessor.count(),
            accessor.size(),
            buffers,
        )?;
    }
    if let Some(sparse) = accessor.sparse() {
        let indices = sparse.indices();
        let values = sparse.values();
        if sparse.count() == 0 || sparse.count() > accessor.count() {
            return Err(format!(
                "Invalid sparse count of accessor {}",
                accessor.index()
            ));
        }
        check_range(
            &indices.view(),
            indices.offset(),
            sparse.count(),
            indices.index_type().size(),
            buffers,
        )?;
        check_range(
            &values.view(),
            values.offset(),
            sparse.count(),
            accessor.size(),
            buffers,
        )?;
    }
    Ok(())
}

fn check_range(
    view: &gltf::buffer::View<'_>,
    offset: usize,
    count: usize,
    size: usize,
    buffers: &[Vec<u8>],
) -> Result<(), String> {
    let stride = view.stride().unwrap_or(size);
    let end = stride
        .checked_mul(count - 1)
        .and_then(|length| length.checked_add(size))
        .and_then(|length| offset.checked_add(length));
    let view_end = view.offset().checked_add(view.length());
    let valid = stride >= size
        && end.is_some_and(|end| end <= view.length())
        && view_end.is_some_and(|end| {
            end <= view.buffer().length()
                && buffers
                    .get(view.buffer().index())
                    .is_some_and(|bytes| end <= bytes.len())
        });
    if !valid {
        return Err(format!("Invalid range in buffer view {}", view.index()));
    }
    Ok(())
}
