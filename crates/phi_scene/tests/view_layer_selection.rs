use phi_scene::{ViewLayerNames, ViewLayerSelection};
use serde_json::json;

#[test]
fn a_camera_mask_can_select_the_highest_layer_bit() {
    let extra: Vec<_> = (1..=31).map(|index| format!("layer{index}")).collect();
    let names = ViewLayerNames::new(extra).unwrap();
    let layer = names.layer("layer31").unwrap();
    assert_eq!(layer.bit(), 1 << 31);
    let selection = ViewLayerSelection::Names(vec!["layer31".to_owned()]);
    let mask = names.mask(&selection).unwrap();
    assert_eq!(mask.bits(), 1 << 31);
    assert!(mask.includes(layer.bit()));
    assert!(!mask.includes(1));
    assert_eq!(names.selection(mask).unwrap(), selection);
    let all = names.mask(&ViewLayerSelection::All).unwrap();
    assert!(all.includes(layer.bit()));
    assert!(all.includes(1));
}

#[test]
fn camera_layers_accept_all_or_a_list_of_names_but_not_a_single_layer_name() {
    for invalid in [json!("portal"), json!(32), json!([false])] {
        assert!(serde_json::from_value::<ViewLayerSelection>(invalid).is_err());
    }
    let all: ViewLayerSelection = serde_json::from_value(json!("all")).unwrap();
    assert_eq!(all, ViewLayerSelection::All);
    let empty: ViewLayerSelection = serde_json::from_value(json!([])).unwrap();
    assert_eq!(empty, ViewLayerSelection::Names(Vec::new()));
    assert_eq!(ViewLayerNames::default().mask(&empty).unwrap().bits(), 0);
}
