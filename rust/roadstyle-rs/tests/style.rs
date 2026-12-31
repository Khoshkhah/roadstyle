//! The style must be byte for byte the style of geolibre-roadstyle's Rust port at commit 0806ac2 (its `inline_style`, natively, from the
//! same inputs), with twenty-one changes:
//! - the building heights follow rule C (the higher of the height tag and the levels, features.rs), not 0806ac2's rule A (the height
//!   tag first): on 2026-10-23 the `height` of 15 buildings of Monaco and 355 of Tartu;
//! - the slots have Python's key order (__rs_cls before __rs_arw, tests/colors.rs): the same data, other bytes;
//! - design step (g), part 3 (2026-10-23): the export keeps the roads' pick and highlight layers shown (before: hidden when the data was
//!   inline), and its pieces have no page glow (Python has it too: the goldens of goldens-2). The tiles are the same (tests/areas.rs, decoded).
//! - 2026-10-24: every style's pieces have their road's row as their feature id (`promoteId: "__rs_edge"` on `simple`, and on the
//!   vector source of the tiled style) and the glow of a selected or hovered road, so a dashboard drives any style, not only a page;
//! - R1 (2026-10-24): a piece keeps only the properties that the road layer and the page read on it (props::piece_reads: the layers on
//!   `simple`, static/dashboard/reads.json's `pieces`), a road only the stage values that a layer reads (its fields stay), in the GeoJSON,
//!   GeoParquet and tiles (Python has it too: the goldens of goldens-2);
//! - R8 (2026-10-24): the road layer's class tables are one lookup by each feature's class index (`["at", ["get", "__rs_ci"],
//!   ["literal", [...]]]`; `__rs_ci` the last property of every feature of `simple`; layers::class_index);
//! - N8 (2026-10-24): every style's road layer reads a road's colour from the feature state on its row
//!   (`["coalesce", ["feature-state", "rs_c"], fill]`; since 2026-12-07 no width or offset reads a feature state);
//! - the mapstyle merge (2026-10-24): the background's land is the boundary less the sea (roadstyle-io duckosm::cut_sea, the facade's
//!   read_features), as mapstyle's load_layers makes it; before, the browser's whole boundary. Nothing else: with the cut off, the
//!   hashes of before pass.
//! - 2026-10-24, the tiles: a base-map source of points or polygons goes whole into every tile its box touches, from the first zoom
//!   (tiles.py's extra layers; before, it was clipped, and the sea at Monaco's west edge was missing from 5 tiles).
//! - N8, part 2 (2026-10-24): the colour of rsColor and rsColorBase is only the feature state `rs_c`. The fill is the active option's,
//!   an item's colour is `["coalesce", ["feature-state", "rs_c"], its own]`, a painted road sorts on top by the state `rs_top` (the
//!   rows that rsColor painted), and the state has `rs_top` in place of `rs_colors` and `rs_base` (Python has it too: the goldens of goldens-2).
//! - audit 3, N27 (2026-10-24): an exported tiled style has `roadstyle:sources` (the road roles) and `roadstyle:controls.pick` (the layers
//!   that a road is picked on), so an app's dashboard finds and picks the roads, as on a live style (Python has it too: goldens-2).
//! - 2026-10-25: a source's tiles start at the first zoom at which a layer draws it (not past the tiles' last zoom): the base map's
//!   buildings and points, drawn from zoom 15 or 16, are not in the tiles of zoom 6 to 14 (the style does not change).
//! - R7 (2026-10-25): every style has `roadstyle:sources` and `roadstyle:controls.pick` (contract::describe), the inline style of an
//!   export too, not only its tiled style (N27).
//! - the tile size (2026-10-25): the rank `r` is an integer (100 for each step of the key; the style adds the road's key), and a tile has
//!   no `__rs_*` flag that is false. Step 4 of the tile plan (2026-10-27): the pieces and the slots have their road's key as their MVT id.
//! - the look's defaults (2026-10-25): the class minzoom is on (the roads, arrow and label layers' filters; the pieces keep `highway`,
//!   which the filter reads) and casing.drop_below_px is 1 (the casing clause); the tiles leave out what the filters hide.
//! - the tiles of the low zooms (2026-10-28, docs/design/tile_speed.md): below the last zoom, the polygons of a layer that only fill and
//!   line layers draw (the base map's land, water and paved areas) are cut to the tile and its buffer and simplified to 1/8 px (a tile unit),
//!   and a line of such a layer that is together under half a pixel long and stays in the tile is left out.
//! - the dash (2026-10-29, docs/design/tile_speed.md): only the dashed pieces (the tunnels' dashes and the pieces with a pattern) have
//!   `line-dasharray`, in a layer of their own (`roads-simple-dash`).
//! - colours by role (2026-11-04, docs/design/restyle_without_retile.md, D1): a piece holds no class or access colour. The road layer and
//!   its dash layer give a piece with no colour of its own the palette's colour of its access kind (`__rs_access`), else its class's colour
//!   (by `__rs_ci`); the casing is the class's. Only data colours (`color_by`, `color_table`, a data colour option) are places in the
//!   colour table, which no longer holds the role colours. The road table keeps no fill or casing that no layer reads. So a theme that
//!   changes only colours makes the same tiles (tests/tile_roles.rs); the goldens changed only in the two road layers' paint, the
//!   pieces and the road table.
//! - highlight sets (2026-11-05): the glow of the road layer, its dash layer, roads-highlight and the bridge decks reads the feature states
//!   `rs_hl` (a colour) and `rs_hlo` (an opacity) of the dashboard's rsHighlight(ids, {set, color}). The road layer's colour reads the
//!   states select, hover and rs_hl as let variables. Only the paint of these layers changed; the tiles are the same.
//! - overlay colours (2026-11-25, docs/design/tile_speed.md): only a live style reads rsColor's colours of an overlay (the feature state
//!   `rs_c`). A baked style, as here, lost the overlay colour's `["coalesce", ["get", ["to-string", ["id"]], {}], colour]` and has the colour
//!   alone. Only the colour paint of the overlay layers changed; the tiles are the same.
//! - lengths by `sqrt` (2026-12-31, roadstyle_model::geom::hypot): the C library's `hypot` differs in the last bit between two builds of glibc, so
//!   Tartu had other bytes on the CI runner. A few points of `simple` moved by 1e-7 degrees or less, and a few slots have one doubled last point more or less; no layer changed.
//!
//! The reference styles are too large for git (Monaco 26 MB, Tartu 151 MB), so the test compares their SHA-256. `tests/old_style.sh`
//! makes 0806ac2's style again, to see a difference.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// The fixture's look as the GeoLibre plugin draws it: with the names and the arrows. The look's args have arrows and labels false
/// (from mapstyle's keywords), and the engine follows them as Python does; tests/make_goldens.py also sets them true.
fn plugin_look(bytes: &[u8]) -> roadstyle_rs::Look {
    let mut look: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    look["args"]["arrows"] = true.into();
    look["args"]["labels"] = true.into();
    look["args"]["export"] = true.into();        // the plugin's style is an export: the roads source too (audit N2)
    roadstyle_rs::Look::from_value(look).unwrap()
}

fn style_hash(area: &Path) -> String {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let read = |p: PathBuf| std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let look = plugin_look(&read(data.join("look.json")));
    let style = roadstyle_rs::inline_style(read(area.join("roads.parquet")), &look, Some(read(area.join("features.parquet"))), None, None).unwrap();
    Sha256::digest(style.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn monaco_style() {
    let area = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/monaco");
    assert_eq!(style_hash(&area), "4aaadb8cf2309ef56a9371db06b3f899e9c135044b4bd45c2ce9362bbd152ee9");
}

/// Tartu's inputs are not in git: get them with `tests/get_goldens.sh`, then `cargo test --release -- --ignored`.
#[test]
#[ignore = "needs tests/get_goldens.sh"]
fn tartu_style() {
    let area = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/tartu");
    assert!(area.join("roads.parquet").exists(), "{}: no Tartu inputs, run tests/get_goldens.sh", area.display());
    assert_eq!(style_hash(&area), "d2294a7b79bbb1013b865f75a79f2da8802d0c2e8c52b8a7663f2217f77caef9");
}

/// The vector tiles (tiled_from_parquet): the SHA-256 of the style and of every tile of the roads' box at zooms 12, 14 and 15 (each tile with
/// its zoom, x and y), so a change in the memory use cannot change a tile. The tiles follow tiles.py; tests/areas.rs compares them
/// with Python's (P0: the tile range, the ids and the properties changed to tiles.py's rules on 2026-10-23).
fn tiles_hash(area: &Path) -> String {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let read = |p: PathBuf| std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let look = plugin_look(&read(data.join("look.json")));
    let roads = read(area.join("roads.parquet"));
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    let t = roadstyle_rs::read::read_roads(roads.clone(), "geometry").unwrap();
    for c in (0..t.len()).filter_map(|i| t.line(i)).flatten() {
        (x0, y0, x1, y1) = (x0.min(c[0]), y0.min(c[1]), x1.max(c[0]), y1.max(c[1]));
    }
    let keep = ["osm_id".to_string(), "access".to_string()];
    let (style, tiles, _) = roadstyle_rs::tiled_from_parquet(roads, &look, Some(read(area.join("features.parquet"))), None, "rs://", &keep).unwrap();
    let mut h = Sha256::new();
    h.update(style.as_bytes());
    for z in [12u32, 14, 15] {
        let n = (1u64 << z) as f64;
        let tx = |lon: f64| ((lon + 180.0) / 360.0 * n) as u32;
        let ty = |lat: f64| ((1.0 - lat.to_radians().tan().asinh() / std::f64::consts::PI) / 2.0 * n) as u32;
        for x in tx(x0)..=tx(x1) {
            for y in ty(y1)..=ty(y0) {
                let t = tiles.tile(z, x, y);
                if !t.is_empty() {
                    h.update(format!("{z}/{x}/{y}:{}:", t.len()).as_bytes());
                    h.update(&t);
                }
            }
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn monaco_tiles() {
    let area = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/monaco");
    assert_eq!(tiles_hash(&area), "3eb33cb5579637b5d74015b74b071e5d75deb6bc674828ab1c57a5e42ed97bc8");
}

/// The sea of Monaco (a polygon) is cut to the area's boundary (2026-10-25, duckosm::clip_to_boundary): before, it was in the tiles at
/// the west edge, where only its box reaches; now these tiles, beyond the boundary, have no sea.
#[test]
fn the_sea_is_cut_at_the_boundary() {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let read = |p: PathBuf| std::fs::read(&p).unwrap();
    let mut look: serde_json::Value = serde_json::from_slice(&read(data.join("look.json"))).unwrap();
    look["args"]["export"] = true.into();
    let look = roadstyle_rs::Look::from_value(look).unwrap();
    let (_, tiles, _) = roadstyle_rs::tiled_from_parquet(read(data.join("monaco/roads.parquet")), &look, Some(read(data.join("monaco/features.parquet"))),
                                                 None, "rs://", &[]).unwrap();
    for (z, x, y) in [(14, 8528, 5973), (14, 8528, 5974), (15, 17057, 11946), (15, 17057, 11947), (15, 17057, 11948)] {
        let t = tiles.tile(z, x, y);
        assert!(t.is_empty() || !t.windows(3).any(|w| w == b"ov1"), "{z}/{x}/{y}: sea beyond the boundary");
    }
}

#[test]
#[ignore = "needs tests/get_goldens.sh"]
fn tartu_tiles() {
    let area = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/tartu");
    assert!(area.join("roads.parquet").exists(), "{}: no Tartu inputs, run tests/get_goldens.sh", area.display());
    assert_eq!(tiles_hash(&area), "9ef0205570982d512643c7462d1ebc154de7eeb722782392a3c60e95f28ae38a");
}
