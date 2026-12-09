use phi_asset::AssetPathError;
use phi_core::{Color, World};
use phi_scene::{
    ImageFilter, ImagePath, ImageRegion, Shape2D, Sprite2D, SpriteAssetError, SpriteFile,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct WireSprite2D {
    pub color: [f32; 4],
    pub emissive: f32,
    pub shape: Shape2D,
    pub visible: bool,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub region: Option<ImageRegion>,
    #[serde(default)]
    pub filter: ImageFilter,
}

impl WireSprite2D {
    pub fn from_world(sprite: Sprite2D, world: &World) -> Self {
        let file = sprite.to_file(world);
        Self {
            color: file.color.to_array(),
            emissive: file.emissive,
            shape: file.shape,
            visible: file.visible,
            image: file.image.map(|path| path.asset_path().to_string()),
            region: file.region,
            filter: file.filter,
        }
    }

    pub fn load(self, world: &mut World) -> Result<Sprite2D, SpriteAssetError> {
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
        SpriteFile {
            color: Color::rgba(self.color[0], self.color[1], self.color[2], self.color[3]),
            emissive: self.emissive,
            shape: self.shape,
            visible: self.visible,
            image,
            region: self.region,
            filter: self.filter,
        }
        .load(world)
    }
}
