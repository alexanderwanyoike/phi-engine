use serde::{de::DeserializeOwned, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::{
    Body, CharacterBody, Collider2D, Collider3D, EntityNode, JointFile, MeshFile, ParticlesFile,
    PointLightFile, SpotLightFile, SpriteAssetError, SpriteFile,
};
use phi_json::{child_path, path_text};

pub(crate) enum PrefabComponentOverride {
    Sprite(SpriteFile),
    // The mesh material makes this variant much larger than the others.
    Mesh(Box<MeshFile>),
    PointLight(PointLightFile),
    SpotLight(SpotLightFile),
    Body(Body),
    Collider2D(Collider2D),
    Collider3D(Collider3D),
    CharacterBody(CharacterBody),
    Joint(JointFile),
    Particles(ParticlesFile),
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
                    let sprite: SpriteFile = with_properties(base, props, true, true)?;
                    sprite.validate()?;
                    Ok(Self::Sprite(sprite))
                })
                .transpose(),
            "Mesh3D" => root
                .mesh3d
                .clone()
                .map(|base| {
                    with_properties(base, props, false, true).map(|mesh| Self::Mesh(Box::new(mesh)))
                })
                .transpose(),
            "PointLight" => root
                .point_light
                .clone()
                .map(|base| with_properties(base, props, true, true).map(Self::PointLight))
                .transpose(),
            "SpotLight" => root
                .spot_light
                .clone()
                .map(|base| with_properties(base, props, true, true).map(Self::SpotLight))
                .transpose(),
            "Body" => root
                .body
                .map(|base| with_properties(base, props, false, false).map(Self::Body))
                .transpose(),
            "Collider2D" => root
                .collider2d
                .as_ref()
                .map(|base| {
                    with_properties(base.clone(), props, false, false).map(Self::Collider2D)
                })
                .transpose(),
            "Collider3D" => root
                .collider3d
                .as_ref()
                .map(|base| {
                    with_properties(base.clone(), props, false, false).map(Self::Collider3D)
                })
                .transpose(),
            "CharacterBody" => root
                .character_body
                .map(|base| with_properties(base, props, false, false).map(Self::CharacterBody))
                .transpose(),
            "Joint" => root
                .joint
                .clone()
                .map(|base| with_properties(base, props, true, false).map(Self::Joint))
                .transpose(),
            "Particles" => root
                .particles
                .as_ref()
                .map(|base| base.with_props(props).map(Self::Particles))
                .transpose(),
            _ => Ok(None),
        }
    }

    pub(crate) fn apply(self, root: &mut EntityNode) {
        match self {
            Self::Sprite(value) => root.sprite2d = Some(value),
            Self::Mesh(value) => root.mesh3d = Some(*value),
            Self::PointLight(value) => root.point_light = Some(value),
            Self::SpotLight(value) => root.spot_light = Some(value),
            Self::Body(value) => root.body = Some(value),
            Self::Collider2D(value) => root.collider2d = Some(value),
            Self::Collider3D(value) => root.collider3d = Some(value),
            Self::CharacterBody(value) => root.character_body = Some(value),
            Self::Joint(value) => root.joint = Some(value),
            Self::Particles(value) => root.particles = Some(value),
        }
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
    #[error(".{0}")]
    Effect(String),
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
    check_nested_fields: bool,
) -> Result<T, RootPropertyError> {
    let Value::Object(mut fields) =
        serde_json::to_value(base).expect("scene components serialize to JSON")
    else {
        unreachable!("scene components serialize as objects");
    };
    for (name, value) in props {
        if let Some(field) = fields.get_mut(name) {
            if check_nested_fields && !(allow_omitted_fields && value.is_null()) {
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
            path: path_text(error.path()),
            source: error.into_inner(),
        }
    })
}

fn validate_property(base: &Value, value: &Value, path: &str) -> Result<(), RootPropertyError> {
    if let Value::Object(base_fields) = base {
        let Value::Object(value) = value else {
            // A named texture is one variant of a link, not a fixed set of component fields.
            if serde_json::from_value::<crate::RenderTextureName>(base.clone()).is_ok() {
                return Ok(());
            }
            return Err(RootPropertyError::ExpectedObject(path.to_owned()));
        };
        for (field, value) in value {
            let path = child_path(path, field);
            let Some(base) = base_fields.get(field) else {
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
