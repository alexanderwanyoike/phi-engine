//! Game interface plugin: a tree of interface elements, its layout in physical pixels,
//! and checks for overflow and contrast. It does not draw, so all of it runs without a GPU.

mod viewport;

pub use viewport::UiViewport;
