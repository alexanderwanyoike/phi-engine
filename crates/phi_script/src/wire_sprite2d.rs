use phi_asset::AssetPathError;
use phi_core::{Color, Entity, World};
use phi_scene::{
    ImageFilter, ImagePath, ImageRegion, RenderTextureName, RenderTextures, SceneError, Shape2D,
    Sprite2D, SpriteAssetError, SpriteFile, TextureFileLink, TextureLink,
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
    pub fn from_world(sprite: Sprite2D, world: &World) -> Result<Self, SceneError> {
        Ok(Self::from_file(sprite.to_file(world)?))
    }

    pub(crate) fn from_file(file: SpriteFile) -> Self {
        Self {
            color: file.color.to_array(),
            emissive: file.emissive,
            shape: file.shape,
            visible: file.visible,
            image: file
                .image
                .as_ref()
                .and_then(|link| link.image_path())
                .map(ToString::to_string),
            region: file.region.map(WireImageRegion::Valid),
            filter: file.filter,
        }
    }

    pub fn load(self, world: &mut World, entity: Entity) -> Result<Sprite2D, SpriteAssetError> {
        let mut image = self
            .image
            .map(|path| {
                let image = ImagePath::new(&path)?;
                if image.asset_path().file().as_str() != path {
                    return Err(AssetPathError::Invalid(path));
                }
                Ok(TextureFileLink::Image(image))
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
        if image.is_none() {
            if let Some(TextureLink::Render(id)) = previous.and_then(|sprite| sprite.image) {
                let name = RenderTextureName::from_id(
                    id,
                    world
                        .get_resource::<RenderTextures>()
                        .unwrap_or(&RenderTextures::default()),
                )?;
                image = Some(TextureFileLink::Render(name));
            }
        }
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
