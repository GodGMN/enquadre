use std::sync::OnceLock;

/// The editor gives DirectWrite or Core Text ownership of each font on registration.
/// The CPU text renderers borrow the faces they use for the lifetime of the process.
pub(crate) struct Font {
    compressed: &'static [u8],
    bytes: OnceLock<Vec<u8>>,
}

impl Font {
    const fn new(compressed: &'static [u8]) -> Self {
        Self { compressed, bytes: OnceLock::new() }
    }

    pub(crate) fn decode(&self) -> Vec<u8> {
        miniz_oxide::inflate::decompress_to_vec(self.compressed).expect("valid bundled font")
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        self.bytes.get_or_init(|| self.decode())
    }
}

pub(crate) static REGULAR: Font = Font::new(include_bytes!(concat!(env!("OUT_DIR"), "/Inter-Regular.ttf")));
pub(crate) static MEDIUM: Font = Font::new(include_bytes!(concat!(env!("OUT_DIR"), "/Inter-Medium.ttf")));
pub(crate) static SEMIBOLD: Font = Font::new(include_bytes!(concat!(env!("OUT_DIR"), "/Inter-SemiBold.ttf")));
pub(crate) static MONO: Font = Font::new(include_bytes!(concat!(env!("OUT_DIR"), "/JetBrainsMono-Medium.ttf")));
