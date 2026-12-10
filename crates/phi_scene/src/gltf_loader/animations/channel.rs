use gltf::accessor::{DataType, Dimensions};
use gltf::animation::{util::ReadOutputs, Interpolation as GltfInterpolation, Property};
use phi_core::{Quat, Vec3};

use crate::{BoneTrack, Interpolation, Keyframes};

use super::super::accessors;

pub(super) fn read(
    channel: gltf::animation::Channel<'_>,
    buffers: &[Vec<u8>],
    track: &mut BoneTrack,
) -> Result<f32, String> {
    let sampler = channel.sampler();
    let input = sampler.input();
    let output = sampler.output();
    let interpolation = match sampler.interpolation() {
        GltfInterpolation::Step => Interpolation::Step,
        GltfInterpolation::Linear => Interpolation::Linear,
        GltfInterpolation::CubicSpline => Interpolation::CubicSpline,
    };
    accessors::check_format(&input, Dimensions::Scalar, &[DataType::F32])?;
    accessors::check_storage(&input, buffers)?;
    check_output(&output, channel.target().property(), buffers)?;
    let reader = channel.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
    let times: Vec<_> = reader
        .read_inputs()
        .ok_or("Cannot read key times")?
        .collect();
    if times.len() != input.count() {
        return Err("Invalid key time count".into());
    }
    if times.iter().any(|time| !time.is_finite() || *time < 0.0) {
        return Err("Key times must be finite and nonnegative".into());
    }
    if times.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err("Key times must strictly increase".into());
    }
    if interpolation == Interpolation::CubicSpline && times.len() < 2 {
        return Err("Cubic spline needs at least two keyframes".into());
    }
    let length = *times.last().ok_or("No key times")?;
    let values_per_key = if interpolation == Interpolation::CubicSpline {
        3
    } else {
        1
    };
    let expected = times
        .len()
        .checked_mul(values_per_key)
        .ok_or("Invalid key value count")?;
    if output.count() != expected {
        return Err(format!(
            "Invalid key value count: expected {expected}, found {}",
            output.count()
        ));
    }
    match reader.read_outputs().ok_or("Cannot read key values")? {
        ReadOutputs::Translations(values) => {
            let keys = keyframes(
                times,
                values.map(Vec3::from_array),
                interpolation,
                expected,
                Vec3::is_finite,
            )?;
            set_channel(&mut track.translation, keys, "translation")?;
        }
        ReadOutputs::Rotations(values) => {
            let keys = keyframes(
                times,
                values.into_f32().map(Quat::from_array),
                interpolation,
                expected,
                Quat::is_finite,
            )?;
            validate_rotations(&keys, output.data_type())?;
            set_channel(&mut track.rotation, keys, "rotation")?;
        }
        ReadOutputs::Scales(values) => {
            let keys = keyframes(
                times,
                values.map(Vec3::from_array),
                interpolation,
                expected,
                Vec3::is_finite,
            )?;
            set_channel(&mut track.scale, keys, "scale")?;
        }
        ReadOutputs::MorphTargetWeights(_) => {
            return Err("Morph channels must not reach the transform track reader".into())
        }
    }
    Ok(length)
}

fn check_output(
    output: &gltf::Accessor<'_>,
    property: Property,
    buffers: &[Vec<u8>],
) -> Result<(), String> {
    match property {
        Property::Translation | Property::Scale => {
            accessors::check_format(output, Dimensions::Vec3, &[DataType::F32])?;
        }
        Property::Rotation => {
            accessors::check_format(
                output,
                Dimensions::Vec4,
                &[
                    DataType::F32,
                    DataType::I8,
                    DataType::U8,
                    DataType::I16,
                    DataType::U16,
                ],
            )?;
            if output.normalized() != (output.data_type() != DataType::F32) {
                return Err(
                    "Integer rotation values must be normalized; float values must not".into(),
                );
            }
        }
        Property::MorphTargetWeights => {
            return Err("Morph channels are not transform tracks".into())
        }
    }
    accessors::check_storage(output, buffers)
}

fn validate_rotations(keys: &Keyframes<Quat>, data_type: DataType) -> Result<(), String> {
    // Four quantized components can each differ by half a quantization step.
    // Check the key values only; cubic spline tangents are not unit quaternions.
    let tolerance = match data_type {
        DataType::I8 => 1.0 / 127.0,
        DataType::U8 => 1.0 / 255.0,
        DataType::I16 => 1.0 / 32767.0,
        DataType::U16 => 1.0 / 65535.0,
        _ => 0.0,
    } + 4.0 * f32::EPSILON;
    let cubic = keys.interpolation == Interpolation::CubicSpline;
    let (offset, stride) = if cubic { (1, 3) } else { (0, 1) };
    for &value in keys.values.iter().skip(offset).step_by(stride) {
        let valid = if data_type == DataType::F32 {
            value.is_normalized()
        } else {
            (value.length() - 1.0).abs() <= tolerance
        };
        if !valid {
            return Err("Rotation key values must be unit quaternions".into());
        }
    }
    Ok(())
}

fn keyframes<T: Copy>(
    times: Vec<f32>,
    values: impl Iterator<Item = T>,
    interpolation: Interpolation,
    expected: usize,
    finite: impl Fn(T) -> bool,
) -> Result<Keyframes<T>, String> {
    let values: Vec<_> = values.collect();
    if values.len() != expected {
        return Err(format!(
            "Invalid key value count: expected {expected}, found {}",
            values.len()
        ));
    }
    if values.iter().copied().any(|value| !finite(value)) {
        return Err("Key values must be finite".into());
    }
    Ok(Keyframes {
        times,
        values,
        interpolation,
    })
}

fn set_channel<T>(
    slot: &mut Option<Keyframes<T>>,
    keys: Keyframes<T>,
    name: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("Duplicate {name} channel for one node"));
    }
    *slot = Some(keys);
    Ok(())
}
