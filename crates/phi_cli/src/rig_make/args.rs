use std::path::PathBuf;

use crate::flags::{Flags, Word, Words};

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
    pub const FLAGS: Flags = Flags {
        values: &["--bones", "--layers", "--mask", "--node"],
        switches: &[],
    };

    pub fn parse(words: &[Word]) -> Result<Self, String> {
        let mut words = Words::new(words);
        if words.next() != Some(Word::Value("make")) {
            return Err(USAGE.to_owned());
        }
        let (mut prefab, mut bones, mut layers, mut mask, mut node) =
            (None, None, None, None, None);
        while let Some(word) = words.next() {
            let list = match word {
                Word::Value(file) if prefab.is_none() => {
                    prefab = Some(PathBuf::from(file));
                    continue;
                }
                Word::Flag("--bones") => &mut bones,
                Word::Flag("--layers") => &mut layers,
                Word::Flag("--mask") => &mut mask,
                Word::Flag("--node") => {
                    node = Some(words.value().ok_or(USAGE)?.to_owned());
                    continue;
                }
                _ => return Err(USAGE.to_owned()),
            };
            *list = Some(names(words.value().ok_or(USAGE)?));
        }
        match (prefab, bones, layers, mask) {
            (Some(prefab), Some(bones), Some(layers), Some(mask)) if !bones.is_empty() => {
                Ok(Self {
                    prefab,
                    bones,
                    layers,
                    mask,
                    node,
                })
            }
            _ => Err(USAGE.to_owned()),
        }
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
    use crate::flags::split_words;

    fn parse(args: &[&str]) -> Result<RigMakeArgs, String> {
        RigMakeArgs::parse(&split_words(args))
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
