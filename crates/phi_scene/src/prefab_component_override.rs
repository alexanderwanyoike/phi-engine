use phi_core::{Entity, World};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::prepared_images::PreparedImages;
use crate::{EntityNode, Mesh3D, PointLight, SpotLight, SpriteAssetError, SpriteFile};

pub(crate) enum PrefabComponentOverride {
    Sprite(SpriteFile),
    Mesh(Mesh3D),
    PointLight(PointLight),
    SpotLight(SpotLight),
}

impl PrefabComponentOverride {
    pub(crate) fn read(
        root: &EntityNode,
        name: &str,
        props: &Map<String, Value>,
    ) -> Result<Option<Self>, RootPropertyError> {
        match name {
            "Sprite2D" => root
                .sprite2d
                .clone()
                .map(|base| {
                    let sprite: SpriteFile = with_properties(base, props, true)?;
                    sprite.validate()?;
                    Ok(Self::Sprite(sprite))
                })
                .transpose(),
            "Mesh3D" => root
                .mesh3d
                .map(|base| with_properties(base, props, false).map(Self::Mesh))
                .transpose(),
            "PointLight" => root
                .point_light
                .map(|base| with_properties(base, props, false).map(Self::PointLight))
                .transpose(),
            "SpotLight" => root
                .spot_light
                .map(|base| with_properties(base, props, false).map(Self::SpotLight))
                .transpose(),
            _ => Ok(None),
        }
    }

    pub(crate) fn sprite_file(&self) -> Option<&SpriteFile> {
        match self {
            Self::Sprite(sprite) => Some(sprite),
            _ => None,
        }
    }

    pub(crate) fn insert(self, world: &mut World, root: Entity, images: &PreparedImages) {
        let inserted = match self {
            Self::Sprite(value) => world.insert_component(root, images.resolve(&value)),
            Self::Mesh(value) => world.insert_component(root, value),
            Self::PointLight(value) => world.insert_component(root, value),
            Self::SpotLight(value) => world.insert_component(root, value.normalized()),
        };
        assert!(inserted, "the prefab root is live");
    }
}

#[derive(Debug, Error)]
pub enum RootPropertyError {
    #[error(transparent)]
    Sprite(#[from] SpriteAssetError),
    #[error(".{0} is not a property of this component")]
    UnknownProperty(String),
    #[error(".{0} must be a JSON object")]
    ExpectedObject(String),
    #[error(".{0} must be a finite engine number")]
    NonFiniteNumber(String),
    #[error(".{path}: {source}")]
    InvalidProperty {
        path: String,
        #[source]
        source: serde_json::Error,
    },
}

fn with_properties<T: Serialize + DeserializeOwned>(
    base: T,
    props: &Map<String, Value>,
    allow_omitted_fields: bool,
) -> Result<T, RootPropertyError> {
    let Value::Object(mut fields) =
        serde_json::to_value(base).expect("scene components serialize to JSON")
    else {
        unreachable!("scene components serialize as objects");
    };
    for (name, value) in props {
        if let Some(field) = fields.get_mut(name) {
            if !(allow_omitted_fields
                && value.is_null()
                && matches!(name.as_str(), "image" | "region"))
            {
                validate_property(field, value, name)?;
            }
            *field = value.clone();
        } else if allow_omitted_fields {
            fields.insert(name.clone(), value.clone());
        } else {
            return Err(RootPropertyError::UnknownProperty(name.clone()));
        }
    }
    serde_path_to_error::deserialize(Value::Object(fields)).map_err(|error| {
        RootPropertyError::InvalidProperty {
            path: error.path().to_string(),
            source: error.into_inner(),
        }
    })
}

fn validate_property(base: &Value, value: &Value, path: &str) -> Result<(), RootPropertyError> {
    if let Value::Object(base) = base {
        let Value::Object(value) = value else {
            return Err(RootPropertyError::ExpectedObject(path.to_owned()));
        };
        for (field, value) in value {
            let path = format!("{path}.{field}");
            let Some(base) = base.get(field) else {
                return Err(RootPropertyError::UnknownProperty(path));
            };
            validate_property(base, value, &path)?;
        }
    }
    if value
        .as_f64()
        .is_some_and(|value| !(value as f32).is_finite())
    {
        return Err(RootPropertyError::NonFiniteNumber(path.to_owned()));
    }
    Ok(())
}
