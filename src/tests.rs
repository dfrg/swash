//! Crafted-font regressions for integer overflows in cmap format 12 and HVAR.
//!
//! The sfnt blobs follow the five fixtures in dfrg/swash#154. Checksums and
//! directory search fields are zero; swash does not read them.

use super::{tag_from_bytes, FontRef};

fn head_table() -> [u8; 54] {
    let mut table = [0u8; 54];
    // unitsPerEm = 100
    table[18..20].copy_from_slice(&100u16.to_be_bytes());
    table
}

fn hhea_table() -> [u8; 36] {
    let mut table = [0u8; 36];
    // numberOfHMetrics = 1
    table[34..36].copy_from_slice(&1u16.to_be_bytes());
    table
}

/// maxp version 0.5, numGlyphs = 4.
const MAXP: &[u8] = &[0x00, 0x00, 0x50, 0x00, 0x00, 0x04];

/// One longHorMetric: advanceWidth 500, lsb 0.
const HMTX: &[u8] = &[0x01, 0xF4, 0x00, 0x00];

/// Format 12 cmap: U+0041..=U+0042, startGlyphID = 0xFFFFFFFF.
const CMAP: &[u8] = &[
    0x00, 0x00, // version
    0x00, 0x01, // numTables
    0x00, 0x03, // platformID = 3
    0x00, 0x01, // encodingID = 1
    0x00, 0x00, 0x00, 0x0C, // subtable offset
    0x00, 0x0C, // format 12
    0x00, 0x00, // reserved
    0x00, 0x00, 0x00, 0x1C, // length
    0x00, 0x00, 0x00, 0x00, // language
    0x00, 0x00, 0x00, 0x01, // numGroups
    0x00, 0x00, 0x00, 0x41, // startCharCode
    0x00, 0x00, 0x00, 0x42, // endCharCode
    0xFF, 0xFF, 0xFF, 0xFF, // startGlyphID
];

/// HVAR: itemVariationStoreOffset = 0xFFFFFFF0, mapping offsets 0.
const HVAR_STORE_OFFSET: &[u8] = &[
    0x00, 0x01, 0x00, 0x00, // version 1.0
    0xFF, 0xFF, 0xFF, 0xF0, // itemVariationStoreOffset
    0x00, 0x00, 0x00, 0x00, // advanceWidthMappingOffset
    0x00, 0x00, 0x00, 0x00, // lsbMappingOffset
    0x00, 0x00, 0x00, 0x00, // rsbMappingOffset
];

/// HVAR plus a format-0 `DeltaSetIndexMap` with mapCount 0.
const HVAR_EMPTY_MAP: &[u8] = &[
    0x00, 0x01, 0x00, 0x00, // version 1.0
    0x00, 0x00, 0x00, 0x14, // itemVariationStoreOffset
    0x00, 0x00, 0x00, 0x14, // advanceWidthMappingOffset
    0x00, 0x00, 0x00, 0x00, // lsbMappingOffset
    0x00, 0x00, 0x00, 0x00, // rsbMappingOffset
    0x00, 0x00, // format 0, entryFormat 0
    0x00, 0x00, // mapCount 0
];

/// HVAR whose `ItemVariationData` has wordDeltaCount > regionIndexCount.
const HVAR_WORD_DELTAS: &[u8] = &[
    0x00, 0x01, 0x00, 0x00, // version 1.0
    0x00, 0x00, 0x00, 0x14, // itemVariationStoreOffset
    0x00, 0x00, 0x00, 0x00, // advanceWidthMappingOffset
    0x00, 0x00, 0x00, 0x00, // lsbMappingOffset
    0x00, 0x00, 0x00, 0x00, // rsbMappingOffset
    // ItemVariationStore, format 1
    0x00, 0x01, // format
    0x00, 0x00, 0x00, 0x0C, // variationRegionListOffset
    0x00, 0x01, // itemVariationDataCount
    0x00, 0x00, 0x00, 0x10, // itemVariationDataOffsets[0]
    // VariationRegionList
    0x00, 0x00, // axisCount
    0x00, 0x00, // regionCount
    // ItemVariationData
    0x00, 0x01, // itemCount
    0x00, 0x02, // wordDeltaCount
    0x00, 0x01, // regionIndexCount
    0x00, 0x00, // regionIndexes[0]
];

fn sfnt(tables: &[([u8; 4], &[u8])]) -> Vec<u8> {
    let mut tables = tables.to_vec();
    tables.sort_by_key(|(tag, _)| *tag);
    let num_tables = tables.len() as u16;
    let mut data = Vec::new();
    data.extend_from_slice(&0x00010000u32.to_be_bytes());
    data.extend_from_slice(&num_tables.to_be_bytes());
    data.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    let mut offset = (12 + tables.len() * 16) as u32;
    for (tag, table) in &tables {
        data.extend_from_slice(tag);
        data.extend_from_slice(&0u32.to_be_bytes());
        data.extend_from_slice(&offset.to_be_bytes());
        data.extend_from_slice(&(table.len() as u32).to_be_bytes());
        offset += table.len() as u32;
    }
    for (_, table) in &tables {
        data.extend_from_slice(table);
    }
    data
}

fn hvar_font(hvar: &[u8]) -> Vec<u8> {
    let head = head_table();
    let hhea = hhea_table();
    sfnt(&[
        (*b"HVAR", hvar),
        (*b"head", &head),
        (*b"hhea", &hhea),
        (*b"hmtx", HMTX),
        (*b"maxp", MAXP),
    ])
}

fn cmap_font() -> Vec<u8> {
    let head = head_table();
    sfnt(&[(*b"cmap", CMAP), (*b"head", &head), (*b"maxp", MAXP)])
}

fn assert_hvar_advance(hvar: &[u8]) {
    let data = hvar_font(hvar);
    let font = FontRef::from_index(&data, 0).expect("crafted HVAR font");
    assert!(font.table(tag_from_bytes(b"HVAR")).is_some());
    let metrics = font.glyph_metrics(&[]);
    assert!(metrics.has_variations());
    assert_eq!(metrics.glyph_count(), 4);
    // The hmtx advance is 500 and the broken HVAR contributes no delta.
    assert_eq!(metrics.advance_width(0), 500.0);
}

#[test]
fn hvar_store_offset_overflow_keeps_nominal_advance() {
    assert_hvar_advance(HVAR_STORE_OFFSET);
}

#[test]
fn hvar_empty_delta_set_map_keeps_nominal_advance() {
    assert_hvar_advance(HVAR_EMPTY_MAP);
}

#[test]
fn hvar_word_delta_count_above_region_count_keeps_nominal_advance() {
    assert_hvar_advance(HVAR_WORD_DELTAS);
}

#[test]
fn format12_map_overflow_is_unmapped() {
    let data = cmap_font();
    let font = FontRef::from_index(&data, 0).expect("crafted cmap font");
    let (offset, format, symbol) = crate::internal::cmap::subtable(font).expect("cmap subtable");
    assert_eq!(format, 12);
    assert!(!symbol);
    assert_ne!(offset, 0);
    assert_eq!(font.charmap().map(0x42u32), 0);
    // startGlyphID itself does not fit in a glyph id either.
    assert_eq!(font.charmap().map(0x41u32), 0);
}

#[test]
fn format12_enumerate_skips_out_of_range_glyph_ids() {
    let data = cmap_font();
    let font = FontRef::from_index(&data, 0).expect("crafted cmap font");
    let mut pairs = Vec::new();
    font.charmap()
        .enumerate(|codepoint, glyph_id| pairs.push((codepoint, glyph_id)));
    assert!(
        pairs.is_empty(),
        "enumerate reported glyphs past this 4-glyph font: {pairs:?}"
    );
}
