//! Writes small KTX2 files, as the glTF IBL Sampler writes its cubes, for the cube map tests.
#![allow(dead_code)]

use ktx2::{dfd, Format, Header, Index, LevelIndex, SupercompressionScheme};

/// The colour of each face, from +X to -Z.
pub type FaceColors = [[f32; 4]; 6];

/// The fields of a KTX2 file. `cube` gives a valid sky light cube.
pub struct Ktx2 {
    pub format: Format,
    pub face_count: u32,
    pub layer_count: u32,
    pub pixel_depth: u32,
    pub supercompression_scheme: Option<SupercompressionScheme>,
    pub size: u32,
    /// The bytes of each mip level, from the largest.
    pub levels: Vec<Vec<u8>>,
}

impl Ktx2 {
    /// A half-float cube of `size` with one colour for each face in each mip level.
    pub fn cube(size: u32, levels: &[FaceColors]) -> Self {
        let levels = levels
            .iter()
            .enumerate()
            .map(|(mip, faces)| {
                let texels = ((size >> mip).max(1) as usize).pow(2);
                faces
                    .iter()
                    .flat_map(|&color| half_texel(color).repeat(texels))
                    .collect()
            })
            .collect();
        Self {
            format: Format::R16G16B16A16_SFLOAT,
            face_count: 6,
            layer_count: 0,
            pixel_depth: 0,
            supercompression_scheme: None,
            size,
            levels,
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        let (basic, type_size) = dfd::Basic::from_format(self.format).unwrap();
        let block = dfd::Block::Basic(basic).to_vec();
        let level_count = self.levels.len();
        let dfd_offset = Header::LENGTH + level_count * LevelIndex::LENGTH;
        let dfd_length = 4 + block.len();
        let mut data = Vec::new();
        let mut offset = (dfd_offset + dfd_length).next_multiple_of(8);
        // KTX2 stores the smallest level first.
        let mut index = vec![None; level_count];
        for (mip, level) in self.levels.iter().enumerate().rev() {
            index[mip] = Some(LevelIndex {
                byte_offset: offset as u64,
                byte_length: level.len() as u64,
                uncompressed_byte_length: level.len() as u64,
            });
            data.extend_from_slice(level);
            let padded = level.len().next_multiple_of(8);
            data.resize(data.len() + padded - level.len(), 0);
            offset += padded;
        }
        let header = Header {
            format: Some(self.format),
            type_size,
            pixel_width: self.size,
            pixel_height: self.size,
            pixel_depth: self.pixel_depth,
            layer_count: self.layer_count,
            face_count: self.face_count,
            level_count: level_count as u32,
            supercompression_scheme: self.supercompression_scheme,
            index: Index {
                dfd_byte_offset: dfd_offset as u32,
                dfd_byte_length: dfd_length as u32,
                kvd_byte_offset: 0,
                kvd_byte_length: 0,
                sgd_byte_offset: 0,
                sgd_byte_length: 0,
            },
        };
        let mut bytes = header.as_bytes().to_vec();
        for level in index {
            bytes.extend_from_slice(&level.unwrap().as_bytes());
        }
        bytes.extend_from_slice(&(dfd_length as u32).to_le_bytes());
        bytes.extend_from_slice(&block);
        bytes.resize((dfd_offset + dfd_length).next_multiple_of(8), 0);
        bytes.extend_from_slice(&data);
        bytes
    }
}

/// One RGBA texel in half floats, as the GPU reads it.
pub fn half_texel(color: [f32; 4]) -> Vec<u8> {
    color
        .iter()
        .flat_map(|&channel| half::f16::from_f32(channel).to_le_bytes())
        .collect()
}
