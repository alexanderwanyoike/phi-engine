/// The text size tokens. There are no other sizes, so no text is smaller than `Body`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextSize {
    #[default]
    Body,
    Heading,
    Title,
}
