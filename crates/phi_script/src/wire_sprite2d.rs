use phi_asset::AssetPathError;
use phi_core::{Color, Entity, World};
use phi_scene::{
    ImageFilter, ImagePath, ImageRegion, Shape2D, Sprite2D, SpriteAssetError, SpriteFile,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WireImageRegion {
    Valid(ImageRegion),
    Invalid(Value),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WireSprite2D {
    pub color: [f32; 4],
    pub emissive: f32,
    pub shape: Shape2D,
    pub visible: bool,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub region: Option<WireImageRegion>,
    #[serde(default)]
    pub filter: ImageFilter,
}

impl WireSprite2D {
    pub fn from_world(sprite: Sprite2D, world: &World) -> Self {
        Self::from_file(sprite.to_file(world))
    }

    pub(crate) fn from_file(file: SpriteFile) -> Self {
        Self {
            color: file.color.to_array(),
            emissive: file.emissive,
            shape: file.shape,
            visible: file.visible,
            image: file.image.map(|path| path.asset_path().to_string()),
            region: file.region.map(WireImageRegion::Valid),
            filter: file.filter,
        }
    }

    pub fn load(self, world: &mut World, entity: Entity) -> Result<Sprite2D, SpriteAssetError> {
        let image = self
            .image
            .map(|path| {
                let image = ImagePath::new(&path)?;
                if image.asset_path().file().as_str() != path {
                    return Err(AssetPathError::Invalid(path));
                }
                Ok(image)
            })
            .transpose()?;
        let region = self
            .region
            .map(|region| match region {
                WireImageRegion::Valid(region) => Ok(region),
                WireImageRegion::Invalid(value) => {
                    Err(SpriteAssetError::InvalidRegion(value.to_string()))
                }
            })
            .transpose()?;
        let previous = world.get_component::<Sprite2D>(entity).copied();
        SpriteFile {
            color: Color::rgba(self.color[0], self.color[1], self.color[2], self.color[3]),
            emissive: self.emissive,
            shape: self.shape,
            visible: self.visible,
            image,
            region,
            filter: self.filter,
        }
        .load(world, previous)
    }
}
