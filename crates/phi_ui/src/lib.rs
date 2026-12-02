//! Game interface plugin: a tree of interface elements, its layout in physical pixels,
//! and checks for overflow and contrast. It does not draw, so all of it runs without a GPU.

mod align;
mod anchor;
mod bar_props;
mod color;
mod container_props;
mod contrast_issue;
mod contrast_report;
mod draw_layer;
mod draw_list;
mod element;
mod element_id;
mod element_kind;
mod element_props;
mod fonts;
mod icon_props;
mod icon_shape;
mod layer_props;
mod layout;
mod layout_pass;
mod overflow;
mod owner_id;
mod plugin;
mod rect;
mod shape;
mod shape_kind;
mod spacer;
mod taffy_style;
mod text_props;
mod text_size;
mod tree;
mod tree_error;
mod viewport;

pub use align::Align;
pub use anchor::Anchor;
pub use bar_props::BarProps;
pub use color::UiColor;
pub use container_props::ContainerProps;
pub use contrast_issue::ContrastIssue;
pub use draw_layer::DrawLayer;
pub use draw_list::UiDrawList;
pub use element::Element;
pub use element_id::ElementId;
pub use element_kind::ElementKind;
pub use element_props::ElementProps;
pub use fonts::UiFonts;
pub use icon_props::IconProps;
pub use icon_shape::IconShape;
pub use layer_props::LayerProps;
pub use layout::UiLayout;
pub use overflow::Overflow;
pub use owner_id::OwnerId;
pub use plugin::UiPlugin;
pub use rect::UiRect;
pub use shape::UiShape;
pub use shape_kind::ShapeKind;
pub use spacer::Spacer;
pub use text_props::TextProps;
pub use text_size::TextSize;
pub use tree::UiTree;
pub use tree_error::UiTreeError;
pub use viewport::UiViewport;

#[cfg(test)]
mod tests;
