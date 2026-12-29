use std::path::PathBuf;

use crate::arguments::Arguments;
use crate::flag::Flag;
use crate::flag_error::FlagError;

const BONES: Flag = Flag::value("--bones");
const LAYERS: Flag = Flag::value("--layers");
const MASK: Flag = Flag::value("--mask");
const NODE: Flag = Flag::value("--node");

/// The arguments of `phi rig make <prefab> --bones <bones> --layers <layers> --mask <layers>
/// [--node <name>]`.
#[derive(Debug, PartialEq, Eq)]
pub struct RigMakeArgs {
    pub prefab: PathBuf,
    pub bones: Vec<String>,
    pub layers: Vec<String>,
    pub mask: Vec<String>,
    /// The model node of a prefab with more than one model node.
    pub node: Option<String>,
}

pub const USAGE: &str = "Use phi rig make <prefab.pfb> --bones <bone,bone> --layers <layer,layer> \
                         --mask <layer,layer> [--node <name>].";

impl RigMakeArgs {
    pub const FLAGS: &[Flag] = &[BONES, LAYERS, MASK, NODE];

    pub fn parse(args: &Arguments) -> Result<Self, String> {
        let prefab = match args.values.as_slice() {
            [command, prefab] if command == "make" => PathBuf::from(prefab),
            _ => return Err(USAGE.to_owned()),
        };
        let text = |flag| {
            args.text_of(flag)
                .map_err(|error: FlagError| error.to_string())
        };
        let list = |flag| text(flag)?.map(names).ok_or_else(|| USAGE.to_owned());
        let bones = list(BONES)?;
        if bones.is_empty() {
            return Err(USAGE.to_owned());
        }
        Ok(Self {
            prefab,
            bones,
            layers: list(LAYERS)?,
            mask: list(MASK)?,
            node: text(NODE)?.map(str::to_owned),
        })
    }
}

fn names(list: &str) -> Vec<String> {
    list.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arguments::parser_of;

    fn parse(args: &[&str]) -> Result<RigMakeArgs, String> {
        let args = Arguments::read("rig make", RigMakeArgs::FLAGS, &mut parser_of(args))
            .map_err(|error| error.to_string())?;
        RigMakeArgs::parse(&args)
    }

    #[test]
    fn the_lists_are_names_between_commas() {
        assert_eq!(
            parse(&[
                "make",
                "prefabs/enemy.pfb",
                "--bones",
                "Hips, Chest",
                "--layers=enemy_parts",
                "--mask",
                "world,enemy_parts",
                "--node",
                "Body",
            ]),
            Ok(RigMakeArgs {
                prefab: PathBuf::from("prefabs/enemy.pfb"),
                bones: vec!["Hips".into(), "Chest".into()],
                layers: vec!["enemy_parts".into()],
                mask: vec!["world".into(), "enemy_parts".into()],
                node: Some("Body".into()),
            })
        );
    }

    #[test]
    fn the_prefab_the_bones_the_layers_and_the_mask_are_necessary() {
        let all = [
            "make", "a.pfb", "--bones", "Hips", "--layers", "parts", "--mask", "world",
        ];
        assert!(parse(&all).is_ok());
        for missing in [1, 2, 4, 6] {
            let mut args = all.to_vec();
            args.remove(missing);
            if missing > 1 {
                args.remove(missing);
            }
            assert_eq!(parse(&args), Err(USAGE.to_owned()), "{args:?}");
        }
        assert!(parse(&["inspect", "a.pfb"]).is_err());
        assert!(parse(&[&all[..], &["b.pfb"]].concat()).is_err());
    }
}
