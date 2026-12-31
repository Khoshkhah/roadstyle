//! roadstyle's rendering engine (docs/design/rust_library.md, "The crates"): the style of a map from the roads, the look, the
//! data-driven paint, the legend data and the base-map layers. The vector tiles are in roadstyle-tiles, the levels in roadstyle-levels.

// Numeric code: index loops over parallel arrays and tuple types read as they are.
#![allow(clippy::needless_range_loop, clippy::type_complexity)]

pub mod bridge_curve;
pub mod bridge_fill;
pub mod bridge_profile;
pub mod colors;
pub mod dark;
pub mod contract;
pub mod decks;
pub mod draw;
pub mod error;
pub mod export_look;
pub mod features;
pub mod layers;
pub mod overlays;
pub mod palettes;
pub mod planner;
pub mod road;
pub mod roads;
pub mod simple;
pub mod slots;
pub mod sources;
mod style;
pub use style::{restyle_layers, LookHalf};

// The core has no I/O (docs/design/rust_library.md, rule 3 of the layers): the engine takes the model's types, and the readers
// (roadstyle-io) are the facade's.
pub use roadstyle_model::{feature_table, geom, mark, props, table, Cell, RoadTable, Role, Roles, Row};
pub use roadstyle_model::feature_table::FeatureTable;
pub use error::{Error, Limit, Unsupported};

/// A number that the caller gave (a map option), as JSON: a whole number as an integer, as the caller's keyword wrote it (`1` stays `1` in
/// the outputs; NaN or an infinity: null.
pub(crate) fn given(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9.0e15 { Value::from(v as i64) } else { serde_json::Number::from_f64(v).map_or(Value::Null, Value::Number) }
}
pub use road::{Road, Roads};
pub use roadstyle_look::{self as look, Look};
pub(crate) use roadstyle_model::obj;

use roadstyle_model::mark::Mark;
use serde_json::{json, Value};

/// The most roads of one map: a browser keeps the module's memory under 4 GB. Tartu (63,965 roads) peaks at 1.13 GB natively (2.13 GB
/// before the typed sources, docs/design/rust_engine.md), and the wasm module used 0.65 to 0.77 times the native peak in the earlier
/// measurements: about 14 KB a road, so 200,000 roads are about 2.8 GB.
/// ponytail: an estimate from Tartu only; measure a larger area in a browser before the limit goes higher.
#[cfg(target_arch = "wasm32")]
pub const MAX_ROADS: usize = 200_000;
/// The most roads of one map that this computer builds. The browser gets the finished tiles only. Measured with Toronto in Chrome
/// (2026-12-31): 322,832 roads load in 8.3 s and take 2.5 GB in the browser, against 5.6 s and 2.3 GB for 183,247 roads.
#[cfg(not(target_arch = "wasm32"))]
pub const MAX_ROADS: usize = 400_000;

/// A source of the style after the roads: the simple pieces (typed, written from the roads), a base-map layer (typed, audit R10) or a
/// GeoJSON source as JSON (a caller's overlays, slots, decks).
pub enum Src {
    Simple(simple::SimpleSource),
    Features(features::FeatureSource),
    Json(Value),
}

/// The parts of a style: its layers, its sources in their order (the roads first, then ov<i>, simple, slots), its metadata and its camera.
pub struct Parts {
    pub name: Value,
    pub center: Value,
    pub zoom: Value,
    pub layers: Vec<Value>,
    /// the source `roads`, the first of the style (audit N15: not in `sources`)
    pub roads: road::RoadsSource,
    /// the sources after the roads, in the style's order
    pub sources: Vec<(String, Src)>,
    pub metadata: Value,
    /// The names' font, when there are labels.
    pub glyphs: Option<Value>,
    /// state "live": MapLibre's global state, each name with its start value (`{"rs_co": {"default": 0}, ...}`)
    pub state: Option<Value>,
    /// the warnings of the stages
    pub warnings: Vec<String>,
    /// what a new look needs from this stage 1 (`restyle_layers`)
    pub look_inputs: LookInputs,
}

/// What stage 1 keeps for a new look (docs/design/restyle_without_retile.md, D4): the colouring that the bake gave, and the facts of the
/// base-map layers. With them, `restyle_layers` makes the style of another look with no read of the roads or the features.
#[derive(Clone)]
pub struct LookInputs {
    pub colors: colors::Baked,
    pub layers: Vec<overlays::LayerFacts>,
}

/// The style's layers and sources: the roads ("roads", "simple", "slots") and, with `features` (the base map's rows as the worker's SQL
/// writes them, `read::read_feature_table`), the base map ("ov<i>"). `look`: look.json (the resolved look); `table`: the roads (roadstyle-io reads them from the
/// GeoParquet of tools/make_spike_fixture.py or the worker's SQL); `planner`: the route planner's rows.
pub fn make_parts(table: RoadTable, look: &Look, features: Option<FeatureTable>, planner: Option<Vec<Row>>, name: Option<String>) -> Result<Parts, Error> {
    if table.len() > MAX_ROADS {
        return Err(Error::Limit { what: Limit::Roads, found: table.len(), max: MAX_ROADS });
    }
    let roles = roles_of(&table, &look.map.columns)?;
    let mut warnings = Vec::new();
    let levels = compute_levels(&table, &roles, &look.map, look.road.head_m, &mut warnings)?;
    let mut parts = style::style_parts(table, roles, levels, look, features, planner, name, None)?;
    parts.warnings.splice(0..0, warnings);
    Ok(parts)
}

/// The roles of the table's columns (roadstyle_model::Roles): the column keywords of render (highway_col, tunnel_col, ...), else the
/// contract names. The stages read a role's cell by its index and the layers write the table's own name: no column is renamed.
fn roles_of(table: &RoadTable, c: &roadstyle_look::options::Columns) -> Result<Roles, Error> {
    let l = c.levels.clone().unwrap_or_default();
    let given = [(Role::Class, Some(&c.class)), (Role::Tunnel, c.tunnel.as_ref()), (Role::Bridge, c.bridge.as_ref()), (Role::Layer, c.layer.as_ref()),
                 (Role::EdgeId, c.edge_id.as_ref()), (Role::CasingLevel, l.casing_level.as_ref()), (Role::FillLevel, l.fill_level.as_ref()),
                 (Role::CasingStart, l.casing_start.as_ref()), (Role::CasingEnd, l.casing_end.as_ref()), (Role::HeadStartM, l.head_start_m.as_ref()),
                 (Role::HeadEndM, l.head_end_m.as_ref()), (Role::CapStart, l.cap_start.as_ref()), (Role::CapEnd, l.cap_end.as_ref()),
                 (Role::Directed, c.directed.as_ref()), (Role::Driving, c.driving.as_ref())];
    Ok(Roles::resolve(table, &given.map(|(r, n)| (r, n.map(String::as_str))))?)
}

/// The parts of another palette of the same call (a view's palette, palettes.rs): the roads of `s` as they were before their marks
/// (their columns and roles, their levels solved), with the look `look` (the same keywords, another palette). No base map and no route
/// planner, as a page's views have none.
pub fn restyle(s: &sources::Styled, look: &Look) -> Result<sources::Styled, Error> {
    let r = &s.roads.roads;
    Ok(sources::Styled::new(style::style_parts(r.table.clone(), r.roles.clone(), r.solved.clone(), look, None, None, None, None)?))
}

/// `restyle` with the slots of `s` as they are (they read only each road's fill level: the level editor's redraw, when no fill level
/// changed).
pub fn restyle_same_fills(s: &sources::Styled, look: &Look) -> Result<sources::Styled, Error> {
    let r = &s.roads.roads;
    let slots = s.sources.iter().find_map(|(k, v)| match v { Src::Json(v) if k == "slots" => Some(v.clone()), _ => None });
    Ok(sources::Styled::new(style::style_parts(r.table.clone(), r.roles.clone(), r.solved.clone(), look, None, None, None, slots)?))
}

/// The style as one JSON text, with each source's GeoJSON in it (roadstyle's export_inline): stage 1 (`sources::Styled`), written.
pub fn inline_style(table: RoadTable, look: &Look, features: Option<FeatureTable>, planner: Option<Vec<Row>>, name: Option<String>) -> Result<String, Error> {
    let s = sources::Styled::new(make_parts(table, look, features, planner, name)?);
    let mut out = Vec::new();
    // the call's data_maxzoom and data_tolerance (keys of the writer): the look keeps them in `other` until the bindings give the mode
    s.write_style(&mut out, sources::SourceMode::inline_of(&look.other)).expect("a Vec takes every byte");
    Ok(String::from_utf8(out).expect("serde_json writes UTF-8"))
}

/// roadstyle.export._camera: the centre and the zoom that fit the roads' bounds in a 1024 x 768 px view, as the page's fitBounds.
fn camera(feats: &Roads) -> (Value, Value) {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for c in feats.iter().filter_map(|f| f.line()).flatten() {
        x0 = x0.min(c[0]);
        y0 = y0.min(c[1]);
        x1 = x1.max(c[0]);
        y1 = y1.max(c[1]);
    }
    let y = |lat: f64| (std::f64::consts::PI / 4.0 + lat.clamp(-85.0, 85.0).to_radians() / 2.0).tan().ln();
    let zx = (1024.0 / 256.0 * 360.0 / (x1 - x0).max(1e-9)).log2();
    let zy = (768.0 / 256.0 * 2.0 * std::f64::consts::PI / (y(y1) - y(y0)).max(1e-9)).log2();
    (json!([(x0 + x1) / 2.0, (y0 + y1) / 2.0]), json!(layers::round_to(zx.min(zy).clamp(0.0, 18.0), 2)))
}


fn source_features(source: &Value) -> &[Value] {
    source["data"]["features"].as_array().map_or(&[][..], |v| v.as_slice())
}

/// render's level step. The drawing positions come from, in this order: the columns that `casing_level_col` / `fill_level_col` name;
/// else the contract columns `casing_level` / `fill_level` of the input (duckOSM's stored levels: an input column of the name is the
/// level input); else `compute_levels(method="solve")` with its defaults, on the roads in their order. The keyword
/// `levels` (roads_sql.js makeRoads): "tags" computes them with the tags rule and "solve" with the solver, whatever the input has;
/// `{edge_hash, n_edges}` (edge_levels_meta) checks that the stored levels are for these edges. Computed, they are not written into the
/// table: they come back (casing_start, casing_level, casing_end, fill_level for each road), and the roads give them under the contract
/// names (`Roads::solved`). A user column with a contract name, when the levels are computed, goes to the output as
/// `__rs_kept_<name>` (`Roads::new`), with a warning. The roles name the columns (`roles_of`); the table does not change.
fn compute_levels(table: &RoadTable, roles: &Roles, m: &roadstyle_look::options::MapOptions, head_m: f64, warnings: &mut Vec<String>)
                  -> Result<Option<Vec<[i16; 4]>>, Error> {
    use roadstyle_look::options::Levels;
    if let Levels::Stored { edge_hash, n_edges } = &m.levels {
        let ids = (0..table.len()).map(|i| match roles.cell(table, Role::EdgeId, i).map(Cell::to_value) {
            Some(Value::Number(n)) => n.as_i64(),
            Some(Value::String(s)) => s.parse().ok(),
            _ => None,
        }).collect::<Option<Vec<i64>>>().ok_or_else(|| error::column("edge_id", "levels: an edge_id that is not a whole number"))?;
        if ids.len() as u64 != *n_edges || roadstyle_levels::edge_hash(&ids) != *edge_hash {
            return Err(error::data(format!("the edges are not the edges the stored levels were solved for ({} given, {n_edges} stored, or other \
                                edge_id values): run duckosm levels again", ids.len())));
        }
    }
    let (tags, forced) = (m.levels == Levels::Tags, matches!(m.levels, Levels::Tags | Levels::Solve));
    let contract = [Role::CasingLevel, Role::FillLevel].iter().any(|r| roles.col(*r).is_some());
    if m.levels == Levels::Given || (!forced && contract) {
        return Ok(None);
    }
    const COLUMNS: [Mark; 4] = [Mark::CasingStartColumn, Mark::CasingLevelColumn, Mark::CasingEndColumn, Mark::FillLevelColumn];
    let present: Vec<Mark> = COLUMNS.into_iter().filter(|m| table.col(m.name()).is_some()).collect();
    for m in present {
        warnings.push(format!("the column {} is not the levels (levels={}): it is kept as {}", m.name(), if tags { "tags" } else { "solve" },
                              road::kept(m.name())));
    }
    let name = |r: Role| roles.name(table, r).unwrap_or("");
    let edges = level_edges(table, [name(Role::Class), name(Role::Layer), name(Role::Bridge), name(Role::Tunnel), "junction", "", ""]);
    let method = if tags { roadstyle_levels::Method::Tags } else { roadstyle_levels::Method::Solve };
    let Some(levels) = roadstyle_levels::levels(&edges, &roadstyle_levels::Options { method, head_m, ..Default::default() })? else { return Ok(None) };
    // one row for each edge, in the edges' order (the edge id is the row)
    if levels.rows.len() != table.len() || levels.rows.iter().enumerate().any(|(i, r)| r.edge_id != i as i64) {
        return Err(error::data(format!("compute_levels: {} rows for {} roads, not one for each road in its order", levels.rows.len(), table.len())));
    }
    let small = |v: i64| v.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
    Ok(Some(levels.rows.iter().map(|r| [r.casing_start, r.casing_level, r.casing_end, r.fill_level].map(small)).collect()))
}

/// render's export (export_inline, export_style: a style for an app with no road table): the map option `output.export`.
pub(crate) fn export(look: &Look) -> bool {
    look.map.output.export
}


/// for GeoJSON: a FeatureCollection as it is, a Feature in one, a geometry in a Feature with no properties.
fn boundary_fc(b: &Value) -> Option<Value> {
    match b["type"].as_str() {
        _ if b.is_null() || b == &Value::Bool(false) => None,
        Some("FeatureCollection") => Some(b.clone()),
        Some("Feature") => Some(json!({"type": "FeatureCollection", "features": [b]})),
        _ => Some(json!({"type": "FeatureCollection", "features": [{"type": "Feature", "properties": {}, "geometry": b}]})),
    }
}

/// The roads as the level solver reads them, in their order (the edge id is the row: compute_levels works on the frame's rows). `cols`:
/// the columns of the class, the layer, the bridge, the tunnel, the junction, the band and the order ("" for none). A value is the text
/// that the tag rules read (the yes rule and the whole part of the layer, on the values of the table).
pub fn level_edges(table: &RoadTable, cols: [&str; 7]) -> roadstyle_levels::LevelEdges {
    let [hw, layer, bridge, tunnel, junction, band, order] = cols;
    let text = |v: Option<Cell>| -> Option<String> {
        match v?.to_value() {
            Value::Null => None,
            Value::Bool(b) => Some(if b { "1" } else { "0" }.to_string()),
            Value::Number(n) => n.as_f64().filter(|x| !x.is_nan()).map(|_| n.to_string()),
            Value::String(s) => Some(s),
            other => Some(other.to_string()),
        }
    };
    let mut edges = roadstyle_levels::LevelEdges::default();
    for i in 0..table.len() {
        edges.add(0, roadstyle_levels::LevelEdge {
            edge_id: i as i64,
            tags: roadstyle_levels::LevelTags {
                highway: text(table.get(i, hw)).unwrap_or_default(),
                tunnel: text(table.get(i, tunnel)),
                bridge: text(table.get(i, bridge)),
                layer: text(table.get(i, layer)),
                junction: text(table.get(i, junction)),
                band: text(table.get(i, band)),
            }
            .into(),
            order: text(table.get(i, order)).and_then(|s| s.trim().parse::<f64>().ok()).filter(|x| !x.is_nan()),
            geometry: table.line(i).map_or_else(Vec::new, |c| c.iter().map(|p| (p[0], p[1])).collect()),
        });
    }
    edges
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two roads with whole-number columns of these names.
    fn table(names: &[&str]) -> RoadTable {
        let mut lines = table::Lines::default();
        lines.push(Some(&[[0.0, 0.0], [1.0, 0.0]]));
        lines.push(Some(&[[0.0, 1.0], [1.0, 1.0]]));
        let mut t = RoadTable::new(Vec::new(), Vec::new(), lines).unwrap();
        for (i, n) in names.iter().enumerate() {
            t.set_ints(n, vec![i as i64, 10 + i as i64]);
        }
        t
    }

    #[test]
    fn the_column_keywords_resolve_to_roles_and_rename_nothing() {
        let cols = |args: Value| roadstyle_look::options::MapOptions::from_args(&args).unwrap().0.columns;
        // highway_col "fclass": the class is fclass, and the table's own highway stays a column of its name
        let t = table(&["highway", "fclass"]);
        let r = roles_of(&t, &cols(json!({"highway_col": "fclass", "edge_id_col": ""}))).unwrap();
        assert_eq!((r.col(Role::Class), r.name(&t, Role::Class)), (Some(1), Some("fclass")));
        assert_eq!(t.names(), ["highway".to_string(), "fclass".to_string()], "no rename");
        // a keyword that names a column the roads do not have: an error with the nearest names (before: silently not used)
        let e = roles_of(&t, &cols(json!({"highway_col": "fclas"}))).unwrap_err();
        assert!(matches!(&e, Error::Model(roadstyle_model::Error::MissingColumn { column, nearest, .. }) if column == "fclas" && nearest[0] == "fclass"), "{e}");
    }
}
