/// `(level_idc, MaxMBPS, MaxFS, MaxBR)` from H.264 table A-1, with MaxBR in kbit/s.
const H264: [(u8, u64, u64, u64); 19] = [
    (10, 1_485, 99, 64),
    (11, 3_000, 396, 192),
    (12, 6_000, 396, 384),
    (13, 11_880, 396, 768),
    (20, 11_880, 396, 2_000),
    (21, 19_800, 792, 4_000),
    (22, 20_250, 1_620, 4_000),
    (30, 40_500, 1_620, 10_000),
    (31, 108_000, 3_600, 14_000),
    (32, 216_000, 5_120, 20_000),
    (40, 245_760, 8_192, 20_000),
    (41, 245_760, 8_192, 50_000),
    (42, 522_240, 8_704, 50_000),
    (50, 589_824, 22_080, 135_000),
    (51, 983_040, 36_864, 240_000),
    (52, 2_073_600, 36_864, 240_000),
    (60, 4_177_920, 139_264, 240_000),
    (61, 8_355_840, 139_264, 480_000),
    (62, 16_711_680, 139_264, 800_000),
];

/// `(general_level_idc, MaxLumaPs, MaxLumaSr, MaxBR)` from H.265 tables A.8 and A.9, main tier, MaxBR in kbit/s.
const HEVC: [(u8, u64, u64, u64); 13] = [
    (30, 36_864, 552_960, 128),
    (60, 122_880, 3_686_400, 1_500),
    (63, 245_760, 7_372_800, 3_000),
    (90, 552_960, 16_588_800, 6_000),
    (93, 983_040, 33_177_600, 10_000),
    (120, 2_228_224, 66_846_720, 12_000),
    (123, 2_228_224, 133_693_440, 20_000),
    (150, 8_912_896, 267_386_880, 25_000),
    (153, 8_912_896, 534_773_760, 40_000),
    (156, 8_912_896, 1_069_547_520, 60_000),
    (180, 35_651_584, 1_069_547_520, 60_000),
    (183, 35_651_584, 2_139_095_040, 120_000),
    (186, 35_651_584, 4_278_190_080, 240_000),
];

/// The lowest High profile level that fits the stream.
pub fn h264(width_mbs: u32, height_mbs: u32, framerate: u32, bitrate: u32) -> u8 {
    let frame = u64::from(width_mbs) * u64::from(height_mbs);
    let side = u64::from(width_mbs.max(height_mbs));
    H264.iter()
        .find(|(_, rate, size, bits)| {
            frame <= *size
                && side * side <= size * 8
                && frame * u64::from(framerate) <= *rate
                && u64::from(bitrate) <= bits * 1_250
        })
        .map_or(62, |(level, ..)| *level)
}

/// The lowest Main tier level that fits the stream.
pub fn hevc(width: u32, height: u32, framerate: u32, bitrate: u32) -> u8 {
    let picture = u64::from(width) * u64::from(height);
    let side = u64::from(width.max(height));
    HEVC.iter()
        .find(|(_, size, rate, bits)| {
            picture <= *size
                && side * side <= size * 8
                && picture * u64::from(framerate) <= *rate
                && u64::from(bitrate) <= bits * 1_100
        })
        .map_or(186, |(level, ..)| *level)
}
