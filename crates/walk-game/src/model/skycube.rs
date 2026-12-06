//! The `.walkcube` sky format: a prefiltered RGBA16F cube pair baked from a real HDRI.
//!
//! WebGL2 has no compute shader, so Bevy cannot filter an environment map at boot
//! (`GeneratedEnvironmentMapLight` self-disables). `scripts/walk-game/look-assets.py` does the
//! filtering offline and writes this file; the runtime only parses the header and hands the
//! bytes to the two `Image`s the renderer uploads. The layout is the one
//! `model::sky::cube` already produced: six faces in wgpu's cube order, each face's mip chain
//! contiguous, four little-endian half floats per texel.
//!
//! Native-tested (this module has no Bevy types) so a malformed bake fails in `cargo test`
//! before it can black out the browser.

/// The file magic.
pub const MAGIC: [u8; 4] = *b"WKC1";
/// The format version.
pub const VERSION: u32 = 1;
/// The texel format: four little-endian half floats.
pub const FORMAT_RGBA16F: u32 = 1;
/// The specular cube's mip-0 face size (pixels).
pub const SPECULAR_SIZE: u32 = 64;
/// The diffuse cube's face size (pixels); it is convolved, so no detail is lost.
pub const DIFFUSE_SIZE: u32 = 16;
/// Magic + six `u32`s.
pub const HEADER_LEN: usize = 4 + 6 * 4;
/// Bytes per texel (RGBA, half precision).
pub const TEXEL_LEN: usize = 8;

/// Where the two cubes live in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub specular_size: u32,
    pub specular_levels: u32,
    pub diffuse_size: u32,
    /// The specular cube's byte range.
    pub specular: (usize, usize),
    /// The diffuse cube's byte range.
    pub diffuse: (usize, usize),
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// Parses and validates the header, returning the byte ranges of the two cubes.
pub fn parse(bytes: &[u8]) -> Result<Layout, &'static str> {
    if bytes.len() < HEADER_LEN {
        return Err("shorter than the header");
    }
    if bytes[..4] != MAGIC {
        return Err("bad magic");
    }
    let version = u32_at(bytes, 4);
    if version != VERSION {
        return Err("unsupported version");
    }
    let specular_size = u32_at(bytes, 8);
    let specular_levels = u32_at(bytes, 12);
    let diffuse_size = u32_at(bytes, 16);
    let format = u32_at(bytes, 20);
    if format != FORMAT_RGBA16F {
        return Err("unsupported texel format");
    }
    if specular_size == 0 || !specular_size.is_power_of_two() || specular_size > 1024 {
        return Err("bad specular size");
    }
    let max_levels = specular_size.ilog2() + 1;
    if specular_levels == 0 || specular_levels > max_levels {
        return Err("bad specular mip count");
    }
    if diffuse_size == 0 || !diffuse_size.is_power_of_two() || diffuse_size > specular_size {
        return Err("bad diffuse size");
    }

    let mut specular_texels = 0u64;
    for level in 0..specular_levels {
        let face = (specular_size >> level).max(1) as u64;
        specular_texels += 6 * face * face;
    }
    let diffuse_texels = 6 * diffuse_size as u64 * diffuse_size as u64;
    let specular_len = (specular_texels * TEXEL_LEN as u64) as usize;
    let diffuse_len = (diffuse_texels * TEXEL_LEN as u64) as usize;
    let expected = HEADER_LEN + specular_len + diffuse_len;
    if bytes.len() != expected {
        return Err("file length does not match its header");
    }
    Ok(Layout {
        specular_size,
        specular_levels,
        diffuse_size,
        specular: (HEADER_LEN, HEADER_LEN + specular_len),
        diffuse: (HEADER_LEN + specular_len, expected),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(spec_size: u32, levels: u32, diff_size: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&MAGIC);
        for value in [VERSION, spec_size, levels, diff_size, FORMAT_RGBA16F, 0] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    fn valid() -> Vec<u8> {
        let mut bytes = header(SPECULAR_SIZE, SPECULAR_SIZE.ilog2() + 1, DIFFUSE_SIZE);
        let layout = Layout {
            specular_size: SPECULAR_SIZE,
            specular_levels: SPECULAR_SIZE.ilog2() + 1,
            diffuse_size: DIFFUSE_SIZE,
            specular: (HEADER_LEN, HEADER_LEN),
            diffuse: (HEADER_LEN, HEADER_LEN),
        };
        let mut texels = 0u64;
        for level in 0..layout.specular_levels {
            let face = (SPECULAR_SIZE >> level).max(1) as u64;
            texels += 6 * face * face;
        }
        texels += 6 * DIFFUSE_SIZE as u64 * DIFFUSE_SIZE as u64;
        bytes.resize(HEADER_LEN + (texels * TEXEL_LEN as u64) as usize, 0x3c);
        bytes
    }

    #[test]
    fn a_baked_file_parses_to_two_cubes() {
        let bytes = valid();
        let layout = parse(&bytes).expect("valid bake");
        assert_eq!(layout.specular_size, SPECULAR_SIZE);
        assert_eq!(layout.diffuse_size, DIFFUSE_SIZE);
        let specular = &bytes[layout.specular.0..layout.specular.1];
        let diffuse = &bytes[layout.diffuse.0..layout.diffuse.1];
        // 6 faces * (64^2 + 32^2 + ... + 1) * 8 bytes.
        assert_eq!(specular.len(), 6 * 5461 * 8);
        assert_eq!(diffuse.len(), 6 * 16 * 16 * 8);
    }

    #[test]
    fn a_truncated_or_mistyped_file_is_refused() {
        let mut bytes = valid();
        bytes.truncate(bytes.len() - 8);
        assert_eq!(parse(&bytes), Err("file length does not match its header"));

        let mut bad_magic = valid();
        bad_magic[0] = b'X';
        assert_eq!(parse(&bad_magic), Err("bad magic"));

        let mut bad_format = valid();
        bad_format[20] = 2;
        assert_eq!(parse(&bad_format), Err("unsupported texel format"));

        let mut bad_levels = valid();
        bad_levels[12] = 40;
        assert_eq!(parse(&bad_levels), Err("bad specular mip count"));
    }
}
