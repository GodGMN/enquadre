// OpenEXR B44 half-float transfer tables, generated from the same upstream
// values as exr 1.74.3. Each stream stores DEFLATE-compressed u16 deltas.
// https://github.com/AcademySoftwareFoundation/openexr/blob/master/src/lib/OpenEXR/b44ExpLogTable.h
use std::{convert::TryInto, sync::OnceLock};

const TABLE_SIZE: usize = 1 << 16;

fn unpack(compressed: &[u8]) -> Box<[u16; TABLE_SIZE]> {
    let deltas = miniz_oxide::inflate::decompress_to_vec_with_limit(compressed, TABLE_SIZE * 2)
        .expect("valid embedded B44 transfer table");
    let mut previous = 0u16;
    deltas.chunks_exact(2).map(|delta| {
        previous = previous.wrapping_add(u16::from_le_bytes([delta[0], delta[1]]));
        previous
    }).collect::<Vec<_>>().into_boxed_slice().try_into().expect("complete B44 transfer table")
}

pub(super) fn from_linear() -> &'static [u16; TABLE_SIZE] {
    static TABLE: OnceLock<Box<[u16; TABLE_SIZE]>> = OnceLock::new();
    TABLE.get_or_init(|| unpack(include_bytes!("from-linear.deflate")))
}

pub(super) fn to_linear() -> &'static [u16; TABLE_SIZE] {
    static TABLE: OnceLock<Box<[u16; TABLE_SIZE]>> = OnceLock::new();
    TABLE.get_or_init(|| unpack(include_bytes!("to-linear.deflate")))
}
