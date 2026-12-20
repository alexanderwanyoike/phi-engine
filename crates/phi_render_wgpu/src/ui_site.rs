/// A place in the frame where the interface pass draws, such as the output picture. Each site
/// has its own buffers and glyph atlas, because queue writes wait for the submit: two draws in
/// one encoder that share them would both draw the data of the last draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UiSite(pub(crate) usize);
