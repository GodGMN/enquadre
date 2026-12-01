// The two faces used by the capture overlay stay directly available from the executable.
// The editor reconstructs the other weights exactly from the common Inter Medium face.
pub(crate) const MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
pub(crate) const MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf");

fn weight(delta: &[u8], length: usize) -> Vec<u8> {
    let patch = miniz_oxide::inflate::decompress_to_vec(delta).expect("valid bundled font delta");
    let mut font = Vec::with_capacity(length);
    bsdiff::patch(MEDIUM, &mut &patch[..], &mut font).expect("valid bundled font");
    font
}

pub(crate) fn regular() -> Vec<u8> {
    weight(
        include_bytes!(concat!(env!("OUT_DIR"), "/Inter-Regular.delta")),
        include_bytes!("../assets/fonts/Inter-Regular.ttf").len(),
    )
}

pub(crate) fn semibold() -> Vec<u8> {
    weight(
        include_bytes!(concat!(env!("OUT_DIR"), "/Inter-SemiBold.delta")),
        include_bytes!("../assets/fonts/Inter-SemiBold.ttf").len(),
    )
}

#[cfg(test)]
#[test]
fn weights_match_the_source_fonts() {
    assert!(regular() == include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice());
    assert!(semibold() == include_bytes!("../assets/fonts/Inter-SemiBold.ttf").as_slice());
}
