# Changelog

All notable changes to **roadstyle** are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/) and this project adheres to
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- **A map that you build on a computer can have 400,000 roads, not 200,000.** The old limit was for the engine in the browser, which needs memory for each road. A page that Python or Rust builds gives the browser the finished tiles. Measured in Chrome with Toronto: 322,832 roads load in 8.3 s and take 2.5 GB. The engine in the browser keeps the limit of 200,000.

### Fixed

- **A street of many short roads stays on the map at low zoom.** Below the last zoom, the tiles left out each road under 1 px. In a network that is cut at each driveway (Portland, Oregon: 1 px at zoom 10 is 55 m, the middle road is 22 to 54 m), whole streets were gone or had large gaps. Now a road under 1 px stays when it goes from one pixel into the next, so the gaps are under 1 px.
- **The camera limit follows a style that comes later, again.** A JavaScript host page with `dashboard.boundary.limit: true` gets its boundary with `rs.setStyle`. Since 0.31.0 the limit read only `boundary.bounds`, which the page writer of roadstyle gives, so such a page had no limit. With no `bounds`, the limit is now the box of the style's own boundary.
- **`roadstyle snapshot` draws the map with Chromium 159 and later.** The program starts Chromium with no GPU, and these versions then have WebGL only with the flag `--enable-unsafe-swiftshader`. So the picture was white, with no warning. The program now gives the flag, as Playwright (and so `rs.snapshot`) does. Tests: `tests/test_snapshot_rust.py`.
- **The engine makes the same bytes on each Linux system.** Lengths came from the C library's `hypot`, and its last bit differs between two builds of glibc (Ubuntu 26.04 has a different one for new processors). In Tartu, 4 of 113,736 pieces differed by 1e-7 degrees or less. The engine now uses `sqrt`, which is exact on each system.

## [0.31.1] - 2026-12-14

### Fixed

- **Panoramax photos from a moving car now have arrows.** The viewer drew an arrow only to a photo at most 20 m away. A car that takes one photo every 2 seconds is 28 to 34 m from the next photo, so the page showed none. Each photo now also has an arrow to the photo that its sequence links to as `prev` and `next`, with no limit of distance. The left and right arrows keep the old rule. Design: `docs/design/panoramax_sequence_arrows.md`.

## [0.31.0] - 2026-12-07

### Removed

- **The live road width (`rs.setData(..., {widthBy, widthRange})`, the feature state `rs_w`).** No project used it. Every road layer's width and offset read the state, so MapLibre evaluated these large expressions again for each road with a colour state (every road on a coloured page) in each tile that it showed. On the Vancouver model page (139k roads), in Chrome, 14 zoom steps blocked the screen for 14.4 s, and one frame froze for up to 2 s. Without the state: 3.9 s, and 0.34 s. The colour (`colorBy`, `rs_c`) is as before. The tile buffer has no live factor now. Tests: `width_tests.rs`, `tests/test_stages.py`.

### Changed

- **The map no longer freezes while it puts the road colours into a new tile.** Three marked patches in roadstyle's copy of MapLibre: when a tile gets all the feature states, MapLibre walks the tile's own roads, not all the states of the source, and does not count them first. On the Vancouver model page (138,696 coloured roads), in Chrome, 14 zoom steps blocked the main thread for 1.85 s, not 6.6–6.9 s; the worst frozen frame is 0.2 s, not 0.5 s. The pixels are the same. Docs: [The patches in MapLibre](docs/rust/maplibre-patches.md). Test: `tests/test_maplibre_patches.py`.
- **A page opens at its area at once, and decodes its tiles in up to 4 workers.** The map started at zoom 13 and then moved to the area, so it loaded the tiles of the first view and did not use them. MapLibre also uses 1 worker outside Safari. On the Vancouver model page, in Chrome: the map is ready after 6.5 s, not 20.8 s.

### Added

- **Your own 3D buildings: `rs.Overlay(..., height_col=, base_col=)`.** An overlay of polygons with a height column becomes the page's own 3D buildings. The toolbox's buildings button shows them. While they show, the base map's 3D buildings are hidden, and the footprints and their clicks stay. With the 3D terrain on, they stand on the page's ground. Each feature must have a height of 0 m or more, else the page is not made (an error). For noise-map, so that the dashboard shows the blocks of its noise model (a building and its parts). Docs: [Your own 3D buildings](docs/guides/overlays.md#your-own-3d-buildings). Test: `tests/test_overlay_3d_browser.py`.
- **A heatmap of many small groups fits its box and names each group.** The gap between groups is a third of a column (2 to 8 px), so many groups do not take the columns' width, and the grid fits the box before it scrolls to the side (columns down to 3 px). The row-label column has the measured width of its labels; the name of `y` is over it. A tile of 8 px or more has a thin grey edge, so a pale class stays apart from a light card. With `group`, there are no column labels; each group has a line under its columns and its name, or the last part of its name (`NE` of `front · NE`), on one of two lines. Asked by noise-map (a façade of 27 places in 20 walls). Docs: [A chart](docs/guides/dashboard-parts.md#a-chart). Test: `tests/test_chart_browser.py`.
- **A heatmap chart: `rs.chart(el, {kind: "heatmap", x, y, z})` and the chart card.** A grid of cells: a column for each value of `x`, a row for each value of `y`, each cell coloured by the class of `z`. `breaks` and `colors` give the classes (the legend shows them); `group` puts the columns in groups with a gap and a name under each; `mark` puts a frame on a cell, a column or a row. A cell shows its value when it fits; the pointer shows the row, the column and the value; a click gives the row (`onPick`; in a card, `rs:chartpick`, and a frame on the cell). A grid wider than its box scrolls to the side, and the row labels stay. The cells are tiles with a small gap; the legend is one colour bar with the limits under it; a marked column or row has a light band and its label in a dark tag. For noise-map's façade (places along the walls by heights) and one place by hour. Docs: [A chart](docs/guides/dashboard-parts.md#a-chart). Tests: `tests/test_chart_browser.py`, `tests/test_chart_card_browser.py`, `dashboard.rs` (`a_chart_card_is_checked`).
- **The legend of a line or a bar chart is a filter.** With two or more series, a click on a series in the legend hides it, and a second click shows it. The series keep their colours, and the y axis fits the series that show. Test: `tests/test_chart_browser.py`.
- **`y_range` for a line or a bar chart.** `"data"` fits a line's y axis to the values, in place of an axis from 0 (sound levels of 40 to 75 dB were all at the top). `[lo, hi]` makes the axis cover at least `lo` to `hi`. A bar always starts at 0. Docs: [A chart](docs/guides/dashboard-parts.md#a-chart). Test: `tests/test_chart_browser.py`.
- **`rs.tools.disable(id, reason)` and `rs.tools.enable(id)`.** A tool stays in its place, greyed out, with the reason as its title; the hold stays when the tool reads its state again (the tool `buildings` after a new style) and when a new style makes the tool again. For a page that draws a thing itself (noise-map draws its own 3D buildings). `rs:toolchange` tells (`state`: `disable`, `enable`). Docs: [JavaScript](docs/reference/javascript.md). Test: `tests/test_tools_disable_browser.py`.
- **Buildings of a duckOSM base map: the id in the tiles, and colours by kind.** The tiles of the base map's buildings hold each building's `osm_id` (text, exact), so `rs:select` on a click and `rs.tooltip` on a hover have it at once; the page shows its own card. A base-map layer in `layers.yaml` can name more tile keys (`tile_keys`). In a theme, `features.areas.buildings.kinds` gives a colour to each building kind; the other kinds have the `fill` colour, and the tiles then hold `kind`. Docs: [Base-map themes](docs/reference/settings.md#base-map-themes), [JavaScript API](docs/reference/javascript.md). Test: `tests/test_buildings_kinds_browser.py`.
- **`boundary_limit=` takes the area.** `True` uses the area of `boundary=`, as before. You can also give the area itself: a `(west, south, east, north)` box, a shapely geometry, a GeoDataFrame (any CRS) or GeoJSON. The page writer gives its box to the dashboard (`dashboard.boundary.bounds`), so the limit needs no lookup of the area in the page (a tiled page has its boundary only in its tiles). `True` with no `boundary=` is an error. Docs: [parameters](docs/reference/parameters.md). Test: `tests/test_boundary_limit_browser.py`.

- **`lazy_overlays=True` makes the files of the hidden overlays one at a time, and `rs.Overlay(data=<a function>)` reads an overlay's data only then.** The page has a small stand-in of each hidden overlay; roadstyle then tiles one overlay at a time, writes its tiles and rows (`overlay_files` of the engine) and frees them before the next. Before, the page's engine held the data and the tiles of all of them at once (noise-map's page: above 8 GB). With a function as `data`, the page does not hold the data either; give `kind=`. Docs: [Read the data of each overlay only when its files are written](docs/guides/overlays.md#read-the-data-of-each-overlay-only-when-its-files-are-written). Test: `tests/test_overlay_tiles_browser.py`.
- **`rs.tooltip(label, fn)`: a hover tooltip that the page makes, for an overlay.** `fn(properties)` gives `{title, rows}`; the tooltip has the title in bold and one field on each line. For values that are in the page and not in the tiles. Docs: [JavaScript](docs/reference/javascript.md). Test: `tests/test_overlay_tiles_browser.py`.
- **`rs.slider` works by a click, and shows its steps.** A press on the track (mouse, pen or finger) moves the nearest handle to the step there and follows the pointer; `onChange` comes once, at the release. A slider of 12 steps or fewer has a mark and the `format` label of each step under the track, and a press on a label selects it (`ticks: false`: none). Docs: [A slider](docs/guides/dashboard-parts.md#a-slider). Tests: `tests/test_dashboard_parts2_browser.py`, `tests/test_dashboard_themes_browser.py`.
- **`rsSetRoads(on, {labels})`: hide the roads and keep the street names.** It hides or shows every layer of a road source (fill, casing, dashes, arrows, bridges, tunnels); `labels` (default true) keeps the names. `rs.getState()` has it as `roads: {on, labels}`, `rs.setState` sets it, and `rs:roadschange` tells. For a map where another layer (noise, for example) colours the streets. Docs: [JavaScript](docs/reference/javascript.md). Test: `tests/test_duckosm.py`.
- **`overlays_label=`: the label of the switch of the base map's layers.** A page keyword (render_edges, render_dashboard, duckosm.page). `rs.duckosm.page` gives "Base map layers"; other pages keep "Map layers". Docs: [parameters](docs/reference/parameters.md).
- **The data of hidden overlays in files next to the page: `lazy_overlays=True`.** The vector tiles and the rows of each overlay that starts hidden go into `rs-files/` next to the page (one PMTiles archive and one gzipped JSON file for each overlay, the name with a hash of the data). While the overlay shows, the map reads only the tiles of the view (HTTP range requests); the page reads the rows when the overlay first shows. `WebMap.save` writes the files, and `WebMap.files` gives them. On noise-map's page: 48.5 MB in 16.9 MB, first load 2.9 s in 1.9 s, a wall-height switch 0.57 s in 0.38 s. Docs: [Many hidden overlays](docs/guides/overlays.md#many-hidden-overlays-keep-their-data-out-of-the-page), [tiling](docs/design/tiling.md#overlays-in-files-2026-11-24). Test: `tests/test_overlay_tiles_browser.py`. The Python binding's `page_from` gives `(html, files)` in place of `html`.

- **Your own base-map theme.** `rs.duckosm.page(db, theme="noise")` reads `./themes/noise.yaml` (then `~/.config/roadstyle/themes/`), as a palette is read. With `extends: grey`, the file states only what it changes over that theme. `rs.duckosm.theme` reads it too. Docs: [Base-map themes](docs/reference/settings.md#base-map-themes). Tests: `basemap.rs` (`own_themes_extend_a_theme`) and `tests/test_duckosm.py`.

- **A nightly wheel** (`.github/workflows/nightly.yml`): each merge to main that changes the package puts a Linux x86_64 wheel, with the vehicles module in it, in the GitHub pre-release `nightly`, in place of the old one. Its version is `<version>+nightly.<run>`. Nothing goes to PyPI. How to install it: `docs/get-started.md`.

- **A SUMO run on a page from Python, with no build of your own** (`vehicles={"fcd": path, "net": path}`). A local file goes into the page: the FCD Parquet (`--fcd-output.geo true`) as a `data:` URL, `net.xml` and `routes` as their text. A URL stays a URL. With no `wasm`, the page gets roadstyle's vehicles module (in the package, about 5 MB in the page) and a play bar (play, pause, seek, speed). The release workflow builds the module (`rust/roadstyle-wasm/build_vehicles.sh`); in a source checkout, run that script. `rs.vehicles.load` takes `wasm_bin`, the bytes or the URL of the module's `.wasm` file (also in gzip). Test: `tests/test_vehicles.py` (the Monaco run of `roadstyle-sim`).

- **`roadstyle.duckosm.page` takes the keywords of `render_dashboard`.** A page with its own data can now use the full map of a duckOSM file: `overlays=[rs.Overlay(...)]`, `dashboard={"panel": {...}, "toolbar": {...}}`, `live_data=True`, `page_script=`, `boundary=`, `color_options=`, `minzoom=`, `include=` / `exclude=` and `palette=` / `profile=` / `settings=`. Before, an overlay gave "Object of type Overlay is not JSON serializable", and `dashboard` was `True` or `False` only. The page converts the keywords as `render_edges` does. Test: `tests/test_duckosm.py`.

### Changed

- **An overlay that starts hidden has its own tile source on a page with tiles.** Before, every overlay was a layer of the one `roads` source, and MapLibre's MLT reader decodes every layer of a tile: a hidden overlay was decoded at each pan and zoom. noise-map's page (63 hidden overlays) did 67 % more work in the tile worker than the page with no overlays. Now an overlay `ovN` with `visible=False` is the source `ovN` with its own archive in the page, inflated the first time the overlay shows; MapLibre asks for its tiles only while one of its layers shows. An overlay that shows at the start stays in `roads` (in its own source each tile is one more worker task). Click, hover, `rs:select`, `rsSetOverlay` and the JS API do not change; a host that reads the feature state of a hidden overlay names its source `ovN` (was `roads`). Docs: [Tiling](docs/design/tiling.md#one-source-for-each-hidden-overlay). Tests: `tests/test_overlay_tiles_browser.py`, `page_options.rs` (`each_hidden_overlay_with_tiles_has_its_own_source`).
- **A tab looks like a tab** (`rs-tabs`, in the panel and in the dock). The selected tab was a filled teal box with white text, so the tabs looked like buttons and like the two-way switch `rs-seg`. Now a tab is a text label on the row's line: the selected one has the accent color (weight 500) and a 2.5 px line under it, and the pointer gives the ink and a tint. The switch keeps its look. Options of a tab row, off by default: `data-icons` (an icon before each label, from `data-icon` or the tab's own `<svg>`), `data-icons="top"` (the icon over the label), `data-fill` (the tabs share the row's width) and `data-tint` (a tint behind the selected tab); `rs.tabs.use(nav, onChange, {icons, fill, tint})` sets them. Test: `test_the_options_of_a_tab_row`. Docs: `docs/guides/dashboard-parts.md`, `docs/design/dashboard_templates.md`.

### Fixed

- **The legend box of a page with its own colour modes shows no road classes.** A page that sets `rs.colorModes` paints the roads itself (`rsColor`), so the class list of the style was not the colours on the map. The legend box now shows only the live legend and the page's own rows (`rs.legend`), not the class list and not the legend of the style's active colour option. A page with no page colour modes is as before. Docs: [JavaScript](docs/reference/javascript.md). Test: `tests/test_live_days_browser.py`.
- **Zoom and pan after colours are cleared: no work for the old feature states.** MapLibre keeps an entry for each feature id that once had a feature state, also after `removeFeatureState`, and each new tile goes through all of them. The dashboard now removes the empty entries (a wrap of MapLibre's private `coalesceChanges`; a console warning when a MapLibre update removes it). On noise-map's page, after the Traffic tab's colours: 2,505 entries, 181-189 ms of each three zooms and a pan; now 0 ms. Docs: [tile speed](docs/design/tile_speed.md).
- **Zoom and pan on a page with many overlays: less work for the main thread.** MapLibre copies the whole global state into each data-driven paint expression of each tile that its worker sends, and the main thread unpacks each copy. The page had one global state `rs_ov_<i>` for each overlay, so on noise-map's page (1,224 overlays) each roads tile was about 87,000 objects. Now `rsColor(ids, color, overlay)` sets the feature state `rs_c` on the overlay's features, and the page has no global state for each overlay: about 15,000 objects for each roads tile, and the main-thread long tasks of a zoom out from 18 to 16 go from 220-240 ms to 0 ms. The measurement: `scripts/measure_tile_messages.py`. Docs: [tile speed](docs/design/tile_speed.md#the-global-state-in-each-tile-2026-11-25).
- **A hidden overlay shows each time that it is switched on (a regression of 0.30.0, PR 223).** When it hides, its layers leave the map, and their definitions keep the page's changes. A layer with no filter kept `filter: undefined`, which MapLibre refuses, so the overlay showed only the first time (noise-map: hour 08, 09, then 08 again gave an empty map). Test: `tests/test_overlay_tiles_browser.py`.
- **`lazy_overlays=True`: an overlay with no popup, click or tooltip reads no rows file when it shows.** Before, each such overlay (a noise surface of one hour) read its rows (50–170 KB) the first time that it showed, and no part of the page used them. The page now reads them at the first `rsQuery`, `rsGetProps` or `rsFocus` on that overlay; the call answers from the rows that the page has (none at first), and the new event `rs:overlayrows` tells when they are in. An overlay with a popup, a click or a tooltip reads its rows when it first shows, as before. Docs: [JavaScript](docs/reference/javascript.md), [overlays](docs/guides/overlays.md#many-hidden-overlays-keep-their-data-out-of-the-page). Test: `tests/test_overlay_tiles_browser.py`.
- **`lazy_overlays=True`: Chrome on Linux and macOS read the tiles of an overlay one after the other.** Chrome locks its HTTP cache for each URL, and all range reads of one PMTiles file have the same URL, so each tile waited for the one before it. The PMTiles reader turns the cache off for these reads only on Windows; the page now turns it off in every Chromium browser. On noise-map's page, a new hour (6 tiles, 80 ms delay) shows in 0.40–0.45 s, before 0.70–0.77 s. Test: `tests/test_overlay_tiles_browser.py`.
- **A building over a tunnel takes the hover and the click.** A tunnel is drawn under the ground, so an area on the ground over it (a building, a zone: an overlay under the roads) takes the hover box and the click there. Before, the tunnel took them, and its hover box covered the building's box. Outside such an area, the tunnel is a road to click as before. Test: `tests/test_building_pick_browser.py`.
- **In 3D, the hover and the click take the building that the pointer is on.** While the 3D buildings show, an overlay is picked on its 3D layer, which is drawn over the roads. Before, the pick used the building's ground outline: in a tilted view, the pointer on the upper part of a tall building took the building behind it. Test: `tests/test_building_pick_browser.py`.
- **A building with colours by kind lights up on hover again.** With a theme's `features.areas.buildings.kinds`, the kind `match` replaced the buildings' whole colour expression, with its hover and select `case` (it was inside a `coalesce`). The building did not take the hover or the select colour, flat or in 3D. Now the `match` goes in the place of the base colour. Test: `tests/test_building_hover_browser.py` (hover tooltip, hover colour and click on a building in one tile and one cut into pieces; flat and 3D, light and dark, with and without kinds).

- **A hidden overlay has no hover handler.** The dashboard bound the hover of every overlay's layers at the start, and MapLibre queries each layer with a handler at each mouse move: noise-map's page (4,883 handlers) took 4 s for one mouse move. Now an overlay's handlers are bound while it shows (`rsSetOverlay`) and taken away when it hides; one mouse move: 11 to 35 ms. Test: `tests/test_overlay_tiles_browser.py`.
- **The map does not freeze at the boundary's limit.** The move back into the limits (`boundary_limit`) started inside the `moveend` that a stopped move fires, and MapLibre's render loop then threw at each frame (a blank map that did not move again); a center a rounding outside the limits eased for ever. The move back now starts after the `moveend`, when the map is still, and a difference under 1e-7 degrees is no move. Test: `tests/test_overlay_tiles_browser.py`.
- **`lazy_overlays=True` also puts the page's own tiles in a file.** The roads', the base map's and the boundary's tiles go into `rs-files/roads-<hash>.pmtiles`, read by range requests (tiles gzipped one by one), as the overlays' files; the HTML has no archive. noise-map's page: see the measures of the pull request. Docs: [overlays](docs/guides/overlays.md), [parameters](docs/reference/parameters.md). Test: `tests/test_overlay_tiles_browser.py`.
- **A page of many hidden overlays pans and zooms as fast as one with none.** Each hidden overlay of the caller with a source of its own (a tiled page) is no longer in the starting style: its source and layers are in the page's options (`overlay_layers`), and `rsSetOverlay` adds them when the overlay shows (at their place in the layer order) and takes them away when it hides. A page's script can still change such a layer's paint, layout or filter while it is out (`map.setPaintProperty`): the change is in the layer when it shows. noise-map's page had 2,449 layers and 1,226 sources at the start, with 9 layers shown. Test: `tests/test_overlay_tiles_browser.py` (1,000 hidden overlays).
- **`boundary_limit=True` and `boundary_dim=True` work on a tiled page.** The dashboard read the boundary's shape from its GeoJSON source, and a tiled page has the boundary in its tiles only: the camera had no limit. The page now gives the shape (`boundary_shape` in the page's options). Test: `tests/test_overlay_tiles_browser.py`.
- **A page with large overlays needs less memory to build.** The overlays went from Python to the engine as Python dicts of each feature, one JSON text of all of them, and three more copies in the engine's options. Now each overlay is GeoJSON text made from its GeoDataFrame (`overlays.fc_text`), and the engine moves the data into its options (`MapOptions::with_overlays`). noise-map's page (102 hidden overlays, `lazy_overlays=True`): peak 6.0 GB in 3.8 GB, 21 s in 17 s; the page is the same. Tests: `options/tests.rs` (`with_overlays_moves_the_data...`), `tests/test_overlay_tiles_browser.py`.
- **A road with its fill off is two borders with an empty middle.** `rsSetRoadFill(false)` (and `road_fill=False`) took only the fill away: the casing under it, a wide solid line, stayed. Now the casing is drawn as its two borders around a gap of the fill's width (`line-gap-width`), so what is under the road shows. The engine gives the widths (`road_fill.outline`); the fill on is as before. Docs: [JavaScript](docs/reference/javascript.md). Test: `tests/test_overlay_tiles_browser.py`.
- **The switch of the base map's layers no longer turns off the page's own overlays.** `rsSetOverlays` and the one switch of the base-map box ("Map layers", now "Base map layers" on a duckOSM page) turn the base map's layers on and off. The page's own overlays (`rs.Overlay`) are not in it, and the legend box does not list them under it: a page gives them a row of its own with `rsAddTopRow`. A page with no base-map layer keeps its overlays in the switch. Docs: [JavaScript](docs/reference/javascript.md). Test: `tests/test_duckosm.py`.
- **`rsSetBasemap` with a key that is not on the page is an error** that lists the page's keys. Before, nothing changed and nothing said why. Test: `tests/test_duckosm.py`.
- **A click on an overlay item or a base-map feature showed `__rs_bbox`.** The popup and `rs:select` listed roadstyle's own key (the box of the row) as a field. Now `_ovProps` (`dashboard/overlays.js`) leaves out every key that starts with `__rs`. The road popup, the tooltip, the road card and `rsGetProps` already left them out. Test: `tests/test_overlay_internal_fields_browser.py`.
- **`roadstyle.duckosm.page(..., vehicles=...)` (the page of duckOSM's `net.map`) plays the run.** It took the option as it was, so the page had no vehicles module: "rs.vehicles.load: wasm is missing". Now both page writers make the option ready as `render_edges` does: the local files, roadstyle's vehicles module and the play bar.

## [0.30.0] - 2026-11-20

### Added

- **`rs.snapshot(..., controls=False)`** (and `roadstyle snapshot --no-controls`) takes a picture of the map only: the page hides the toolbox, the buttons and the panels before the screenshot, and keeps the attribution. A picture cannot use them. The default (`True`) takes the whole page, as before.
- **`street_view_mode=`** chooses the panel of the Street View window: `"linked"` (a real panorama, needs the key), `"classic"` (the keyless embed) or `None` (Linked with a key, else Classic, as before). The window bar has no *Linked | Classic* switch any more, and the browser no longer remembers a choice for it. `"linked"` without a key is an error. The Linked panel has no ◀ ▶ step buttons either (Google's own arrows are in the picture); `rsStreetViewStep` still works, and the other panels keep the buttons. The standalone `render_street_view` page keeps its switch.
- **`google_3d_selected=False` starts the Google 3D window without the built-in layer *Selected road*.** A dashboard that shows only its own `google_3d_layers` can now do this. The default is `True`, as before.
- **The Google 3D window has its own *Labels* button** in its header, so the window can show or hide Google's labels while the map keeps its labels. It starts from the page's Labels switch, and the window keeps its own choice after you click it.

### Changed

- **The Google 3D window's header has no *Imagery | Map* switch, and a narrow window keeps its header in one row.** Google's own round button at the top right of the map changes the view. A road above the ground gets a small bridge icon, as a road in a tunnel gets the tunnel icon. Under 440 px wide, the window shortens *Follow the map* to *Follow* and cuts the name of the road with "…", so all the buttons stay on one row.
- **The Google 3D window's header has no "heights: Mapzen" text.** The page's attribution box has the credit ("Ground heights: Mapzen, SRTM"), and now names the source of the page's own ground when the page has one (`rsGround`).
- **One 3D buildings button for every source.** The toolbox's buildings button now switches the buildings of a vector base map (OpenFreeMap), the buildings of the area (a map layer with a 3D layer) and the part `buildings` of a 3D scene (`scene_3d`). It is on while any source shows its buildings, and grey, with the reason in its title, when the page has none. The base-map box has no *3D buildings* row any more, the Layers box has no *Buildings 3D* row, and the scene has no *3D buildings* row: the button is the one switch. The *Opacity* slider of the box is now *3D buildings opacity*. The scene's buildings win over the base map's, as the area's own buildings do. The calls `rsBuildings`, `rsSetBuildings3D` and `rsScene3dKind("buildings", on)` are as before.
- **The Google 3D window shows a small tunnel icon, not a line of text.** For a road in a tunnel, the bar had the words "This road is in a tunnel: Google shows the surface above it". Now it has a small icon with the same words as its title.
- **The 3D bridge decks show from zoom 15** (`bridge_decks.flat_below`; it was 16). Below zoom 15 a bridge is still its flat line.
- **Street View: Panoramax has arrows over its picture, made as the Mapillary viewer makes them** (mapillary-js 4.1.2: the same chevron, the same layout and the same choice). At most four: forward, left, back and right. For each the best photo is taken (up to 20 m away, within 45° of that direction, looking about the way the photo looks, near 4 m, preferring the same sequence). They lie on a tilted disc at the bottom of the picture, turn with the picture and have a shadow. A click goes to that photo, looks the way of the move and puts the marker where the photo was taken. The images of these photos are loaded ahead, so a click shows at once. The photos around a photo that was opened from a dot are loaded as a box. The bar has no ◀ ▶ buttons for Panoramax, Mapillary and Linked any more: only the keyless Classic embed has them. Before, ◀ ▶ moved the spot 15 m along the selected road segment and showed the nearest photo within 30 m, which could be 20 to 30 m from the marker, jump between two sequences of the same drive, and get stuck at the end of a road segment. `rsStreetViewStep(m)` still moves 15 m, as before.

### Fixed

- **A MultiLineString item of `items=` is drawn again.** The engine gave the error "this engine draws LineString items only", so a lane page of lanestyle (its dashed lane lines, arrows, BUS and bike marks) did not open. Now each line of the item is one piece with the item's fields, id and draw rank: a pick or a hover lights the whole item one time, and the lines are drawn as they are, with no corner join between them.
- **Street View on Panoramax finds the photos near a road spot with a box, not with `place_position`.** At some places (Avenue du Port, Monaco) the `place_position` search of Panoramax answers no photo, although one is 3 m away, and the window said "No Panoramax photos within 30 m". The window now asks for the photos in a box of 30 m around the spot, as it already did for the arrows.
- **Street View on Panoramax and Mapillary shows the nearest photo that looks aside, with a note, when no photo looks along the road.** Before, the window said "No Panoramax photos within 30 m of this spot looking along the road" at places where the only photos look aside (the cars of Avenue du Port, Monaco, look 105° from the road). Now the window shows the nearest of them and says "This photo looks 105° aside from the road. No photo here looks along the road." over the picture.
- **The marker of Street View stays on the selected road when an arrow of Panoramax goes to a photo.** A photo's own position is a GPS fix, often 5 m or more beside the road (a phone, in a car), so the marker left the road and stood on the next lane. After a click on an arrow the marker is on the nearest point of the selected road when the photo is less than 15 m from it; the ring of the coverage stays on the photo. A photo that is farther keeps its own place.
- **The arrows of Panoramax no longer jump over photos for a camera that looks aside.** The arrows took photos within 30° of each of four steps. A camera that looks 120° from the road's direction put the next photo at 31° from the step, so it had no arrow and a photo 2 or 3 steps farther got it. The window now takes photos within 45° of a step, which leaves no gap between the four steps, and one photo gets one arrow.
- **A late Google panorama no longer draws over the viewer of another provider.** In the Street View window, a Google answer that came after the person had switched to Panoramax or Mapillary could show its panorama (or its embed) above their viewer. The window now drops that answer.
- **`rs.bridge_profile_from_urbanstyle` stops at a free end that is above the ground.** An axis that is more than 0.5 m high at a free end of the OSM bridge was set to 0 with a warning. The deck then dropped to the ground in a few metres (a grade of 43 % to 84 % on four chains of the Granville Bridge). Now the converter raises a `ValueError` that names every such node, its axis and its height, and the cause (the OSM bridge is shorter than the real one). An end that is 0.5 m or less high is on the ground and gets 0.

- **The end of a 3D bridge is on the ground.** A free end (a node with `kind: "ground"`) with a `z_m` above 0 is an error in `bridge_profile=` (it was a warning that said the deck ends in the air), the page cannot set it (`rsSetBridgeNode` throws, the number in the Height box is fixed), and `rs.bridge_profile_from_urbanstyle` gives a free end the height 0 and warns when the axis is more than 0.5 m high there. With the curve `design`, a straight grade steeper than the design grade is a warning.

### Added

- **3D scene: `scene_3d=` and the layer `dashboard/scene3d.js`** ([the guide](docs/guides/scene-3d.md), [the design](docs/design/scene_3d_tiles.md), `scene3d.rs`, `roadstyle-tiles` `pmtiles::read_info`, `data/crs.json`). A PMTiles archive of GLB tiles (SimReady's `<area>.page.pmtiles`) is drawn in the map as triangles, in one custom layer: the tiles of the view and one ring around them, converted from the archive's CRS (a UTM zone, SWEREF99 TM, L-EST97 or Web Mercator) to the map, lifted 0.6 m over the terrain mesh that would cover them. The archive's ground id must be the page's `ground` id (an error that names both). A row of the base-map box for the scene and one for each part; a click gives the primitive's `extras` (`rs:scene3dselect`). JS: `rsScene3d`, `rsScene3dKind`, `rsScene3dPick`, `rsScene3dStatus`, `rsScene3dProblems`, `rsScene3dVertices`.
- **A free end where the deck goes into a tunnel is a portal** (`nodes[].portal: true` in the bridge profile; `decks.rs`, `bridge_profile.rs`, `bridge_fill.rs`, `bridgemesh.js`). A road of level below 0 that starts at the free end of a bridge makes the node a portal. With `z_reference: "elevation"` the page does not compare a portal with the ground (the road enters the hill, so the ground is above the deck): the deck is drawn at its elevation. With the default `z_reference` nothing changes. The mark is optional in an input, and an input that gives it for a node that is not a portal is an error.
- **A bridge profile with heights as elevations** (`parameters.z_reference: "elevation"`; `bridge_profile.rs`, `bridge_fill.rs`, `decks.rs`, `bridgemesh.js`, `page_options.rs`). `z_m` of a node and of a point is then the elevation in the vertical datum of the profile's ground, and the page draws the deck at that elevation over its own ground, not at `z_m` over the level line between the ground at the two ends of the chain (which put a deck of real road heights 2 m to 4 m too high on a hillside, and made a cliff at its free end). It needs the curve `design`, an elevation for every node, the `ground.id` in the profile and a page with the same `ground`. A free end that is more than 1 m from the ground is an error: the bridges of that group are not drawn, the page shows a toast and `rsBridgeProblems()` returns the message. `rsBridgeGroups()[].zReference`; `rsSetBridgeNode` takes any number; `rsSetBridgeHeight` is an error. A profile with no `z_reference` is as before. The schema, `docs/reference/formats.md`, `docs/reference/javascript.md` and `docs/guides/bridge-profile.md` have it.

- **A bridge profile names its ground.** `ground` (`id`, `source`, `product`, `vertical_datum`) says which ground the heights are above. A page with a `ground` writes it into a profile that has none; a profile and a page with different ground ids are an error that names both ids; a profile on a ground, on a page with none, is a warning. `z_m` is metres above the area's ground (duckOSM's reference ground); the profile stores no elevation. [The guide](docs/guides/bridge-profile.md#the-ground).
- **`rs.bridge_profile_from_urbanstyle(edges, bridge)`: the heights of an urbanstyle bridge file as an input profile** (`src/roadstyle/urbanstyle_profile.py`, [the guide](docs/guides/bridge-profile.md#from-an-urbanstyle-profile)). An axis is a chain when they have the same OSM ways; the node heights and the grade points of the axes become the node heights and the interior points of the curve `design`. On the Granville Bridge 12 of 12 axes match. The sample is `docs/samples/bridge-profile/granville_urbanstyle_axes.json`.
- **The design rules and the curve `design` for the 3D bridge profile** (`roadstyle-engine` `bridge_curve.rs`, `bridge_fill.rs`, `decks.rs`). `bridge_profile={"parameters": {"height_rule": "design"}}` fills the junction heights with the design rules (the highest height that a grade of 5 % allows from the ground and from every height you give, not above the top that the clearance needs), gives each chain a top with a 0.5 % crest, and draws straight grades with parabolic vertical curves (`curve_m` at each interior point, from the design speed). `parameters.curve: "design"` alone draws the profile you give that way, with interior control points (`chains[].points`). The defaults are unchanged: no page changes unless the profile asks. New warnings: a curve shortened to fit, a level top, a low point, two decks that cross, a ground end that is raised. [The guide](docs/guides/bridge-profile.md#the-design-rules-and-the-curve-design).
- **A node height can be changed in the open page** (`rsSetBridgeNode(id, metres)`, `rsBridgeProfile()`, a number for each node in the Height box, Reset nodes, Copy profile). The chains that meet at the node are drawn again from the profile. `rsBridgeGroups()` has `nodesSet`.
- **A page with 3D bridges has its bridge profile, and the Height box lists the nodes.** The style writes the profile under `roadstyle:bridge_profile` every time (the keyword `bridge_profile_export` is gone: `rs.bridge_profile(edges)` does not need it), and the page gets it as the option `bridge_profile`. `rsBridgeGroups()` returns the `chains` and the `nodes` of each group. The Height box of a selected bridge lists its nodes with the height and the `source` of each. A group that you set to a new height shows the nodes at the same ratio.
- **The 3D bridge decks are made in two parts: today's rule writes a complete bridge profile, and the maker makes the pieces from a profile** (`roadstyle-engine` `decks.rs`, `bridge_profile.rs`, the keyword `bridge_profile=` (a dictionary or a JSON file), `rs.bridge_profile(edges)`; [The bridge profile](docs/guides/bridge-profile.md), [its format](docs/reference/formats.md#the-bridge-profile-planned)). A page with no profile of its own has the same decks as before (a test makes a style from the profile of today and requires identical decks). You can get the profile of a page, change the `z_m` of a node, the `top_m` or the `width_m` of a chain, and give it back. **The filler (Part 1) is built too (`bridge_fill.rs`):** `bridge_profile=` takes an input profile in which every value is optional (`{}` is the least). The engine finds the nodes and chains, keeps every value you give (a node is named by its position within 5 m, or by its `id`), fills the others with the rules of today, and writes the complete profile; an empty input gives the profile of today, and a complete profile gives itself. A page with no `bridge_profile=` has the empty input, so every page goes through the filler. `rs.bridge_profile(edges, given=None)` returns the complete profile of an input. A chain whose average grade is above the `design_grade` where an end has a height of yours is a warning. Interior control points and the curve `design` are not built: they are errors that say so. The sample `docs/samples/bridge-profile/granville_bridge_profile_today.json` is real output.
- **A page that explains how the height of a 3D bridge is calculated** ([How the height of a 3D bridge is calculated](docs/guides/bridge-height.md), `docs/img/bridge-height/make.py`). It gives the six steps of `decks.rs`: the bridges, the groups, the group height, the height at each node, the curve between the nodes and the terrain rule, with a figure that the engine makes, the format of the profile, and a real example (the Granville Bridge: 12 chains, with a figure and a table). The design note [The bridge profile: roadstyle and urbanstyle, and an edit step](docs/design/bridge_profile_edit.md) compares the profile with the one of urbanstyle and lists the places for an edit step. A guide page, [The bridge profile: input and output (planned)](docs/guides/bridge-profile.md), shows the planned format with sample files (`docs/samples/bridge-profile/`: the least input of 5 heights, the complete profile, the same profile in two colors (what a person gave and what the engine added), the roads of the Granville Bridge, and LiDAR heights for comparison), the two JSON Schemas of the format, and a reference section in [Inputs and outputs](docs/reference/formats.md#the-bridge-profile-planned). The design notes also hold two proposals, not built: an input profile that a person edits (the nodes of a group of bridges with a height for each, written by the engine; the Granville Bridge needs 5 heights), with a prototype, and [The height of a bridge from the design rules](docs/design/bridge_height_design.md) (clearance, design grade and vertical curves from the design speed, with a prototype). Tests pin the numbers. The guide [Bridges in 3D](docs/guides/style.md#bridges-in-3d) said that the mesh is not drawn on the 3D terrain; that was wrong since the deck stands on the terrain, and the sentence is changed.
- **The adapters of the four ways in one module, `dashboard/ways.js`** ([the guide](docs/guides/data-and-memory.md#the-four-ways-to-run-a-dashboard), [JavaScript](docs/reference/javascript.md)). `rsFilesAdapter(base)` is the adapter of way B: the files of `export_style(..., format="pmtiles")` at a URL (`style.json`, a tile of `roads.pmtiles`, and the rows from `props.json`, read one time). `rsEngineAdapter({tiler, sources})` is the adapter of way C: the WebAssembly engine in the page (the style and the tiles of the `Tiler`, the rows and the lines of the road table of `Sources`). `rsHttpAdapter` (way D) moved to the same module. In ways B and C the data dock's `query` and `schema` stay the host's. The module has no import, so a test in Node loads it. Tests: `test_the_files_adapter_reads_the_files_of_way_b`, and a step of `cross_language.mjs`.
- **The level editor and the 3D walls in way D** (`roadstyle-local`: `GET /road_table`, `GET /road_ends`, `POST /walls` and the `walls` tiles; `rs.request.table` and `rs.request.ends`). The editor's panel needs every row of the road table, so `levelEditPart` lends it the table of the page's adapter while it is open, on a page that keeps no road table (before, a click on a road in the editor of a way-D page selected nothing). The 3D walls by type are tiles of the program's map (`LiveTiles::set_walls`), as in the map worker of way C.

### Fixed
- **The examples of way C** (`docs/rust/browser.md`, the guide) gave the dashboard `engine.props`, which no code read any more: a click showed no fields. They use `rsEngineAdapter` now.
- **The base-map counter of PR 169 is `_bmAsked`**: its name `asked` was in the one scope of a one-file page and hid a page's own global of that name.
- **Way D redraws a road with new levels** (`POST /relevel`, `Local::relevel`, `Local::reopen_database`; [the guide](docs/guides/data-and-memory.md#way-d-the-engine-out-of-the-browser)). The program holds the map as `relevel::LiveTiles`, so the level editor of a host page (duckOSM's `duckosm studio`, card 8) redraws only the changed roads. `LiveTiles` now uses the look's tile keys (`tile_options_of`, the rules of `tiled_sources`), and a road file with no edge id makes a map that does not redraw (in place of an error). `LevelRow::of_json` reads the rows of a redraw (the WebAssembly map worker uses it too; an edge id as a text keeps its 64 bits). `roadstyle_serve::embedded` is public: a program with its own server serves the level editor's WebAssembly package. Test: `way_d_draws_a_road_again_with_new_levels`.
- **Way D takes the area's own data** (`roadstyle_local::Config`: `features` and `database`; [the guide](docs/guides/data-and-memory.md#way-d-the-engine-out-of-the-browser)). A program that uses the crate gives the base-map rows (the buildings and the other layers go in the tiles) and a `.duckdb` file (opened read only; its tables are tables of the queries and the schema, each in its own schema). The tiles of way D come from `tiled_sources`, the stage 2 of `tiled_of`, so the look's tile keys apply. The crate's feature `duckdb` (on by default) gives the queries, the schema and the frames: a program with no DuckDB inside (duckOSM's Python module) turns it off and keeps the style, the tiles, the rows and the lines. duckOSM's local page (`duckosm studio`) uses it. Test: `way_d_takes_a_duckdb_file_and_gives_the_tiles_of_tiled_of`.
- **Way D: `roadstyle local ROADS.parquet`, the engine as a program on 127.0.0.1** (the crate `roadstyle-local`, `roadstyle-serve` `Api`, `static/local/`, [CLI](docs/rust/cli.md#run-the-engine-as-a-local-program-way-d), [the guide](docs/guides/data-and-memory.md#way-d-the-engine-out-of-the-browser), [the design](docs/design/memory_budget.md), step 3 of the storage plan). The program answers the four requests of the dashboard at the addresses of `rsHttpAdapter`: the tiles, the rows and the lines of the roads from the engine, the queries and the window of frames from DuckDB (bundled, 1.10506.1) on Parquet files (`--table NAME=FILE`, `--frames FILE`). The page at `/local/` is the standard dashboard with no road table. The server is `roadstyle-serve`, with a new trait `Api` for a program's own addresses; the program has no rule of its own for a tile, a row or a line. `way_d_tiles.json` keeps a tile of way D equal to a tile of way C: `roadstyle-local/tests/local.rs` and `cross_language.mjs` (the wasm package) check the same size and hash. The program reads roads only (no base map, 3D or ground layer yet). Tests: `roadstyle-local/tests/local.rs`, `test_local_browser.py`.

- The base map's option `buildings_min_zoom`: the first zoom of the buildings (default: the theme's, 14 for liberty). A lower zoom puts the buildings into the tiles of that zoom too, so they are larger. duckOSM's build page uses 12.
- **A Height field in the Roads box for the selected 3D bridge** (`dashboard/roadsbox.js`, [Layout and toolbox](docs/guides/dashboard-layout.md#roads)). A click on a 3D deck selects its group of bridges, and the field under "3D bridges" shows the group's height in metres. A new number gives the whole group that height (`rsSetBridgeHeight`); Reset gives back the first one. The field is only there while a 3D bridge is selected and the bridges are 3D; a number below 0 is not taken. It is in both themes (the theme test has a step for it).
- **`bridge_height_col="name"`: the height of a group of bridges as a column of the roads** (`roadstyle-look` `bridges.height_col`, `roadstyle-engine` `decks.rs`, [parameters](docs/reference/parameters.md), [Bridges in 3D](docs/guides/style.md#bridges-in-3d)). A road with a value gives its whole group that height; a road with no value gives nothing. It is checked with `bridge_heights` as one: two heights in one group, a text or negative value, and a missing column are errors, and the values on roads that are not 3D bridges give one warning.
- **`bridge_heights={road id: metres}`: the height of a whole group of bridges, from the Rust engine** (`roadstyle-look` `bridges.heights`, `roadstyle-engine` `decks.rs`, [parameters](docs/reference/parameters.md), [Bridges in 3D](docs/guides/style.md#bridges-in-3d)). The id of any road of a group names it (the values of the edge id column; a Series is also taken). The engine gives the group that height and makes its ramps for it, so a tall height has long ramps and a bridge of a few metres still rises only as far as the grade lets it; the live `rsSetBridgeHeight` keeps the ramps of the first height. Two heights for one group, a negative height and an id that no road has are errors; the id of a road that is not a 3D bridge, and a height with `view_3d=False`, are warnings.
- **3D bridges are a sloped mesh, with a height for each group of bridges** (`dashboard/bridgemesh.js`, `roadstyle-engine` `decks.rs`, [Bridges in 3D](docs/guides/style.md#bridges-in-3d)). Before, a ramp was a stair, because a MapLibre extrusion has a flat top. Now a custom layer draws each deck as triangles: the top slopes from its start lift to its end lift, with two walls and a bottom, and the slab gets thin to nothing where it meets the ground. The extrusion layers stay in the map, invisible, for hover and click. The engine finds the groups (the bridge roads that touch through shared nodes, at any level) and gives each deck piece `__rs_group`, `__rs_lift0`, `__rs_lift1`, `__rs_full` and `__rs_thick`. A bridge group is higher when it is longer: `base_m` up to `grow_from_m` of length, `max_m` from `grow_to_m`, a line between (new keys of `bridges.decks`: `max_m 22`, `grow_from_m 60`, `grow_to_m 600`). The height of each node of a group is 0 at a free end and rises at one grade (`ramp_m` over `base_m`) with the distance to the nearest free end, up to the group's height; a chain is drawn between the heights of its two end nodes. So the chains that meet at a node have one height there, a bridge of a few metres rises only as far as the grade lets it (no wall), and a long bridge has long ramps. `rsSetBridgeHeight(groupOrRoad, metres)`, `rsBridgeHeight` and `rsBridgeGroups` set and read the height of a whole group. A click on a deck now gives Street View the road that the deck carries, and the Street View marker stands on the deck.
- **A "3D bridges" switch in the Roads box** (`rsSetBridges3D(on)`, the state `rs_bridges3d`, the event `rs:bridges3dchange`). Off, a bridge is the flat line at every zoom. The row is there only when the page has decks (`view_3d=True`).
- **Vehicles of a traffic microsimulation run on the map** (`rs.vehicles`, the page option `vehicles`, the look's `vehicles` section, the crate `roadstyle-sim`, `VehicleScene` in `roadstyle-wasm` with the feature `vehicles`; [the design](docs/design/vehicles_spec.md), phase P1). SUMO's FCD output (Parquet, `--fcd-output.geo true`) and the run's `net.xml` play as 3D boxes in their lanes: each vehicle moves along its lanes at the simulated speed, its middle half a length behind SUMO's front bumper, a lane change is a blend of the two lanes, a teleport is hidden and counted. `rs.vehicles` has `load`, `play`, `pause`, `seek`, `speed`, `time`, `count` and `report`; the events `rs:vehicleload` and `rs:vehicletime`. The colours (one for each kind, light and dark), each SUMO vClass's kind and default size (SUMO's) and the numbers of a run are the new `vehicles` section of the palettes and the profile. P1 draws on flat ground and has no follow camera. Host: nothing must change. Example: `examples/vehicles/`. Tests: `roadstyle-sim` (a SUMO run of Monaco), `test_render_web.py`.
- **A warning when the Rust extension is older than the checkout's files** (`roadstyle._assets.stale`). A page takes the dashboard's files (and the profiles, the palettes, the templates, MapLibre) from the extension `roadstyle._rust`, not from `rust/roadstyle-assets/files/`. An extension built before a pull or an edit gave a page with an old dashboard, and nothing told. Now the first file that a Python process of a source checkout reads compares the two, once, and warns with the number of files that differ or are missing, three of their names and the command to rebuild (`python rust/roadstyle-py/build.py`). An installed wheel has no source folder and compares nothing. Host: nothing must change. Tests: `test_assets_stale.py`.
- **`kinds` of the data dock can be a function, and `data.refreshKinds()`** (`dashboard/data/data_dock.js`, [Objects of a kind](docs/guides/data-dock.md#objects-of-a-kind), [the design](docs/design/dock_kinds_function.md)). A host that adds a table after the page has started (a layer that the person switches on, a build that finishes later) gave no kind for it, so its rows had no object and no card until a reload. `kinds` can now be a function `() => kinds`, sync or async. The dock calls it at start and before each new result picks its kind. `await data.refreshKinds()` reads it again and picks the owner of the current result again; if the same kind still owns the result, nothing is drawn again and the selected row stays. Host change: none, only move the version. An object as `kinds` works as before. Tests: `test_dock_kinds_browser.py`.
- **Reset puts back what Ask's `set_map` changed** (`dashboard/ask/ask_panel.js`, [Ask](docs/guides/ask.md#get_map-and-set_map), [The data dock](docs/guides/data-dock.md)). "Turn off the water and the waterways layers" worked, but Reset left the layers off, because Reset does not touch the page's layers. Ask now remembers the value before its first change since the last Reset, for each layer, the base map, the theme, the 3D view, the road fill and the tunnel look, and the event `rs:dockreset` puts them back. A value that the person changed by hand stays; the camera is not undone. Host: nothing must change. Tests: `test_ask_browser.py`.
- **The card of a road shows the clicked row of the table** (`dashboard/data/data_dock.js`, [The data dock](docs/guides/data-dock.md), [the design](docs/design/dock_kinds_table_views.md)). A click on a row of a result with `edge_id` (`lane_profile`, `route_edges`, `edge_levels`) lost the other columns of the row, for example `width_m`. The card now has the road and the section "This row" with every column of the clicked row as the table shows it, without the columns that the road card already shows with the same value. A click on the map has no section. Host: nothing must change. Tests: `test_data_dock_browser.py`.
- **A click on an object of a kind selects it; a row with no object has a card; `table.choose(match)`** (`dashboard/data/kinds.js`, `dock.js`, [Objects of a kind](docs/guides/data-dock.md#objects-of-a-kind), [the design](docs/design/dock_kinds_table_views.md), step 5). A click on a lit object of the data dock (a box of 6 px, so a thin line is easy to hit) selects it, opens its card and marks its row in the table, which scrolls to it. `rs.dock.table(...).choose((row, columns) => boolean)` marks and scrolls to a row, also in a table of more than 1000 rows. A click on a row that the kind has no object for (a row after the first 20 000 ids, an unknown id) opens the card with "no object found for this row"; before, nothing happened. The test draws 20 000 objects and records the times. Host: nothing must change. Tests: `test_dock_kinds_browser.py`.
- **`card(info)` in a kind of the data dock: sections and one action** (`dashboard/data/data_dock.js`, `dashboard.css`, [Objects of a kind](docs/guides/data-dock.md#objects-of-a-kind), [the design](docs/design/dock_kinds_table_views.md), step 4). The host sets the card of a row: the title, the chip, the rows, `sections` (`{title?, rows}`) and one `action` (`{label, note?, run(info)}`, a block with a button; a geometry that `run` returns is drawn with the object and the camera shows it, so "Show cell" needs no drawing code in the host). `card` can be async: the dock shows "Loading..." and then the sections, and a newer selection wins. A failure of the card or of the action shows in the card and in the console. The event `cardaction` tells the host. A kind with no `card` has the card of before. Host: nothing must change. Tests: `test_dock_kinds_browser.py`.
- **Parts with roles and composite keys in the kinds of the data dock; the look has a `dock` section** (`dashboard/data/kinds.js`, `roadstyle-look` `DockLook`, [Objects of a kind](docs/guides/data-dock.md#objects-of-a-kind), [the design](docs/design/dock_kinds_table_views.md), step 3). `geom` can be a list of parts `[{role, geom}]` (a turn: a `from` road, a `via` node, a `to` road), so one row is one object with several parts; the parts have the colours of their roles, the selected row keeps them over a select halo, and the camera shows all parts. `idColumns` can have an array of columns (a composite key). The colours are the new palette section `dock` (`result`, `selected`, `roles`, `role_series`, light and dark), in every palette, in the contract (`controls.dock`, the page option `dock`) and as `window.RS_DOCK`. The card shows a swatch for each role. A host that builds the options of `rsDashboard` by itself must pass `dock` to use kinds. Host: nothing must change for a page made by roadstyle; a kind with a single geometry draws as before. Tests: `test_dock_kinds_browser.py`, `test_dock_kinds_browser.py::test_every_palette_has_the_dock_colours`, `sections.rs`.
- **`geometryOf(ids, {column, signal})` in a kind of the data dock, and `geom: null`** (`dashboard/data/data_dock.js`, [Objects of a kind](docs/guides/data-dock.md#objects-of-a-kind), [the design](docs/design/dock_kinds_table_views.md), step 2). A host with h3-js can draw H3 cells that no SQL can build: the dock passes the distinct values of the id column (a BIGINT stays a `BigInt`, at most 20 000, in the order of the result) and takes `[{id, geom, ...facts}]`. An entry with `geom: null` is a known row with no shape; its card says so (`noShape` gives the reason). A kind has `geometryOf` or `geometryBy`, not both. The note of the table says "the map shows the first 20 000 ids" for `geometryOf` and "the map shows 20 000 objects" for `geometryBy`. Host: nothing must change; a kind with `geometryBy` works as before. Tests: `test_dock_kinds_browser.py`.
- **The data dock picks the kind of a result by coverage** (`dashboard/data/data_dock.js`, [Objects of a kind](docs/guides/data-dock.md#objects-of-a-kind), [the design](docs/design/dock_kinds_table_views.md), step 1). A name such as `osm_id` is in many tables, and the first kind with one matching row used to win. Now the dock asks each candidate kind for the first 200 distinct ids, and the kind with the most objects owns the result (a tie goes to the earlier kind). A kind can add `needs: [column, ...]` (columns that the result must also have). The note of the table says "Shown as Building (osm_id)" and "2 of 3 ids found"; the event `kind` carries the choice. A query of a kind that fails is reported with `console.error`, the event `kinderror` and the note, and no longer hidden. Host: nothing must change; a kind with `idColumns` and `geometryBy` works as before. Tests: `test_dock_kinds_browser.py`.
- **Objects of a kind in the data dock** (`dataDock({kinds})`, `dashboard/data/kinds.js`, [Objects of a kind](docs/guides/data-dock.md#objects-of-a-kind), [the design](docs/design/dock_kinds.md)). A result of nodes (or any kind that the host gives: `{label?, idColumns, geometryBy(sql, column)}`) lights its objects on the map in blue, a click on a row selects the object (a purple ring, the camera) and puts its facts and tags in the card, and Reset and the map switch remove them. The host says which columns are nodes or buildings and gives the SQL of their geometry. Buildings and a click on the map follow in the next PRs.
- **A Reset button in the data dock** (`data.reset()`, the event `reset` and the document event `rs:dockreset`, [The data dock](docs/guides/data-dock.md)). One click removes the colour layers, the focus, the lit roads, the selected road and its card, and empties the table; the SQL text stays. The button is the last icon of the SQL row, so it fits a phone. Ask's colour and focus layers are the dock's layers, so Reset removes them too.
- **Fixes of the two parts for a host with more than one area** ([Use it in the browser](docs/rust/browser.md)): `levelEditPart`'s `areaName` may be a function; each area has its own store and state, so two areas do not share `edits.csv`, and `saveLevels` gets the name of the area of that open. The stored levels are read at each open (they were cached for the life of the page); `part.reset()` forgets the areas. `designEditPart`'s `part.open(tab)` opens the panel on a tab. Host: nothing must change; a fixed `areaName` works as before. Tests: `test_level_editor_page.py`, `test_design_part_browser.py`.
- **The two parts take every option of `rs.sections.add` in `card`; the level part has `prepare()`, `part.state` and the event `opening`** ([Use it in the browser](docs/rust/browser.md)): `levelEditPart` and `designEditPart` pass `card` to `rs.sections.add`, so `card: {id, label, step, before}` makes a numbered card. `levelEditPart`'s `part.prepare()` (or `prepare: "idle"`) makes the area and the engine before the first open, so the open does not call `data.edges()` again; `part.state` is `closed`, `opening` or `open`. Host: nothing must change; the options are new. Tests: `test_level_editor_page.py`, `test_design_part_browser.py`.
- **`designEditPart`: the design editor as one card and a data adapter** (`dashboard/design/design_part.js`, [Edit the design of a map](docs/guides/design-panel.md)): the card with its line (the name, " (changed)", the `summary(value)` of the host tabs), the layout, the restore of the saved design, the save 800 ms after a change, the redraw (with `redrawReason()`), and the link to another card are the part's. The host gives `data` with `look`, `loadDesign`, `saveDesign`, `setLook` and `redraw`. `roadLayers` has the members `prefix` and `also`. duckOSM Studio had about 80 lines of glue for this. Host: nothing must change; the part is new (a host tab may have a new key `summary`). Test: `test_design_part_browser.py` (a Studio-shaped host).
- **`duckosmLevelsData`: the adapter of the level-edit part for a duckOSM file** (`roadstyle-wasm/levels_sql.js`, [Use it in the browser](docs/rust/browser.md)): `edges()`, `storedLevels()` and `saveLevels(files, {name})` on a duckdb-wasm connection, with the optional hooks `before` and `after`. duckOSM Studio had these functions of its own (`levelEdges`, `storedLevels`, `saveLevels`). Host: nothing must change; the file is new, and `package.json` exports it. Test: `test_duckosm_data_browser.py` (a real duckdb-wasm, skipped without the network).
- **`levelEditPart`: the level editor as one card and a data adapter** (`dashboard/editor/level_part.js`, [Use it in the browser](docs/rust/browser.md)): the card in the panel, its line of state, the store, the area, the busy veil, `maxRoads`, the redraw and the write-back are the part's. The host gives `data` with `edges`, `storedLevels`, `saveLevels`, `relevel` and `roadsStyle`. duckOSM Studio had about 180 lines of glue for this. Host: nothing must change; the part is new. Test: `test_level_editor_page.py` (a Studio-shaped host).
- **`roadLayers({map, dashboard, prefix, before, also})`** (`dashboard/roadlayers.js`, [Put the roads on your map](docs/rust/browser.md)): `show(style)`, `remove()` and `reloadTiles()` for the roads of a page on its map: the images, sources and layers with the prefix, the start values of the live state, and `dashboard.setStyle`. The design editor page and the level editor use it; duckOSM Studio had a copy of its own (`addRoadStyle`, `removeRoads`, `addImages`). Host: nothing must change; the helper is new (a host that uses it keeps only its own extra layers, in `after`). Test: `test_road_layers_browser.py`, `test_design_edit_browser.py`.
- **`ensureArea` and the option `area` of the level editor** ([Use it in the browser](docs/rust/browser.md)): a host gives `edges()` (its roads as GeoParquet bytes) and an edge hash; roadstyle makes the level area only when the hash is new, and again once when the browser lost the files. `levelEditor({area: {edges, edgeHash, idCol}})` does it inside the open; `editor.areaInfo` has the result. duckOSM Studio had this code of its own (`prepareArea`). Host: nothing must change; the option is new. Test: `test_level_editor_page.py`.
- **The level editor tells the host more** ([Use it in the browser](docs/rust/browser.md)): the event `"error"` (`{message, fatal: true}`) when its worker stops; `editor.dirty` (an Apply happened); `editor.exportFiles()` (the four files as texts); and at the open it calls `rsDeselect()` and removes the popups of the map. `caller(worker, onStop)` takes an optional `onStop` for the stop of a worker. duckOSM Studio had this glue of its own. Tests: `test_level_editor_page.py`.
- **`browserStore(key, name, {memoryFallback: true})` and `store.lostBytes()`** ([Use it in the browser](docs/rust/browser.md)): a file that the browser cannot keep (no private file system, a full storage) stays in memory for the page, with a warning in the console, and `lostBytes()` gives its size. Without the option, `save` is an error as before. duckOSM Studio had this code of its own. Test: `test_level_editor_page.py`.
- **Ask sets the theme** ([get_map and set_map](docs/guides/ask.md#get_map-and-set_map)): `get_map` reports `theme`, and `set_map` takes `theme: "light"` or `"dark"`. Before, "dark" came only from a dark base map, and "light" could not be done.
- **`data.showOnMap()`** ([The data dock](docs/guides/data-dock.md)): turns the dock's map switch on and gives `true` when it was off.

### Changed
- **One interface for the four requests of the dashboard: the adapter** (`dashboard/adapter.js`, `core.js` `RoadTable`, `data/data_dock.js`, [the design](docs/design/memory_budget.md), step 2 of the storage plan; [JavaScript](docs/reference/javascript.md)). A page gives the dashboard an object, the adapter, with the optional functions `tile`, `rows`, `lines`, `query`, `schema`, `frames` and `style` (the page option `adapter`, or `rs.setAdapter`). `rs.request` makes the requests, and a missing function is an error, never a default. A road that the road table has not got is asked from `rows`: a selection and a hover tooltip wait for it, and the rows that ask in one turn go in one request. `dataDock` takes `query` and `schema` from the adapter when the host gives none. `rsHttpAdapter(base)` is the adapter of way D: its addresses are in the design, and the program that answers them is the next step. Host: nothing must change. `window.RS_SIDE`, `linesOf`, the data dock's `query` and `schema`, `rsSetWalls` and `rs.roadLayers` work as before; a page with no adapter and no road table behaves as before. Tests: `test_adapter_browser.py`.
- **A one-file page keeps every layer in the embedded tile archive** (`tiled_page` in `page_options.rs`, `rows_file` in `lib.rs`, `dashboard/overlays.js`, `dashboard/core.js`, [Tiling](docs/design/tiling.md), [Memory](docs/design/memory_budget.md), step 1). Before, the archive had the roads only, and the base map, the boundary and every overlay were GeoJSON that MapLibre held whole. Now each one is a tile layer, and the page has no GeoJSON for them; only `decks` and `shadows` (the 3D bridge decks) stay GeoJSON until step 5. The tiles of an overlay have only the keys that the style reads, so the page holds the rows of each overlay (its properties and its box) as a gzip data URL, and `rsQuery`, `rsGetProps`, `rsFocus`, `rsHighlight` and the popup read them. urbanstyle's Monaco page: 34.7 MB to 19.1 MB, the tab 587 to 416 MiB; roadstyle's Monaco page: the tab 334 to 271 MiB with every layer on. The pictures are the same (0.09 % and 0.00 % of the pixels differ by more than 32 levels). Host: a page that reads an overlay through MapLibre (`map.getSource(...)._data`) must use `rsQuery` and `rsGetProps`; there is no GeoJSON in the source any more. `tiles=False` keeps the GeoJSON path. Tests: `test_overlay_tiles_browser.py`.
- **The 3D walls are tiles, and the page loads them only when they show** (`dashboard/walls.js`, `rust/roadstyle/src/walls.rs`, [memory budget](docs/design/memory_budget.md#the-3d-walls-measured-2026-11-10-done), [Edit the design](docs/guides/design-panel.md#the-3d-walls)). `rsSetWalls` also takes a function: it runs once, when **Walls by type** is on and the 3D buildings show. The function can give the vector source of roadstyle-wasm's new `LiveMap.setWalls(bytes)`: the map worker makes the wall strips and the roof slabs and cuts them into the tile layer `walls` (zoom 14 to the last zoom; `tile("walls", z, x, y)`), so the map holds only the tiles in view. Before, MapLibre kept all walls in one worker: Tartu 605 MiB, and Burnaby (350,670 walls) stopped the tab. A FeatureCollection works as before. New in `roadstyle-tiles`: `Tiles::add_polygons`. Tests: `walls::tests`.
- **No road popup while the Street View window is open** (`dashboard/streetview.js`, [Street View](docs/guides/street-view.md#the-floating-window)). A click on a road selects it and Street View shows it, with no popup over the map; the popup is back when the window closes. The window holds the popups with `rs.holdPopup("street-view", on)`. A page with `street_view=True` (a link in the popup) is as before. Test: `test_no_road_popup_while_street_view_is_open`.
- **The roads of the data dock's table are lit in blue** (`dashboard/data/data_dock.js`, [The data dock](docs/guides/data-dock.md)). They had the purple of select and hover, so a clicked row could not be seen among them. The light is `#2563eb` on a light map and `#5aa9f8` on a dark map, with no see-through. Hover and select stay purple.
- **Ask's map tools turn the dock's map switch on** when it is off (a colour, a focus or a move would not show), and the card says so.
- **A turning ring shows that Ask works**, before the step line of the card.
- **Ask's prompt: one kind of thing can be in several layers.** When the person names a kind (water), the agent changes every layer of that kind (ocean, water, waterways). In Monaco, "turn off the water" left the sea, which is the layer `ocean`.

### Fixed
- **A 3D bridge ramp no longer dips near a node** (`roadstyle-engine` `decks.rs`, [How the height of a 3D bridge is calculated](docs/guides/bridge-height.md)). The rounding of the curve was faded out over the last 15 % of a chain, also where the two ramps cross at an end of the chain (a node whose lift is what the ramp gives). Then it cut a dip of about 3 m into the first 10 m, and the slope was 39 % there. The rounding now has a width that lies inside the chain and is 0 where there is no crest, so the lift at a node stays exact. A bridge with a crest in the middle is the same as before.
- **A page with no data yet works with the standard dashboard** (`roadstyle::page` `page_html`, `static/web_template.html`, `dashboard/dashboard.css`, [The panel starts empty](docs/guides/dashboards.md#the-panel-starts-empty)). A host that adds its roads later (duckOSM Studio, `duckosm studio`) had three faults, and each page patched them. (1) A page with no roads showed the banner "0 road features". The page now knows that it has no roads (`camera.empty`) and has no banner. A page with roads has the same check as before. (2) The first view was 0, 0, because the box of no roads is not a number. It is now the world. (3) `label.rs-opt`, an option row, was in the small capitals of `#sb label`. The rule of `.rs-opt` now sets `text-transform` and `letter-spacing` back.
- **A long bridge on the 3D terrain had gaps, and a deck end could float over its road** (`dashboard/bridgemesh.js`, [Bridges in 3D](docs/guides/style.md#bridges-in-3d)). The ground height at the end of a chain came from `map.queryTerrainElevation`, which knows only the terrain tiles on the screen, so a chain that reached past the screen was not drawn. The page now reads the terrain's own tiles (the DEM of `ontop.dem`) with the map's own step, which gives the same height as the map to the last digit, and a tile that is late or fails is tried again, then named in the console. A deck is never drawn on the ground height 0. The engine gives each chain its end nodes (`__rs_enda`, `__rs_endb`), so chains that meet at a node read one height there.
- **A flat road on the 3D terrain stepped sideways while the terrain tiles loaded** (`data/basemaps.json` `ontop.dem.maxzoom` 15 to 13, [Layout and toolbox](docs/guides/dashboard-layout.md)). Neighbouring road tiles used terrain tiles of different detail until all of them were in, so a road showed steps of some metres. The ground heights (SRTM, about 30 m) have little detail above zoom 13, so the terrain tiles now stop at zoom 13: they are fewer and load sooner. On Monaco the heights at the ends of a bridge differ by 3 m or less from the old ones.
- **`data.refreshKinds()` closed the card of a kind with a composite key** (`dashboard/data/data_dock.js`, [the design](docs/design/dock_kinds_function.md)). The dock compared the id columns of the old and the new owner with `===`. For a composite key, such as `["from_edge", "to_edge"]`, the column is an array, and a host that builds its kinds again gives a new array each time, so the same kind looked like another kind. The dock now compares the column names. Host change: none, only move the version. Tests: `test_dock_kinds_browser.py`.
- **Street View, Classic: the frame loads on a page with COEP `require-corp`** (duckOSM Studio). The frame of Google's embed had no `credentialless`, so the browser blocked it (`ERR_BLOCKED_BY_RESPONSE`, "refused to connect"). The attribute is set now, in the window and in `street_view.html`. Other browsers ignore it, and a page with no COEP is not changed. Host: nothing must change. Test: `test_street_view_providers_browser.py`.
- **A new roads style forgets the highlight sets** (`dashboard/core.js`, [`rs.setStyle`](docs/reference/javascript.md)). The new style has new sources with no feature state, but the dashboard kept the rows of each set (`rsHighlight(ids, {set})`). The next `rsHighlight` of any set then lit the old rows again on the new roads. In duckOSM Studio, a road changed in the fixes editor came back amber when the data dock or Ask lit its result after a build. Now `rs.setStyle` clears the sets and the glow; a part sets its set again on the new roads. `rs.restyle` keeps them (the same tiles). Host: nothing must change. Test: `test_highlight_sets_browser.py::test_a_new_style_forgets_the_highlight_sets`.
- **Ask answers only the last message, and the history has one line of the tools of each earlier turn** (`dashboard/ask/ask_panel.js`, [Ask](docs/guides/ask.md)). With a real model (Haiku), "Turn off the water and the waterways layers" after a bar chart ran a query, drew the old chart again and said that the first reply was wrong: the history had only the user's text and the answer, so the model could not know what the tools did. The system prompt now says to answer only the last message (a map message needs `set_map` only) and not to repeat or comment on earlier work, and the answer of an earlier turn ends with `[tools: ...]` (for example `draw_chart bar by highway: ok`, `run_query failed: <message>`). Host: nothing must change. Tests: `test_ask_browser.py`.
- **The guard of the data dock and Ask lets a column called `use` pass** (`dashboard/data/guard.js`, [the guard](docs/design/ask_and_data_dock.md#the-read-only-guard)). `SELECT use FROM driving.lane_profile` was refused ("Found: USE"), but `use` is a real column of duckOSM's `lane_profile`. A refused word now passes when it is a name: after `SELECT`, a comma, `AS`, `WHERE`, `BY`, a dot, `AND`, `OR`, an operator and the like. A `USE` statement at the start, and a `DELETE`, `INSERT` or `UPDATE` after the `)` of a `WITH`, are still refused. Host: nothing must change. Tests: `test_data_dock_browser.py`.
- **Street View on Mapillary and Panoramax opens its viewer in a page that loads the dashboard as modules.** `streetview.js` called `_spOpen` but did not import it from `svproviders.js`. In roadstyle's own pages (one script) every name is global, so it worked. In a page that imports the modules (duckOSM Studio) the call threw a ReferenceError inside a promise, and the window stayed on "Looking for photos…". The import is added, and a test checks that every private name that a module takes from another module is imported.
- **Ask: the "AI service" card stays open after Save key**. It closed by itself 1.6 s after a good save. Now only Done closes it, and the key field shows that a key is saved. Host: nothing must change. Test: `test_ask_browser.py`.
- **A chart in a panel is not changed by the host's rule for icons** (`rs.chart`). A page rule such as `#sb svg {width: 18px; height: 18px; fill: none; stroke: currentColor}` made the chart in an Ask card 18 px wide, with outlined bars (duckOSM Studio, Kaveh). The drawing's own style now has its width, height, fill and stroke. `tests/test_ask_browser.py` has the page rule.
- **The hover and select state of an overlay uses the source of the rendered feature** (`overlays.js`, `select.js`). In duckOSM Studio the layers of all overlays draw one shared source (`rs-roads`, `rs-low` at low zoom, a source layer for each overlay), not a source named after the overlay, so `setFeatureState` got a source that does not exist and the hover did nothing. The reference is now `{source: f.source, sourceLayer: f.sourceLayer, id}`. Test: `test_overlay_vector_state_browser.py` has the Studio layout.
- **An overlay on a vector-tile source lights up on hover and shows the select look** (`overlays.js`). The feature state was set without the source layer, which MapLibre refuses for a vector source, and the ids repeat in the layers of one source, so the reference now has `{source, sourceLayer, id}`. Before, only a GeoJSON overlay (`duckosm edit`) worked; in duckOSM Studio the hover on a building did nothing, in 2D too. Also, a click on another feature closed the old popup, and the old popup then cleared the new selection: now only the popup of the selection clears it. Test: `test_overlay_vector_state_browser.py`.
- **The 3D layer of an overlay (`ov*-3d`, the 3D buildings) shows the hover and the select colour.** The extrusion covers the flat fill, but it had a fixed colour, so a hovered or selected building in 3D showed only a faint tint. It now has the same hover and select `case` as the flat fill layer. Found by the duckOSM fixes editor ("hover in the buildings tab does not work"). Test: `interaction.rs` (`the_buildings_entry_names_its_3d_layer`).
- **An editor frame's scrolled head row has no band** (`dashboard.css`): it gets only a shadow under its own line. In the dark theme, the title row's lighter band floated over Ask's answers.

## [0.29.0] - 2026-11-07

### Added
- **Claude in Ask, as a paid service** ([The services and the keys](docs/guides/ask.md#the-services-and-the-keys)): `Claude (paid)`, with the person's own key and credit, the default model `claude-sonnet-5-5`, and the last place in Auto's order. A provider can now send its own `headers` (Claude needs `anthropic-dangerous-direct-browser-access` from a browser page) and leave out `temperature` (`temperature: false`). The key form says "Get a key" for a paid service.
- **Ask's `examples` take groups** ([Ask](docs/guides/ask.md#the-options)): an item of `examples` is a string or a group `{title, items}`. A group is a small heading (small capitals, muted) above its questions, in the start list and in the **Examples ▴** list. Strings and groups can mix. The arrow keys skip the headings. A flat list of strings works as before. **Ask has general example groups by default** (Know the data, Find and count, Show on the map, Colour and focus, The map and the layers, Charts), with no name of a table or a column, so they fit any data; a host's own `examples` come after them, and `examples: {general: false, groups: [...]}` shows only the host's own. For duckOSM's 30 and more examples (Kaveh, 2026-11-07). Test: `test_ask_browser.py`.
- **Ask's Auto for the service and for the model** ([The services and the keys](docs/guides/ask.md#the-services-and-the-keys)): **Provider** Auto asks each service that has a key, in the order of the list; **Model** Auto asks the key's best models (at most 3). When one cannot answer (a free limit, no balance, a busy service, a refused model), Ask asks the next one at once, with no wait. Each answer card now names the service and the model that answered, and with Auto also those that could not answer and why.
- **Ask as a tab in the side panel** ([Ask](docs/guides/ask.md#the-options)): `askPanel({tab: "Map"})` puts a tab row `[Map | Ask]` under the panel's title. Ask opens as a tab, with no Back button and no Ask card. Without `tab`, Ask is a view with a Back button, as before.
- **Ask controls the map, and a page adds its own tools** ([Ask](docs/guides/ask.md#get_map-and-set_map)): the new tools `get_map` (the layers, the base maps, the 3D view, the road fill, the tunnel look and the camera now) and `set_map` (show or hide a layer, change the base map, the 3D view, the road fill, the tunnel look or the camera, through `rs.setState`; a name that does not exist is named in the answer). "Turn off the water", "satellite" and "zoom to Fontvieille" need no code in the page. The new option `askPanel({tools: [...]})` adds the page's own tools in the form of the built-in ones; a name that is in use is refused. New: `rs.basemaps()`. Test: `test_ask_browser.py`.
- **The data dock's table tells the page about a click on a row, and the page can fill the card** ([A row of your own](docs/guides/data-dock.md#a-row-of-your-own)): the event `row` (`columns`, `row`, `index`, `rowId`) comes for each click or Enter on a row; the row shows as selected (the tint and a bar) and a sort keeps it selected, because the table knows it by its values. `data.card({title, chip, rows, id})` fills the card as the card of an overlay item does, and `data.card(null)` closes it; the event `cardclose` comes when the close button, a new selection or a new result takes the card away. For a row of a result that is not a road (a node, a building, a wall), which duckOSM's Ask page draws itself. Kaveh, 2026-11-07: "each selecting from table must show that item on map also shows its info in card info in sql panel".
- **Six gaps of the dashboard parts that duckOSM Studio found** ([Dashboard parts](docs/guides/dashboard-parts.md), `docs/design/dashboard_parts_2.md`, "The gaps of 2026-11-07"): `rs.search(el, {end: button})` puts an icon button inside the field at its right end; `rs.number` has `disabled` and `disabled(on)` (the box and both buttons; `set()` does not switch them on again) and `snap: false` (a typed value stays, the buttons still step; the default stays `snap: true`); an empty `rs-status` line does not show; `rs.sections.add({step: 3})` and `rs.sections.done(id, on)` put a number and a check mark in a card's title row; `rs.mapBusy(text)` / `rs.mapBusy(null)` is a veil with a ring and a text pill over the free part of the map.
- **`rs.holdHover(key, on)` and `rs.holdSelectLook(key, on)`** (`dashboard/select.js`): a host tool that works on other objects holds the road hover (no road lights up, a click still selects), and a host that draws its own selection keeps `rs:select` with no select look on a road or an overlay item. For duckOSM's fixes editor (Kaveh, 2026-11-06). Test: `test_hold_hover_browser.py`.
- **The data dock's card shows an overlay item** ([The data dock](docs/guides/data-dock.md#a-row)): a click on a building or another overlay item shows its name, its fields and its id in the card. While the dock shows the card, `rs.holdPopup` holds every popup, of a road and of an overlay item; `rs.select(null)` also clears an overlay item's selection. For duckOSM's Ask page (Kaveh, 2026-11-07).
- **Dashboard parts 2** (`docs/design/dashboard_parts_2.md`, [Dashboard parts](docs/guides/dashboard-parts.md)): 24 parts that pages drew themselves before (duckOSM Studio, duckOSM's fixes editor), each live in the guide's gallery, in both themes and at phone width. With a function: `rs.days.range` (from a day to a day, a week, a month), `rs.hours.use` (a field that opens a list of the hours; one hour or From and To), `rs.slider` (one value or two handles), `rs.number` ("−" and "+"), `rs.colorPick` (a swatch, the palette, a hex field, and "More…", which opens the colour box of `colorpick.js`), `rs.search` (suggestions that the keys walk), `rs.drop` (a file drop zone), `rs.progress` and `rs.busy`, `rs.toast`, `rs.confirm` (in place of `confirm()`), `rs.menu` and `rs.menu.button` (an action menu), `rs.more` ("Show more"), `rs.toggle` (a button that stays pressed), `rs.sections.button` (an icon button in a card's title row) and `rs.panel.bar()` (a fixed bar at the bottom edge of the panel). With a class: `rs-switch`, `rs-status`, `rs-badge`, `rs-unsaved`, `rs-steps`, `rs-toolrow`, `rs-rows` (rows that a click selects, with `rs.tabs.use`), `rs-empty` (anywhere now), `sb-danger`, `rs-field-msg` with `aria-invalid` (a field's error or warning), a row of `rs-rows` with a select box in it, and a select box with the edge of a field in an editor frame. New tokens: `--rs-unsaved`, `--rs-danger-fill`, `--rs-accent-text`. The menu, the colour box and the search list follow the scroll rules of the panel. On a phone the day picker's field and buttons are 42 px high. Tests: `test_dashboard_parts2_browser.py`, and the new parts in `test_dashboard_themes_browser.py`, `test_dashboard_hover_browser.py` and `test_dashboard_scroll_browser.py`.
- **The 3D walls by type** (`dashboard/walls.js`, [Edit the design](docs/guides/design-panel.md#the-3d-walls)): `rsSetWalls(fc)` takes the walls of the page's buildings (a GeoJSON FeatureCollection: a wall line with its type, height, base and outward direction, and the roof polygons), and each wall shows over the 3D buildings in the color of its type (front, back, side, party wall, courtyard wall), with the roof in its own color. `rsSetWallStyle(s)` sets the switch and the colors. The design panel has the section **3D walls** in the Layers tab (`design.walls`; off by default; it draws no new map). roadstyle-wasm's new `buildingHeights(look, rows)` gives the height and the base of each building by the rule of the tiles (`features::building_heights`). The tiles do not change. Test: `building_heights_follow_the_looks_rule`.
- **`roadstyle design edit ROADS`: the design editor on its own page** ([Edit the design of a map](docs/guides/design-panel.md#the-design-editor-on-its-own-page)), as the level editor has `roadstyle levels edit`. The Rust program serves a page (`static/design_editor/`) with a map of one road file (GeoParquet, GeoJSON or Shapefile) and the design panel open in the standard dashboard. The engine makes the tiles in a worker, so a new look on the same tiles shows with no new map. Each change goes into the design file, by default `<roads name>.design.json` beside the roads (`--design NAME`). The server lets the page read only the roads file and the design file, and write only the design file (`roadstyle_serve::serve_files`); a path with `%XX` is decoded. Tests: `test_design_edit_browser.py`, the tests of roadstyle-serve.
- **The design panel's tab Bridges & tunnels.** Bridges: the casing colour, the casing width, the shadow (on or off, colour, opacity, blur), written into the look (`bridges.*`). Tunnels: the strength, the colour toward, the dash colours and the dash and gap, written into the look (`tunnels.*`) and painted at once with `rsSetTunnelStyle`. The Tunnels box and the tab show one state (`rs:tunnelchange`). A design file has `bridges` and `tunnels`; an older file gets the values of the look. Tests: `design_units.js`, `test_design_panel_browser.py`.
- **A colour picker** (`dashboard/colorpick.js`, [Dashboard parts](docs/guides/dashboard-parts.md#a-colour-picker)): each `<input type="color">` of the panel, of a section and of an editor frame gets a swatch button and a box in the look of the select list, in place of the browser's own picker: a square for the saturation and the lightness, a hue bar, the colour before and the new one, a hex field, the colours used last, and an eyedropper where the browser has one. The page's code keeps `value`, `disabled`, `input` and `change`. Escape puts the old colour back. Edit design and the query part use it. Test: `test_dashboard_colorpick_browser.py`.
- **Help, tabs and number tiles from Python** (`dashboard={"panel": {...}}`): `panel.help` puts the "?" in the panel's title, a section's `help` puts one in its card title, a section's `tabs` (`[{"id", "label", "html"}]`) is a tab row with panes, and `kpis` (`[{"title", "value", "sub", "color"}]`) is a row of number tiles. They need no `page_script`. Rust checks them (`Help`, `Tab`, `Kpi`). Test: `test_dashboard_sections_browser.py`.
- **The guide "Dashboard parts" is short**: one table of all the parts with a "From Python" column, one line and the code of each part, Python first, and the long text in a box that opens on a click.
- **The callout has a new look** (`rs-callout`): round corners, a light tint of its color and a round mark at the start ("i", or ✕ ! ✓ for a status; `--rs-mark` gives another). The bar at the left is gone. A page that set `border-left-color` on a callout sets `--rs-callout` now.
- **A disabled button looks disabled in the panel too**: main's rule for an editor frame and the dock (`:where(...) button:disabled`, no weight) covers the panel's own buttons (`#sb`).
- **Five dashboard parts for an editor frame** ([Dashboard parts](docs/guides/dashboard-parts.md)): a card (`rs-sec-box` with `rs-card-title`) now has its look in `rs.frame` too; the status colours `--rs-err`, `--rs-warn` and `--rs-ok` (light and dark) with the classes `err`, `warn` and `ok` on a callout, a chip or a count; a count in a tab (`rs-count`); a link button (`rs-link`); a slider that is 44 px high on a phone. Edit design uses them in place of its own copies (`.fsec`, `--rs-dz-bad`, `.link` and its slider rule), so its cards have the panel's card look. Tests: `test_editor_frame_browser.py`, `test_dashboard_themes_browser.py`.
- **The chart card, `part: "chart"`** (`dashboard/chartcard.js`, [A chart](docs/guides/dashboard-parts.md#a-chart)): a chart in the panel from Python, with no JavaScript: `{"id": "km", "label": "km by class", "part": "chart", "chart": {"kind": "bar", "x": "highway", "y": "length_m", "scale": 0.001}}`. The options are `kind`, `x`, `y`, `agg` (`sum`, `mean`, `min`, `max`, `count`), `scale`, `data`, `title`, `height` and `follow`. With no `data`, the chart reads the map's road table; with `data` (a DataFrame, a GeoDataFrame or a list of dicts), Python writes the rows into the page with the SQL type names, and an integer of 2^53 or more as text. A bar, a line or a pie joins the rows of each value of `x`; a number `x` with more than 40 values goes in ranges, as in the data dock. A click on a mark of the map's roads lights its roads (the highlight set `chart`); with `data`, a click sends the new event `rs:chartpick`. `follow: true` draws the chart again after a filter of the roads. Rust checks the options (`Part::Chart`, `ChartSpec`). New in `rs.chart`: `title: false`, `count` and `rs.chart.ranges` (the data dock uses it now). A pie with a legend of more than one line is smaller, so it stays in its box. The part "A chart" has a picture of each kind, made by `docs/img/charts/make.py`. Tests: `test_chart_card.py`, `test_chart_card_browser.py`.
- **Ask's tool `draw_chart`**: the agent draws a chart of its SQL in the data dock (bar, line, histogram, scatter or pie), and its answer card shows a small copy; **Show** brings both back. A bad spec goes back to the model as an error. Test: `test_ask_browser.py`.
- **Ask** (`dashboard/ask/ask_panel.js`, [Ask](docs/guides/ask.md)): an AI agent in the side panel, in roadstyle's editor frame. The person asks a question in words; the agent writes SQL, runs it through the data dock, and answers in 1 to 3 sentences. The answer's table (the query with roads that has the most rows) goes to the dock, and its roads light. The agent fixes a failed query, and it can colour roads, focus on roads and move the map (layers of the data dock). The person's own key of a free service (Google Gemini, Groq, Cerebras, Mistral, OpenRouter's free models: `dashboard/ask/providers.js`) stays in the browser and goes only in the header of a request to that service. The last allowed model call must answer (`tool_choice: "none"`); every error ends with a red line on the card. The data dock gives `idColumn`, `keyOf` and `roadsOf` for Ask, and `roads(sql)` refuses more than 100 000 roads. Test: `test_ask_browser.py`.
- **Charts: `rs.chart(el, spec)`** (`dashboard/chart.js`, [A chart](docs/guides/dashboard-parts.md#a-chart)): bar, line, histogram, scatter and pie in SVG, with 8 new chart colours `--rs-chart-1` … `--rs-chart-8` (checked for colour vision deficiency in both themes). A legend for two or more series, the values under the pointer, a click that gives the row, a title with the number of rows, compact axis ticks (2.5K), the value at the tip of each bar up to 15 bars, a soft wash under one line, and the other marks fade while one is under the pointer. A pie has at most 6 slices. The data dock has **Table | Chart** over the same result, with Kind, X, Y and an SVG download. Test: `test_chart_browser.py`.
- **The data dock** (`dashboard/data/data_dock.js`, [The data dock](docs/guides/data-dock.md)): one SQL line over a wide table of the result, in the bottom dock. The host gives `query(sql)` and `schema()`; roadstyle has no database. The read-only guard (`data/guard.js`) lets only one `SELECT` or `WITH` statement run. The roads of the result light (the highlight set `dock`), a row click selects its road, and a result of names finds its roads through the host's `roadsBy`. Over the row limit the note has the true count, CSV has all the rows and a sort covers all the rows. **Colour ▾** and **Focus ▾** keep the page's lasting map changes as layers, with a check box or a radio button, Fade / Hide and ✕. The page's own tables (`tables`, `load`) load before the first run. A DATE, a TIMESTAMP and a geometry show in a form that a person can read. Test: `test_data_dock_browser.py`.
- **`rs.fade(ids, {opacity})`**: every road that is not in the set at 0.18 of its opacity, with its arrows and names; `fade` in the state, event `rs:fadechange`.
- **`rs.dock.table({onRow})`**: the host's own row click.
- **The cards' edge (Kaveh's variant F).** A closed card that folds has a thin gray edge, the new token `--rs-card-edge` (3:1 or more on the card and on the panel in both themes); open, it has the accent ring in its place. A card that opens something (`open`) has no background and the same edge, and a light accent tint under the pointer; the current editors (Edit design, Edit levels, Edit OSM data) get this look with no change in their calls. New options of `rs.sections.add` for such a card: `icon` (`"edit"`, the pencil and the default; `"ask"`, a speech bubble with a question mark; or an `<svg>`) and `background: true` for such a card (the tint, with the same edge: one card that stands out, as Ask). The background is the only choice of a card's look; the edge is part of the standard. The edge is inside the card, so a closed card stays 44 px high. Test: `test_dashboard_cards_browser.py`.
- **The bottom dock, `rs.dock`** (`dashboard/dock.js`, [The bottom dock](docs/guides/dashboard-layout.md#the-bottom-dock)): a wide area under the map for a page's table, chart or list, a layout part as the panel and the windows are. `add`, `remove`, `open`, `close`, `show`, `note`, `height`, `list`, and the event `rs:dockchange`. On a desktop it has the edges of the map; the map (or, with the card look, the camera), the panel, the bar, the boxes of the toolbox and the floating windows end above it, and the grip sets its height (kept in the browser). On a phone it is a bottom sheet, one sheet at a time with the panel, Street View and Google 3D. **`rs.dock.table`**: the dock's table, with the header row and the first column in view, a 64-bit id exactly, a sort by a header click, a row click that selects the road, and only the rows in view over 1000 rows. Test: `test_dashboard_bottom_dock_browser.py`.
- **A fade at the top of a scroll area** while there is more above (`data-above`), in the panel's scroll protocol: the panel's body, a frame's body, a page's `rs-scroll` and the query part's list. A `rs-scroll` with a table has none, because its header row stays at the top. Kaveh: "the scroll does not fade at the top". Test: `test_dashboard_scroll_browser.py`.
- **`rs.frame({panel, title, back, tabs, head})`: the editor frame, a dashboard part** (`dashboard/frame.js`, [An editor in the panel](docs/guides/dashboard-parts.md#an-editor-in-the-panel)). It is the frame of an editor that uses the whole panel, as Edit design. In the host's standard panel it makes the title line with "← back", a head row with a line under it that does not scroll (roadstyle's tab row with `tabs`, the editor's own element with `head`, for example the tools of the Ask panel), one body that scrolls by the panel's scroll protocol (`rs-pbody`) and a bar under the body at the bottom edge of the panel, in the panel's color. While it is open, the host's title, body and **Collapse all** are hidden. It gives `root`, `top`, `head`, `body`, `bar`, `open(tab)`, `close()`, `isOpen()`, `tab(name)` and the events `back` and `tab`. A module page imports `editorFrame` from `dashboard/frame.js`. The classes are `rs-frame`, `rs-frame-title`, `rs-frame-back`, `rs-frame-head`, `rs-frame-body` and `rs-frame-bar`. Each `<select>` in the frame gets roadstyle's select box, also one that the editor adds later. On a phone, `open()` puts the sheet at its full height and `close()` gives back its old height, and the tab row is one row that scrolls sideways. Test: `test_editor_frame_browser.py` (the light and the dark theme, a desktop and 390 px; a frame with tabs, and a frame with a head row of its own and no tabs). Also the select boxes, the phone's tab row and the sheet (Kaveh's review).
- **One hover for the whole dashboard:** every control reacts under the pointer and on keyboard focus, in one of three looks. A control that is not filled gets the new token `--rs-hover-bg` (`--accent` at 12 %) behind it and its text in `--accent`. A filled control gets brighter. A link gets an underline. Before, there were 13 different looks, and 13 controls had no hover: the open tab, the chosen segment, a `<summary>`, a link in the panel or the help window, the help window's ✕, the roads box's "All" and "None", the chosen "Colour by" row and Settings segment, the chosen calendar day, and the Google 3D window's credit link. The panel's hide and show buttons have a hover now. A disabled button ("Latest" of the day picker) does not react any more. Keyboard focus has a 2 px accent ring. Test: `test_dashboard_hover_browser.py`, in both themes.
- **Highlight sets:** `rsHighlight(ids, {set, color, opacity})` lights the roads of a named set in its own colour, at the road's own width at every zoom. More than one set can be on. When a road is in two sets, the set that was set last wins, and the other colour comes back when that set clears. `rsHighlight([], {set})` clears one set. A bridge road lights its 3D deck too. `rsHighlight(ids)` without a set does not change. The event `rs:highlightchange` has `set` and `ids`. The road layer, its dash layer, `roads-highlight` and the bridge decks read the new feature states `rs_hl` (the colour) and `rs_hlo` (the opacity; none: the look's `selection.opacity`). The road layer's colour reads the states `select`, `hover` and `rs_hl` as `let` variables, so it stays in the tile budget. The style goldens changed only in the paint of these layers; the tiles are the same. Test: `test_highlight_sets_browser.py`.

### Changed
- **Ask's button Key is AI, and its form saves the service and the model at once**: the form's title is "AI service", and its button "‹ Back to chat" is **Done**, at the end of the form. a change shows "Ask uses Groq · qwen3.8-27b now." The button **Save** is **Save key**, and it shows only while a key is typed; **Clear** shows only when a key is saved.
- **Ask's card names only the model that answered, in its footer line** ("1 query · 20 rows · flint-v1.0"): the short name, without the service's part before `/` and without `:free`. The separate line with the service, the model and the failed tries is gone, because it took up to three rows.
- **Ask's Model is a select box** ([The services and the keys](docs/guides/ask.md#the-services-and-the-keys)): it lists the models that the saved key can use, without the models that do not chat, and a pick takes effect at once, with no Save. Before, it was a text box whose list showed only after Save.
- **Ask's services: Gemini, Groq, OpenRouter and Z.ai** ([The services and the keys](docs/guides/ask.md#the-services-and-the-keys)): Cerebras and Mistral are removed, because they gave no free key on 2026-11-07 (Cerebras: a trial credit with a card). Z.ai (GLM) is new, with only its free model `glm-4.5-flash` (a provider's new `free` list: Z.ai's own model list names only paid models). A page that needs Cerebras or Mistral gives them in the option `providers`.
- **The data dock's two icons swap places on the SQL line:** the download icon is before the line, and the tables icon (a database) is after **Run** (Kaveh, 2026-11-07: "that download button and tables button must be swap place"). The titles, the labels and the help text are the same; the help names the place of each icon.
- **The data dock's Light button is the map switch** ([The map switch](docs/guides/data-dock.md#the-map-switch)): the dashboard's on/off switch, **On** or **Off**, at the start of the map group. Off, the map shows its own colours: no light, the dock's Colour and Focus layers are hidden, and Colour and Focus are disabled. A host page follows it: the event `light` (`detail.on`) and `data.light()` tell whether the table is shown on the map now (the switch is on and the dock is open). Kaveh, 2026-11-07: "for off make them disable and on make them enable". **Tables** and **CSV** moved from the title row to the SQL line, as two icons: the download before it, the tables (a database) after Run (Kaveh: "they are unrelated to that row", "csv should change to just download icon").
- **The level editor has two tabs for changes: *Road ends* and *Stacking*.** *Road ends* is for one road: a click picks a road, a click on another road picks that one, and the panel shows the road's card with the caps and the head sliders. *Stacking* is for two roads (red and blue): the rules between them, the Add form and *Added now*, with no caps or heads on the cards. The editor opens in *Road ends*. Before, one *Edit* tab showed all of these parts at once. Test: `test_level_editor_page.py`.
- **The level editor uses the dashboard's editor frame and parts** (`rs.frame`): the tab row with counts, one body that scrolls, the apply bar at the bottom edge, the switches (`rs-seg`), the page cards, the buttons (`sb-primary`), the link buttons and the warnings (the callout `warn`). Its reds and oranges are the status colours, so they follow both themes. A host's script finds a tab by `#lv-tabs button[data-t=...]` as before.
- **The level editor's tabs are simple.** *Road ends*: the road's card (name, three fields, **More**) and a card for its two ends, one row each with the shape and the head slider, and the marks ● start and ■ end on the map. *Stacking*: each picked road is one short line, **Rules now** lists the rules of the pair in one list (found, earlier or today, with **switch off** or **delete**, and **switch off all** for a found stack), and **Add a rule** has one short sentence. *History*: the cards **Today**, **Earlier** and **Road ends** (the roads with their own head lengths or end shapes, with **reset**). *Issues*: three number tiles and one short row for each issue; a click shows the two roads on the map. A conflict of a new rule shows in the panel (with **Add anyway** and **Cancel**), not in the browser's box. The message after an action is the dashboard's callout (green or red). A waiting shape or head length shows at once, with an orange **waiting** mark until Apply. The help has the new words, with **Switch off** and **Conflict**.
- **edits.csv, heads.csv and caps.csv have a column `time`** (local `YYYY-MM-DD HH:MM`): when a rule was applied, and the last change of a road's heads or caps. The readers find the columns by name, so they ignore it; old rows have no time. History shows the time on each row.
- **The level editor adds rules from files** (History, **Add from files…**): the rows of an edits.csv, heads.csv or caps.csv go to the list of waiting changes, and Apply adds them to the area's files. A rule that the area has already, a row that names no road of this area, a crossing row and a value that is not right are skipped, and the message counts them by their reason. A row with no time gets the time of the Apply. History downloads edits.csv, heads.csv and caps.csv.
- **Edit design uses the editor frame.** The frame's CSS moved from the design panel's names (`.rs-dz`, `.rs-dz-title`, `.rs-dz-back`, `.rs-dz-body`, `.rs-dz-bar`) to the frame's names. The design panel keeps its own classes and its content CSS, and it looks the same: the screenshots before and after the change are equal, pixel for pixel (a desktop and a phone, both themes).

### Fixed
- **Ask's Gemini model is `gemini-3.8-flash`**: Google no longer gives `gemini-2.5-flash` to new users (HTTP 404, "no longer available to new users", 2026-11-07), so a new key failed with the old default.
- **A long select box list opens** (`dashboard/selectbox.js`): the list checked that its button was seen after it was in the page, before it had its place, so a long list of long names covered the button and closed itself at once (Ask's Model box with OpenRouter's or Gemini's models). The check is now made before the list is in the page.
- **Ask does not wait on an account with no money:** an HTTP 429 that says "insufficient balance" or "insufficient quota" (Z.ai, OpenAI) is a refusal (status 402), shown at once. Before, Ask waited 2 times as for a free limit.
- **`rs.holdHover` leaves the cursor to the host.** While the hover was held, roadstyle still wrote the cursor at each mouse move, so the "" took away the "pointer" that the host sets over its own objects (duckOSM's fixes editor, over a node dot). Now roadstyle writes nothing to the cursor while a key holds the hover (except "pointer" over an overlay item), and the pointer over a road goes when the hold begins. Test: `test_a_held_hover_leaves_the_cursor_to_the_host`.
- **Ask's "Examples" list scrolls** ([Ask](docs/guides/ask.md#what-the-person-sees)): a list of many examples was cut off at the top of the panel and did not scroll (Kaveh, 2026-11-07). The list is as high as the free space above the question box at most, scrolls inside with the panel's scroll rules (`.rs-ask-exlist` in `_PS_AREAS` and `dashboard.css`), and opens at the first example. The arrow keys walk the examples, and Escape closes the list. Tests: `test_ask_browser.py`, `test_dashboard_scroll_browser.py`.
- **The dock's table keeps its columns in place when the rows are sorted.** The widths were measured again at each sort, from a sample of 200 rows in the new order, so with more than 200 rows the columns got other widths and the table jumped (Kaveh, 2026-11-07: "sort column in sql table change location of columns a little and they jumps"). The widths are measured once for each result (`set`): a sort keeps the left edge and the width of every column. Test: `test_the_columns_keep_their_place_while_the_rows_are_sorted`.
- **The first view of a docked dashboard** (`layout="dock"`) puts the roads in the middle of the map. The room for the panel and the bar (`placement.js`, `freePad`) is now measured in the map's box: a panel beside the map covers nothing. Before, the docked panel was counted twice, so the roads were far to one side and the map was zoomed out. Test: `test_dashboard_templates_browser.py`.
- **The panel's controls on a host page.** The look of a plain button, a select box and a label in the panel moved from the dashboard template to `dashboard.css`, so a host page with its own panel (duckOSM Studio, duckosm edit) gets it and needs no copy. A disabled button, also a primary one, is dimmed. `.rs-sec-box` has its look in the whole panel and in an editor frame; a box in a card has the card's thin edge in place of a fill of the card's own colour. `.rs-qrow` and `.rs-qmore` use the theme's tokens: the fixed light grey line was near white on the dark panel (Kaveh: "the lines in dark theme ... too light"). In the dark theme, the panel's title row is a little lighter while the body is scrolled, with a lighter line and a deeper shadow: a black shadow did not show (Kaveh: "the fading part in light theme is much more better than dark theme"). `rsSetTheme` does not throw on a page with no map. Tests: `test_host_page_controls_browser.py`, `test_dashboard_sections_browser.py`.
- **Charts fit their box** (a reviewer, on the demo page and in duckOSM Studio). Horizontal bars get thinner to fit the height, down to a row of 12 px; only past that the box scrolls, with a thin scrollbar on a desktop and a fade at the bottom on a phone. Before, "Bar, two series" with 8 rows showed 4 groups in the dock, and 15 bars on a phone showed 3. An empty foot line takes no height. The chart draws again when its box changes its height. A pie is the largest circle beside or above its legend (before: about 90 px across in the wide, low dock). The axis titles of a scatter are outside the plot, clear of the ticks and the grid. A line has a value over each point when all of them fit (one line, at most 15 points), else none (before: only the last point). The x labels of a line are as many as fit, and stay inside the chart. In the data dock's Chart view, the chart takes the width of the side column while it shows only its hint. Test: `test_chart_browser.py`.
- **A box of the toolbox that is too tall scrolls.** `keepInside` cleared the box's `maxHeight` at each fit, so the browser set its scroll to the top, and each scroll (the class `rs-scrolling`) ran a fit. The box went back to its top at each turn of the wheel. It keeps its scroll now. Test: `test_dashboard_bottom_dock_browser.py`.

## [0.28.0] - 2026-11-05

### Added
- **The design panel is a dashboard part** (`dashboard/design/`, [Edit the design of a map](docs/guides/design-panel.md)): the duckOSM page's "Edit design" panel, moved into roadstyle so that any page with a dashboard can hold it. `designPanel({panel, look, setLook, redraw, ...})` draws into the host's standard panel, as the level editor does, with the tabs Theme, Roads, Text and Layers and the host's own tabs (the duckOSM page's Tiles). A new look goes through the host's `LiveMap.setLook` and `rs.restyle` when the tiles stay, else the host draws a new map. The ground, the layers and the road opacity are painted with roadstyle's own calls. The 33 ready themes are data (`design/themes.json`); `tests/test_design_themes.py` checks the ones that copy a roadstyle palette against its file. The design file is `roadstyle-design` and the themes file `roadstyle-themes`; the old `duckosm-*` files load too. Tests: `test_design_panel_browser.py` (the model's checks, the panel, a phone) and the panel in both themes in `test_dashboard_themes_browser.py`.
- **`buildings_opacity=`** (page keyword, default `None`) and an *Opacity* slider for the 3D buildings of a vector base map. `None` takes `ontop.buildings.opacity`, a new value in `data/basemaps.json` (`1`). The slider is in the base-map box under the *3D buildings* row and shows only while that row is on. Script API: `rsBuildingsOpacity(value)`, and the event `rs:buildingsopacitychange` (`opacity`). Test: `test_buildings_opacity_browser.py`.
- **`rs.restyle(style, {also, imagePrefix})`**: a new look on the same tiles in a page with a dashboard (the duckOSM page's `restyleRoads`, moved into the dashboard). **`rs.prefix`**, and the event **`rs:stylechange`** after each new style.

### Changed
- **The site has no design notes, audits, proposals or build guide.** `docs/design/` and `docs/rust/build.md` stay in the repository (`exclude_docs`). Links from public pages go to the file on GitHub.
- **An open card that folds shows as open:** a thin accent ring inside the card and an accent title. A folded card has neither. In both themes, the ring has at least 3:1 and the title at least 4.5:1 on the card (WCAG). The ring is a `box-shadow: inset`, so the card keeps its width and its 44 px when it folds. Test: `test_the_open_card_has_an_accent_ring_and_an_accent_title_and_keeps_its_size` (light, dark, phone; the size and the contrast of the ring and the title).

### Fixed
- **The design panel: a theme after a theme keeps its layers.** `rs.restyle` switches the layers of the old style again and sends their events before `rs:stylechange`. The panel took them as the person's switches, so Topo after Chalk became "custom" with the water hidden. Now the panel ignores the switch events while a new style or a new map comes in. The host's **Collapse all** button is hidden while the panel is open (it lay over the design name). The panel's `rs:sectionchange` has a `detail` (`{id: "design", state: "show"}`), as the events of `rs.sections` have. Test: `test_the_switch_events_of_a_new_style_are_not_the_persons_and_the_host_fold_button_hides`.
- **A road shows through the roof of a 3D building.** The 3D buildings of a vector base map had the opacity 0.8, so a road behind a building showed on its roof. The opacity is now `ontop.buildings.opacity` (`1`, solid) for every 3D layer: the layer that roadstyle makes and the style's own layer (OpenFreeMap Liberty). To see the roads behind the buildings, switch off the buildings or move the new slider.
- **The far 3D buildings are missing on a tilted map.** A tilted map loads its far tiles at a lower zoom, and the 3D layer started at zoom 14, so the far city had no buildings. Now every 3D layer starts at the lowest zoom of the flat building layer (OpenFreeMap: 13 for Liberty, 12 for Positron, Dark and Fiord), and the flat buildings stay on in 3D: where the 3D buildings stop, the flat buildings show.
- **`export_look` has the colours of the map.** It read the palette of `active.palette` ("amber" in the default look), but the map draws with the class styles (`roads.styles`: the look's palette with the colours of a design, a link class with its own entry). Now `export_look` reads the class styles, as the map does. A class's dash (`steps`) is on its fill. The casings and fills have the opacity of the map's road pieces (1, no `line-opacity`), and a casing has a flat end, as the map's pieces have where a road goes on. A round end of a casing lay over the fill of the next, lower edge. The duckOSM page's QGIS and kepler.gl exports use `export_look`. Tests: `look.rs` (`export_look_has_the_colours_of_the_map`), the case golden `export_look.json`.

## [0.27.1] - 2026-11-05

### Fixed
- **A select box on a card looks like a field.** It had no border and the card's own colour, so on a card it looked like a line of text (the duckOSM page's H3 level list). On a card it now has a thin border in the line colour, as a text field has.
- **No console warning for a building without a height** (a vector base map, OpenFreeMap Liberty): its 3D layer reads `["get", "render_height"]`, and a building without it is `null`: MapLibre drew it as 0 and warned "Expected value to be of type number, but found null instead" at each draw. The merged copy of the style (never OpenFreeMap's served layers) has `["coalesce", ["get", name], 0]`: the same picture, a clear console. The 3D layer that roadstyle makes for a style without one has it too.

### Added

- **The one-way arrows switch has its API again**: `rsSetArrows(on)`, `rsArrowsOn()`, `rsHasArrows()` (exports of `dashboard/arrows.js`) and the event `rs:arrowschange`. The merge of `editor-fast-open-0.27` kept the base-map box's own row and lost this API, and the duckOSM page uses it (its Design panel and the box show one state). The row of the box now uses the same functions and the same key (`rs-top:arrows`).

- **A card that opens something** (`rs.sections.add({..., open: fn})`): the card is one button. A click anywhere on it, or Enter on its title, runs `fn`, for a card whose only work is to open the page's own panel, editor or dialog. Its row has a pencil in place of the chevron and its background a light tint of the accent colour, and it never folds. **`note`** is one line of state under a card's title; `rs.sections.note(id, text)` changes it, and the typed option `dashboard.panel.sections` takes `note` too. Test: `test_dashboard_cards_browser.py`.
- **`terrain_tunnels=`** (page keyword, default `"fade"`) and `rsTerrainTunnels(mode)`: what a tunnel does while the 3D terrain is on. `"fade"` draws the tunnel's fill, gap and dashes at `ontop.terrain.tunnel_fade` (`0.25`), `"hide"` does not draw them, `"show"` leaves them. The engine's one road layer reads a new state, `rs_terrain_tunnel` (start `1`; only a style with tunnels uses it). A height for each edge cannot be drawn: MapLibre has no height for a line.
- **`terrain_exaggeration=`** (page keyword, default `None`): the height of the 3D terrain as a multiple of the DEM's (`2.0` doubles every hill). `None` takes `ontop.terrain.exaggeration` of `data/basemaps.json` (`1.0`).
- **Elevation on the map: Hillshade and 3D terrain** (dashboard): the base-map box has a *3D terrain* row next to *Hillshade*. The Hillshade is now drawn from the DEM of `data/basemaps.json` `ontop.dem` (Terrain Tiles on AWS, Terrarium PNGs, no key; the Google 3D window's ground heights read the same one) and not from Esri's tiles. `hillshade=True` and `terrain=True` start them on; the person's saved choice wins; `rsHillshade(on)` and `rsTerrain(on)` are the script API, and `rs:terrainchange` the event. A person's click on the terrain row tilts a flat map. With the terrain on, every layer lies on the DEM: a tunnel is drawn on the hill above it and a bridge on the valley under it (MapLibre has no height for a line); the roads are flat with the terrain off. New module `elevation.js`.
- **A "One-way arrows" switch in the base map box**, under *On top*, after Labels. It hides and shows the arrows of the one-way roads. It is on by default, and the box keeps the choice in this browser (`rs-top:arrows`). A page without arrows has no switch.
- **A day picker for a page: `rs.days.use(el, {days, value, label, onChange})`.** It builds a "Day" label, a field that shows the day and opens a calendar of the days with data, the day before and after, and "Latest". The field has a border, accent icons and an accent hover, so that a person sees that it can be chosen. While `onChange`'s promise runs, the field pulses; if it fails, the old day comes back with a note. Docs: [A day picker](docs/guides/dashboard-parts.md#a-day-picker).
- **A page can add a row to the base-map box**: `window.rsAddTopRow({id, label, get, set, available})` puts a check box of the page under *On top*. The event `rs:toprowschange` makes the box read the state again.

### Changed
- **A buffer headroom keeps the tiles when a look has wider roads** (`tiles.buffer_headroom`, none: 1; `docs/design/restyle_without_retile.md`, "The buffer headroom"). The tiles are cut with the strokes' buffer times the headroom, and `set_look` keeps them when the new look's strokes fit in that buffer; the road widths no longer count in the stage-1 key. `LiveTiles::with_buffers` cuts a map with given buffers (the guard test's reference), `LiveTiles::options` gives the tile rules. With a headroom of 1.35 the tiles of the duckOSM page are 4.3% larger on Burnaby, and 32 of its 33 themes keep the tiles. No change without a headroom.
- **`LiveMap.setLook(look, format?)` in the browser package** (`docs/design/restyle_without_retile.md`, phase 4): the new style when the map keeps its tiles, else `undefined`. With `map.setStyle(style, {diff: true})` the map requests no tile again and keeps its sources and the live colours of `rs.setData` and `rsColor` (`tests/test_set_look_browser.py`). How to use it: `docs/rust/browser.md`, "Change the look of a live map".
- **`LiveTiles::set_look(look)` changes the look of a live map with no new tile** (`docs/design/restyle_without_retile.md`, phase 3), when the new look makes the same tiles: the same stage-1 key (`relevel::stage1_key`, the look without its colours outside `map`, `data` and `overlays`) and the same tile rules with no larger buffer (`TileOptions::keeps_tiles`). It answers false and changes nothing otherwise. On Burnaby it takes about 0.1 s against about 2.3 s for a new map. `tests/set_look.rs` checks every tile and the style against a new map, also for random changes of the look.
- **A map can make its style for another look without a new stage 1** (`docs/design/restyle_without_retile.md`, phase 2). `LiveTiles::style_for(look)` and `roadstyle_engine::restyle_layers` make the layers, the contract, the state and the metadata from what stage 1 holds (`LookInputs`: the colour bake and the facts of the base-map layers); `style_parts` uses the same function. On Burnaby it takes about 0.1 s against about 3 s for a new map, and gives the same style text when the new look makes the same tiles (`tests/restyle.rs`). The legend's class swatch and place 0 of a colour table now come from the look. No output changed.
- **A colour reaches a road piece by its role, not by its value** (`docs/design/restyle_without_retile.md`, phase 1). A piece holds no class colour and no access colour: the road layer gives a piece with no colour of its own the palette's colour of its access kind (`__rs_access`), else its class's colour (by `__rs_ci`), and the casing is the class's. Only data colours (`color_by`, `color_table`, a colour option on a column) are places in the colour table, and that table no longer holds role colours. Before, with a colour option or an access column, every piece held the place of its colour in a table of the distinct colours, so a palette change changed the tiles (on a part of Monaco with the duckOSM page's options: 11 of 11 tiles). Now a look that changes only colours makes the same tile bytes (`tests/tile_roles.rs`), and `tests/tile_colour.rs` checks that each role colour is the colour of its road. The goldens changed only in the paint of `roads-simple` and `roads-simple-dash`, the pieces and the road table, which keeps no fill or casing that no layer reads.
- **The "?" of a card that folds is before the chevron.** `rs.help.button(rs.sections.get(id), ...)` put it after the chevron, at the end of the title row. Now the chevron is last. In a card that does not fold, the "?" is still at the right end.

## [0.27.0] - 2026-11-03

### Added
- **The card standard of the panel.** A section that folds is now one card: the section is the box, its title is a flat row with a chevron, and its body opens inside the same card. A closed card is 44 px high and as wide as all other cards. A plain card is `.rs-sec-box` with the new title row `.rs-card-title`. The space of the cards is three CSS variables: `--rs-card-gap` (12px), `--rs-card-pad` (14px) and `--rs-panel-bottom` (28px). Filled controls use `--accent-fill` (`#0E7F91`) with white text. Docs: [Cards: the panel standard](docs/guides/dashboard-panel.md#cards-the-panel-standard).
- **Every section with a `label` is a card, with or without a background, that folds or not.** The new section option `background: False` gives a card with no colour behind it and the same padding and title row. A section without a `label` is a block of the page's own HTML with no box, as wide as the cards, with the card gap above and below (it had no layout of its own, so its gap changed with its content). Docs: [Cards: the panel standard](docs/guides/dashboard-panel.md#cards-the-panel-standard).

### Changed
- **The Coverage button of the Street View window is an icon** (a map, with the tooltip "Coverage on the map"), right after the provider switch. The text button made the bar wrap in a 380 px window.
- A press on the icon of a button in a window's title bar started a drag of the window, so the click was lost. The window's drag now skips every control of the bar and what is inside it.
- The close button of the Street View and Google 3D windows went to the second row of the title bar when the pointer was on it. The CSS found the button by its `title`, and the tooltip code takes the `title` away on hover. The CSS now finds it by its class `rs-svw-x`.

### Fixed (card standard)
- The title row of a section that folds was drawn as a boxed button, because `#sb button` had a higher specificity than the title rules. The title rules now start with `#sb`.
- "Collapse all" was added after "hide the panel" in the title row, because the template wraps "hide the panel" in a span. It is now added before it.
- A page could not put a "?" (`rs.help.button`) in the title of a section that folds: the title was one button, and a "?" given the section went to the end of the card. Now `rs.help.button(rs.sections.get(id), ...)` puts the "?" at the right end of the title row, in the same place in every card, and a click on it does not fold the card. The "?" icon in a card was 22 px (the card's chart rule made every SVG as wide as the card); it is 16 px in every box.

### Changed (breaking)
- **A section's `label` makes it a card.** A section with a `label` and no `fold` had a small grey heading above the page's HTML, with no box. Now it is a card with the card's title row. A page that put its own `rs-sec-box` in such a section gets a card in a card: remove the `label`, or remove the page's box.
- **The dashboard's panel starts empty, and a page adds what it needs.** The panel had five built-in blocks (base map, colour by, legend,
  query, selected road), and a page took them away with `dashboard={"panel": {"hide": [...]}}`. Now the panel has only its frame (the
  title, the theme and the hide buttons). A section of `panel.sections` holds the page's own `html` or a part of roadstyle: `"query"` (the
  query box, with `text`, its start text, which is empty by default) or `"road_card"` (the selected road's fields, with `fields`). The
  same is `rs.sections.add({id, part, ...})` in JavaScript. `hide` is an error that says what to do. The ids `bm`, `co`, `sb-legend`, `q`,
  `tbl`, `count` and `detail` are gone. Docs: [Add to the panel](docs/guides/dashboard-panel.md).
- **The map of a dashboard has the defaults of a map page.** The template set `name="Roads dashboard"`, `basemap="blank"`,
  `road_popup=False` and its own `minzoom` table. It sets none of them now: the base map is `ofm_positron` (no key), a click opens the
  popup, and the classes have the profile's first zooms. A click on a road is the event `rs:select`: the popup, the road card, or both
  show it. For the card only, give `road_popup=False`. `data/host_options.json` has the same change.
- **`dashboard={"phone": ...}` is gone.** The page turns to its phone form by itself when the window is 700 px wide or less, on a phone
  or in a narrow desktop window, so there is nothing to choose. Giving `phone` is an error that says so.

### Fixed
- **Every part of the dashboard follows the dark theme.** Some parts used fixed colours, not the theme's tokens: the rows of the road card
  and of the docked read-out had a white line and a fixed grey key in the dark theme, the "on" state of the toolbox's buttons and switches was
  a white wash (and an old blue in the light theme), the popup's link was a fixed blue, a chip's text, an accent chip and the unchosen button of a two-way switch (`rs-seg`) were too faint, and a number tile in a colour of the page (`rs.kpi(..., color)`) was hard to read in the dark theme; the dark theme now mixes that colour with its text colour. They use the tokens
  now, and the accent for the "on" state. The tokens (`--bg`, `--ink`, `--mut`, `--line`, `--card`) are set for the whole page, so a box, a
  window and the popup get them too, and the light muted text is a little darker (`#6b7280`, 4.8:1 on white). The new test
  `tests/test_dashboard_themes_browser.py` opens each part in both themes and fails on a text under 4.5:1 or a light surface in the dark theme.
- **Every scroll area of the dashboard scrolls the same way as the panel.** The help window, the boxes of the toolbox, the panel's own select list
  and the query part's list had the browser's thick scrollbar, and their scroll went on to the map. They now have the panel's rules: a thin
  scrollbar that shows only while the pointer is over the area or while it scrolls, no scroll handed on, and, for an area inside a box, a fade at
  the bottom edge while there is more below. `tests/test_dashboard_scroll_browser.py` checks each area.
- **The command line sets the dashboard's options: `--dashboard JSON`** (with `--page dashboard`), for example the parts of its empty panel.
  The Rust program `roadstyle page` already took them as the keyword `--dashboard`. The help of `--page` said "query sidebar".
- **A wrong keyword or value says what to give.** `theme=` said "did you mean 'template'?"; it now says that a page starts light and that
  `page_script="rs.ready(() => rsSetTheme('dark'))"` starts it dark. A colour that is not a text (a MapLibre expression such as
  `["get", "c"]`) said "invalid type: sequence, expected a string"; it now says that a colour is a text and names `color_col=`.
- **The docs and the skill say `rs.ready(fn)`, not "wait for the event `rs:ready`".** The event fires once, so a listener added after it
  never ran. `page_script` runs before the page is ready, and the manual said the opposite.

## [0.26.3] - 2026-11-02

### Fixed
- **A tiled page has fewer arrows.** Its arrows repeat along the slots, one for each piece of a one-way road, so a view had dozens (Monaco,
  zoom 16.5: 85). The page now thins them as `export_style` does: below `main_below` only the main classes, only the odd slots (the names
  are on the even ones), and every 4th odd slot below zoom 17. An unnamed road keeps the arrow of its first slot. Monaco, zoom 16.5: 9.
  (One arrow on each road, as a page that is not tiled has, needs the roads whole: it stays for a later step.)
- **`duckosm.page(dashboard=False)` is the dashboard without a panel.** It was `template="map"` with the old dock frame (the MapLibre
  buttons, no toolbox). It is now `template="dashboard"` with `dashboard={"panel": None}`: the full-window map and the toolbox.
- **A duckOSM page draws its base map's textures and icons.** The engine writes them in `roadstyle:images`, but no roadstyle code added
  them to the map (only hosts did), so `roadstyle.duckosm.page` drew none. The dashboard now adds each image of the style that the map
  does not have yet, never in place of the host's, with an empty one at once for a layer that asks before the image has loaded (no
  "image not found" warning). A page gives them as the option `images`.
- **The two directions of a two-way road are two halves of the road at every zoom, so a colour on one direction does not hide the other.** Below zoom 15 the two lines of a twin pair lay on top of each other, and from zoom 15 to 17 they overlapped. A direction that `rsColor` painted is drawn over the other lines, so it covered its twin: at zoom 16 you saw a wide painted line and a thin sliver of the other direction. Now each line of a pair (the fill, the bridge shadow, the tunnel gap and dashes) is one half: half of the road wide, half of the road aside, side by side, and the two overlap by only `roads.split.overlap_px` (0.15, a new key of the profile) so no seam of the casing shows. From `offset_zoom` the halves go to the lanes of the profile (`offset_frac`, `width_frac`) as before, so zoom 17 and up do not change. A road that is not painted looks as it did (the pictures in `tests/data/twin_halves` are the proof). The piece property `__rs_pair` is now also on these other lines of a pair (the casing has it as before), and the width and offset expressions of `roads-simple` read it with `__rs_k`. The new `tests/test_twin_halves_browser.py` paints one direction and measures both widths at zoom 10, 12, 14 and 16 in both themes. A profile with `offset_frac` 0 (one centred line for each road) keeps the old rule. The page goldens and the pinned hashes are made again.
- **The coverage of Street View shows on any road, and shows which photo is open.** The dots are white with a ring in the provider's colour (orange for Panoramax, green for Mapillary), and the lines have a white edge; before, an orange dot on an orange road could not be seen. The ring of the open photo now also shows for the photo that the window finds for a road, not only for a photo that you open from a dot.
- **The header of the Street View window keeps the name of the road and the provider tabs.** In a window of 380 px, the three provider tabs, *Coverage*, the two arrows and the close button did not fit: the name of the road disappeared and the label *Panoramax* was cut. The header wraps now on a desktop, as it did on a phone (the name and the tabs in the first row, *Coverage* and the arrows in the second), and the close button stays at the top right.
- **The style of `export_style` and `export_inline` has no `let`.** The width table (a newer feature) wrote a `let` into the `line-width` of the road layers, and an app such as RustGIS cannot read `let`, so it drew the widths wrong. The export writes the long form now, with each `let` replaced by its value. The new keyword `keep_let=True` keeps the `let` for an app that can read it: the style is smaller (the `line-width` of the long form is 21 % longer). A page and its tiles are not changed. `tests/test_render.py` tested the removed `folium` and `lonboard` backends; it tests the error of a removed backend now.
- **The bar fits in a short or narrow window.** A bar at the left or right edge that was too short for its tools drew the last tools below its box, over the credits button. It now takes a second column (and a third). A bar along the top or the bottom was centered on the window and could cover the panel: it is now centered in the free part of the window and takes a second row when that part is too narrow. A box opens beside the whole bar, so it does not cover a second column or row. The credits box moves to the side of a bar that is in its way, and a box under a bar at the top is not taller than its room. The bar has no `overflow` rule. The phone form is not changed. In a tiny window the bar is never lower than two tools and keeps above the corner box (before, it was shorter than one tool under 172 px, and its tools were drawn outside it); the bar is tested down to a window height of 145 px. A box beside a bar at a side ends above the scale box and the credits button, and it is narrower when there is no room beside the bar.
- **A select list of the dashboard does not scroll when the pointer moves over it.** The list scrolled to the row under the pointer, so a row at the edge jumped away from the pointer. Only the arrow keys and the opening of the list scroll it now. An open list follows its button when the panel scrolls, and it closes when the panel hides the button (it was left in the air). A browser test is in `tests/test_selectbox_browser.py`.
- **The road arrows point along the road on a page with a vector base map.** The sprite of OpenFreeMap has an image `oneway` that points up. The arrow image of roadstyle had the same name, so the page took the base map's image, and a line placement turned it 90 degrees from the road: every arrow lay across its road, in both themes. The arrow image has a name of its own now, `rs-oneway` (Rust constant `layers::ARROW_IMAGE`, Python `_engine._ARROW_IMAGE`), in the arrow layers, in `roadstyle:images`, in the export's `sprite.json` and in the page script. A host page that adds the images of `roadstyle:images` by their id needs no change; a host that adds the image `oneway` by that fixed name must use `rs-oneway`. The browser test `tests/test_arrow_image_name.py` adds an up-pointing `oneway` image and checks that the arrow layer keeps its own image. The page goldens and the pinned hashes of `tests/style.rs` have the new name.
- **The 3D buildings of a dark vector base map are lighter than the ground.** The 3D layer copied the color of the flat buildings of the style, and in OpenFreeMap Dark and Fiord that color is as dark as the ground,
  so the shapes were not visible. A base map in `data/basemaps.json` can name `building_3d` now, and `ofm_dark` and `ofm_fiord` do. The light theme, the 2D view and the opacity do not change.

### Added
- **A dashboard manual in the docs, in three pages: [overview](docs/guides/dashboard-manual/index.md), [Python SDK](docs/guides/dashboard-manual/python.md) and [JavaScript](docs/guides/dashboard-manual/javascript.md).** The Python page has the call, the page keywords and every key of `dashboard=` with its default, and each example shows the page that it makes (`docs/build_maps.py` makes the maps from the page's own `python` blocks). The JavaScript page has a block for each part of `window.rs` and for each `rs:` event. The testbed map stays at the top of the screen, and each `javascript` block has a **Run** button that runs it on that map (`docs/maps/dashboard_testbed.html`, with a blank base map and no key). The test `tests/test_dashboard_manual.py` fails when a page does not name an option, a member or an event, and when a block throws an error. The option `pygments_lang_class` of `mkdocs.yml` is on, so the page can find its `javascript` blocks.
- The dashboards guide shows one picture of the dashboard, at full width, and it links to the manual. The picture of the phone form stays in Dashboard layout.

### Removed
- `dashboard_manual.html` (at the root and in `docs/guides/`). It was one hand-written HTML file that the docs site did not list. It called `rs.tools.enable`, `rs.tools.disable` and a four-argument `rs.tools.add`, which do not exist, and it gave `rs.setData` an object that the call does not accept. Its live demo pointed to a file that was not in the repository.

## [0.26.2] - 2026-10-30

### Fixed
- **The level editor draws its roads in the theme and the look of the page around it.** On a page with a dashboard the editor replaced the roads style of the map with its own, and it set the style's start state over the
  map's: the theme (`rs_theme`) went back to light, so the dark page showed a light map inside the editor, and the base map's layers (landcover, water, buildings) lost their switch and their entry in the legend box. A name of
  the state that the map has keeps its value now, and the dashboard keeps the overlays of the style it had. The new option `look` (the text of the page's saved look) gives the editor's roads the page's palette and
  sections; before, they had the default palette. The theme can be changed while the editor is open. The same code is the editor of `roadstyle levels edit`.
### Changed
- **Google 3D is on by default for a page with a toolbar** (the template `dashboard`): the button works at once and says it needs a key until one is saved in Settings. `google_3d=False` turns it off.

### Added
- **Street View beside Google: Panoramax and Mapillary.** The Street View window has a provider switch (`Google | Panoramax | Mapillary`, remembered in the browser). Panoramax (open data, no key) and Mapillary (a free client token that the person saves in Settings > Keys, or the page carries as `mapillary_token=`, default env `MAPILLARY_TOKEN`) show the photo nearest to the spot (within 50 m) in an embedded viewer (Photo Sphere Viewer, MapillaryJS; loaded from jsDelivr on first use; the map marker turns with the view), and follow every road selection and step like Google's. A **Coverage** button draws where the chosen provider has photos on the map (its vector tiles: lines for sequences, dots for single photos). The credit row of the chosen provider is in the attribution box. New module `dashboard/svproviders.js`; Linked mode stays Google's.
- The goldens of the Monaco page and of the page with views have the new size and hash (`rust_page.json`, `page_views.json`).

## [0.26.1] - 2026-10-30

### Added
- **The level editor has a help window.** A **?** button next to the editor's title opens the dashboard's own help window (`rs.help`) with short words (Simplified Technical English): what a level is, how to pick the red and the blue road, Order, Stack, Meet and "on top", the casing parts, Add to the list, Discard, Apply and solve, History and `edits.csv`, Issues, and "← Steps" with changes waiting. A dot of each colour shows road 1 and road 2. It works in both themes and on a phone, where the window is a sheet at the bottom. `rs.help.set` takes `anchor` (the element for the button), and `rs.help` has `get()` and `clear()`; the editor sets the host's own words again when it closes. The Esc listener of the window is on the page only while the window is open. The window ends with two links to this guide ("Edit the levels" and "Edit the levels in a dashboard"), which open in a new tab.
- The goldens of the Monaco page and of the page with views have the new size and hash (`rust_page.json`, `page_views.json`): the help window adds 1,095 bytes to every page.
- **A dashboard with no panel: `dashboard={"panel": None}`.** The page is a map with the toolbox and nothing else (it had the panel's HTML even then). `rs.help.set` puts its "i" button in the bar when there is no panel title for it.
- **Street View docked beside the map: `street_view="dock"`.** The window is a side of the page, not a floating window: it takes the right part of the screen (the lower 45 % on a phone), the map takes the rest, and a divider that the person drags sets the share (20 to 80 %, kept in the browser). The page has no panel and the bar is at the left, the map's own edge; `dashboard=` can give a panel and move the bar. The Street View button of the bar closes and opens the dock; the map gets the whole page when it is closed. `street_view="window"` is unchanged.
- **Several help buttons, one window.** `rs.help.button(el, {title, intro, terms, note, html, button})` puts a "?" button with its own words in `el`, and `rs.help.open({title, ...})` opens the window with words of its own (from a link or a key);
  `rs.help.set` stays the page's main words. One window, the look of the other windows, inside the screen on a phone.
- **Sections that fold, and one button for all.** `rs.sections.add({..., label, fold: true})` (typed: `fold` of a section of `dashboard.panel.sections`) makes the label a button with a chevron that hides the body, with the state kept in
  this browser. The panel's title row has "Collapse all" / "Expand all" (`#rs-fold-all`), which acts on the sections that fold and are shown (`rs.sections.foldAll`, `fold`, `folded`).

### Changed
- **The card behind the text starts at 70 %** (`--rs-a-card` 0.7); the bar and the boxes stay at 40 %. The settings box still moves each one.
- **One accent colour for the whole dashboard: the Sonocount teal.** `--accent` is `#0e7c8e` in the light theme (the logo's teal, a little darker so that a link is 4.6:1 on the panel's cards: the logo's own is 4.43:1) and a lighter teal of the same hue (`#42c2d7`, 8.5:1 on the dark panel) in the dark theme; `--accent-fill` is the logo teal `#0E7F91` of a
  filled control (a selected tab, a primary button, the mode and follow buttons of the Street View and Google 3D windows), with white text (4.71:1) in both themes. They are defined once, in `dashboard.css` (the panel's own
  `#1a6bd6` and `#5aa9f8` and the teal that two rules wrote in hex are gone, with every `var(--accent, #1a6bd6)` fallback), so the floating windows read it too (the token was only on the panel). The Google 3D selection
  takes the accent for its default colour. A page does not set its own accent any more.

### Fixed
- **A page that starts in the dark theme had the error "Style is not done loading".** The theme's base-map swap (the dark twin) ran before the style was loaded. It waits for the style now, with the theme's state `rs_theme`.
- **The corner box has the shape of the bar.** The box with the scale, the zoom number and the credits had square corners and its own look: its layer was made by two rules, and the later one (`border-radius: inherit`) put 0
  over the first, because the box itself had no radius. It has one rule now, as the bar: the border and the radius (10 px) on the box, the colour and the blur on a layer behind it, in the light and the dark theme and with
  the transparency setting. Its text is the type of the bar (`system-ui`), with tabular numbers for the zoom number, not a monospace font.
- **The tooltip box is not for a button with a text, and never covers the control.** The panel's "Build" button showed a box with "Build the networks of the area" over it. tip.js now shows its box for a tool of the bar
  and for a control with no text (an icon button); a button or a link with a text of its own shows none, and its `title` is its accessible description (`aria-description`). The box opens on the first side where it
  does not cover the control (the side that faces the map's center, then below, above, right, left). An icon button keeps its `aria-label`.
- **Every tool of the one-row bar of a phone is whole.** At 390 px the last tool (the credits) of ten was at 376-408 px, partly off the screen. A tool of one button now shrinks from 32 px to 26 px before the row scrolls, and the row has 4 px
  at each end, so the first and the last tool are whole when the row is at its end.

## [0.26.0] - 2026-10-30

### Added
- **The dark theme of a live style's layers.** The style holds a dark colour for each light colour of the base map's layers (land, parks, water, buildings, paved, parking, lines, points), for
  the casing of the roads and for the names and arrows, picked by the global state `rs_theme`: the dashboard's theme switch sets it, so a host with a dark base map (Fiord) is dark
  all over with no new style and no new tile. The dark colour is the light one turned by the profile's `dark` block (a lightness band and a saturation for each of `area`, `line`, `point`,
  `casing` and `label`); the fill of a road keeps its colour. The textures and the icons have dark twin images. The Monaco style grows by 16.5 KB (+18.8 %); a style that is not live is as before.
  Design: `docs/design/dark_theme.md`.
- **The command `roadstyle edges.gpkg` embeds the roads as tiles by default.** It wrote inline GeoJSON roads unless you gave `--tiles`, because it passed `tiles=False` itself. The default is now `tiles=True` as in `render_edges`; `--no-tiles` writes GeoJSON roads. The Rust program (`roadstyle page`) already had this default; its test now checks both cases.
- **The tile budget limits the bytes of the feature properties** (`property_bytes`, a new limit: it is not a raise of an old limit). For each view and tile layer, `rust/roadstyle-rs/tests/tile_budget.rs` adds up the bytes of the `tags` field of every feature in the largest tile. `tests/data/tile_budget.json` has the limit of each area (the measured number plus 2 %), and `scripts/tile_budget.py` can only lower it. A key added to the features fails the test (`a_key_added_to_the_tiles_is_over_the_property_budget`).
- **The bar folds** (`dashboard`): a fold button, first in the bar, folds it to one button (three lines); a tap opens it again, and the page keeps the choice in this browser (`rs-settings:toolbar-folded`).
- **The phone sheet has a button**: the grip is a 44 px strip with a down arrow (an up arrow when the sheet is closed) that goes one height down, and up from closed. The grip and its line follow the theme (they were white in the dark theme).
- **The first view fits into the free part of the window**: below the bar and above the sheet on a phone, beside the panel and the bar on a desktop (`window.rsFreePad`, called by the page's first `fitBounds`). It was a fixed 30 px, so the roads were half under the sheet or the panel.
- **A person's switch of the 3D buildings shows them**: on, the map is tilted to 55° if it is flat and zoomed in to 15 if it is below 14.5 (where the buildings start); off, it is flattened again if this switch tilted it. There is no 2D / 3D button by default, so the switch did nothing visible on a flat map. A script's `rsBuildings(on)` moves nothing.
- **`dashboard={"credits": [{"text": ..., "href": ...}]}`**: the credits of the page's own data, first in the credits list. The dashboard's default is "\u00a9 OpenStreetMap contributors" (the source of its roads, ODbL); `[]` leaves it out. It is not added again when the base map's list already names OpenStreetMap.
- **The legend of live data** writes each range and its number of roads apart: one column, the range at the left, the count at the right in a lighter colour, with aligned digits (an entry is `[range, colour, count]`).
- **`rs.classify`: discrete colour classes for roads, from data.** `classify(values, method="natural"|"quantile"|"equal"|"fixed", k, breaks=, pivot=, palette=, fmt=)` gives the cuts, the class labels and the colours (`.labels`, `.breaks`, `.colors`, `.option(column)` for `color_options`). Natural breaks are Fisher-Jenks, as in the JavaScript `rs.naturalBreaks`; a `pivot` is always one of the cuts; a missing value has its own grey class. Also `natural_breaks` and `ramp`.
- **A docs page, "Dashboard parts"**, lists the shared parts of a dashboard page and the rules (width, colours, themes, scroll, transparency).
- **`rs.ready(fn)`: start-up code of a page.** It runs `fn` now when the page is ready (`window.rsReady`), or when `rs:ready` comes. A page no longer writes `window.rsReady ? main() : addEventListener("rs:ready", main, {once: true})`.
- **Text boxes, chips and a dot in the panel.** A text `<input>` or `<textarea>` in the panel looks like its select and query box. `.rs-chip` is a small rounded label (`.accent` tints it with `--accent`), and `.rs-dot` is a colour mark before a word. A plain `<button>` and `button.sb-primary` were already styled; the guide says so.
- **Chart colours and `rs.svg`.** `--rs-chart-band`, `--rs-chart-band-line`, `--rs-chart-grid` and `--rs-chart-miss` have a light and a dark value, for the charts of a page. `rs.svg(parent, tag, attrs, text?)` makes one SVG element; a value that starts with `var(` goes to the style, because an SVG attribute does not read a variable. A chart with these two follows the theme with no code of its own (the event `rs:themechange` is for what is drawn on a canvas).
- **Cards, number tiles, a caption and a callout in the panel.** `rs.kpi(title, value, sub, color?)` is the HTML of one number tile for a `<div class="rs-kpis">` (a grid of three; `--rs-kpi-cols` changes it). `.rs-cap` is a small capital caption, and `.rs-callout` is the answer in one box with a coloured edge (`--rs-callout`). A card is the existing `.rs-sec-box`; it now styles an `h3` title and the muted description (`h3 + p`) after it, and fits an `svg` to its width.
- **`rs.tabs.use` and the classes `rs-tabs`, `rs-tab`, `rs-seg`: tabs and the two-way switch of a page.** The page writes the buttons (`data-tab` or `data-v`) and the panes beside them (`data-pane`); a click or an arrow key selects, the chosen button has `on` and `aria-selected`, and the panes show or hide. The selected one is in `--accent`, which a page can set. A page no longer writes its own tab code.
- **`rs-scroll` and `rs-table`: a scroll area and a table in the panel.** A list or table in a `<div class="rs-scroll">` gets the panel body's scroll protocol: a thin scrollbar that shows over the area or while it scrolls, a fade at the bottom edge while there is more, and no scroll handed on to the map or the body. Its height is `--rs-scroll-h` (default the smaller of 520 px and 60 % of the window). `<table class="rs-table">` in it keeps its header row, lines up the numbers and tints the row under the pointer; a sorted column has `data-sort="asc"` or `"desc"` on its `th`.
- **`rs.hover`: the hover box of a page.** `rs.hover.show(html, event)`, `hide()` and `on(node, html | fn)` show the words that a page puts near the pointer over its own chart or map layer. The box has the popup's look (the box token, the blur, the border) in both themes, flips at an edge and never takes the pointer. A page no longer writes its own hover box.
- **`rs.help`: the help window of a page.** `rs.help.set({title, intro, terms: [[term, text], ...], note})` puts an "i" button in the panel's title and keeps the window that it opens (`open`, `close`; Esc and the cross close it). The page gives the words and roadstyle gives the look: the card token, the blur and the border of the other floating windows, in both themes. A page no longer writes its own help window.
- **The tool `roads`** (after the base map button): the road filter in the bar. A box with a row for each road class (check box, colour, name, number of roads), All and None, and a click on a name shows only
  that class; Bridges, Tunnels and the access kinds when the data has them. It uses the filter calls of the page, so the map template's Roads box and this tool are one filter. A page with no road classes
  has the button greyed out. A style that comes later (`rs.setStyle`) gets its own classes.
- **`roadstyle levels make --boundary AREA.geojson`** keeps the edge of the area as `boundary.geojson` in the area folder. The level editor draws it as the dashboard's dashed boundary line.
- **The level editor has the dashboard's base-map box.** The editor's own map starts on the page's base style (Blank, as every dashboard) with the standard box: the base
  maps, "On top" (Hillshade, Labels, 3D buildings), and the dark twin that follows the theme. `host_options()` (and `data/host_options.json`) gives `style`, the base style that a
  page of roadstyle gets, so a host page makes its map from it and has no copy of the rule. `levelEditor({basemaps})` takes it (`host_options.json`) and is required for the
  editor's own map; the fixed OpenFreeMap Positron style is gone.
- **The level editor's picked roads and hover have their own colours**, not the palette's purple: road 1 is red and its hover a light red; road 2 is blue and its hover a light blue (the hover is in the colour of the road that the next click picks). The look gets two sentinel colours that the editor replaces in the road layers' paint (`highlight`). The "on top" and part rows keep inside the panel: a long road name ends with "…". The editor's tabs and choice rows are the dashboard's segmented control.
- **The editor's tabs scroll as the panel does.** A scroll box with the class `rs-pbody` (and `data-head`, the selector of its header, which has the class `rs-phead`) has the
  panel's scroll protocol: a thin scrollbar at the outer edge, a line under the header and a fade at the bottom.
- **`roadstyle levels edit AREA_DIR`**: the level editor from the Rust program, with no Python. It checks that the folder has `roads.parquet`, then serves the editor page
  (the standard dashboard: one panel, the bar, both themes, the phone sheet) and saves `edits.csv`, `heads.csv`, `caps.csv` and `levels.csv`. `roadstyle serve` is the same
  without the check. A new test (`tests/test_levels_edit_browser.py`) makes an area with the program and drives the page in Chromium.
- **The level editor draws into the host's standard panel.** `levelEditor({map, panel, backLabel, ...})` takes the host's `#sb` (`.sb-card` with `.sb-top` and
  `.sb-body`): the host's body is hidden, the top line is "← Steps" and "Edit levels" before the host's hide button, and `destroy()` puts the host's panel back. The
  editor's own frame, fold buttons (`lv-toggle`, `lv-handle`), phone sheet and `layout` option are gone; the panel's side, width, look and phone sheet are the host's. A bar
  at the bottom of the panel ("N waiting", Discard, Apply and solve) replaces the "Waiting to apply" box and shows only when changes wait; "← Steps" with changes waiting
  asks apply, discard or stay, then sends the event `"back"`. The picked roads have the dashboard's selection glow; `destroy()` clears their colour (`rsColor(null)`) and
  glow. The History tab has the edits.csv download. The colours are the panel's tokens. `roadstyle serve` serves `host_options.json`, and its page is a host of the
  standard dashboard (template, panel, hide and show buttons).
- **Every control that a style gives follows a later `rs.setStyle`.** The Roads box (classes, Bridges, Tunnels, access kinds), the Tunnels box, the arrows' icon and rules,
  the boundary's shade and limits, the arrow and the fill-layer facts of Street View, the pick layers, the id fields and the parts of `rs.getState()` were made once, at
  the start, so a page that starts with `style: null` had none of them. They are made again for each style now, and go with a style that has none; a switch that was off
  stays off. The options that the old style's controls gave go back to their defaults. A host's look must be live (`state="live"`) for the style to have the controls.
- **A JavaScript host page needs no adapters** (`rsDashboard(map, {style: null, prefix, ...})` and `rs.setStyle` after each build):
  - The style's own base-map layers (`ov<i>`) get their switch, their hover and the 3D switch with each `rs.setStyle`; the rows of the old style go, a switch that was
    off stays off.
  - A raster base map goes under the roads that carry the page's prefix (the module reads the map's layer order, not the roads style).
  - `rsSetBasemap("blank")` is the dark twin in the dark theme, for the page as for the box.
  - A vector base map's `sprite` is merged (OpenFreeMap's place icons); the map's own sprite comes back with a raster base map.
  - The file `data/host_options.json` (Rust writes it; a test keeps it current) has the typed `dashboard`, its `first_paint`, the `basemaps`, `ontop` and the active key,
    by the rules of `pageFrom`: a host fetches it and loads no WebAssembly module on its main thread;
    `rsFirstPaint(first)` (`dashboard/template.js`) sets the first paint. The panel's shell rules moved from the template `dashboard` to the end of `dashboard.css`.
  - `rs.sheet()` / `rs.sheet(n)` (the phone sheet's height) and `rs.freeArea()` (the free part of the map; on a phone it counts the bar and the sheet).
  - The element of a tool has `data-rs-tool="<id>"`, which stays after the `title` went to the tooltip.
- **`dashboard={"toolbar": {"navigation": "box"}}`**: one button with the compass needle (it turns with the map and flattens with the tilt) in place of the + and - buttons, the
  compass and the 2D/3D button. A click opens a box with a zoom slider (with - and +), a turn slider, a tilt slider and a button that sets north and the tilt back. Ctrl + drag on the
  map turns and tilts it. **This is the default** (`"buttons"` brings the earlier buttons back; the compass button then has the tooltip "Drag to turn and tilt").
- **The credits button is in the bottom corner box** with the scale and the zoom number, on the side opposite to the panel (the box is always shown; the scale and the zoom number are the person's choice). On a phone
  the credits stay in the bar. The credits button has no tooltip (its icon and its click are clear); it has an `aria-label` for screen readers.
- **`rs.setData` takes `fields`**: the columns of the rows that the popup, the tooltip and the panel show. The key column (`edge_id`) never shows: the road has it.
- **`rs.colorModes`**: a page gives the legend box its own "Colour by" list (`set(names, {active, onChange})`, `select`, `clear`, `active`; event `rs:colormode`). A live-data page has no colour
  options of the style, so its modes (Traffic, Counted, How sure) go in the toolbox, next to the legend, and not in a bar of its own.
- **`rs.naturalBreaks(values, k)`** gives the cut points that `rs.setData` uses, so a page can give the same `breaks` to many calls (an hour slider: the breaks of the whole day).
- **A legend row has a shape** (`square`, the default, `circle` or `line`): `dashboard={"legend": {"rows": [{"color": ..., "label": ..., "shape": "circle"}]}}` and `rs.legend.add`. The legend then
  explains the colour of a circle on the map (a sensor) as well as the colour of a road. A wrong shape is an error.
- **Live data colours a number in sets by natural breaks** (`rs.setData`). `classes` (default 7) is the number of sets; the cut points are the Fisher-Jenks
  natural breaks of the call's numbers, so one very busy street does not use up the colour bar. `breaks` gives your own cut points (the same colours on every day).
  The legend lists each set with its lowest and highest number and its number of roads. `classes: 0`, or a `vmin` / `vmax`, keeps the smooth ramp.
- **The default ramp of live data is the palette's `data.live_ramp`** (blue, cyan, green, yellow, orange, red, dark red): colours of a medium brightness
  that show on the light and on the dark map. It was viridis, whose dark end was lost on the dark map.

### Changed
- **The toolbar is at the right edge by default** (`dashboard`, desktop): the panel stays at the left. The bar's boxes open to its left, and the corner box (the credits) is below the bar's end. The Rust default (`Toolbar.position`), `data/host_options.json` (the duckOSM page reads it) and the first-paint class (`rs-tb-right`) follow. A page that sets `dashboard={"toolbar": {"position": ...}}` keeps its place, and a person's saved choice wins. The phone keeps the bar at the top.
- **Every floating surface follows one of the three transparency sliders** (bar and panel, boxes with the popup and the tooltip, card behind the text): the zoom number and the legend of the map template had translucent backgrounds of their own and use the tokens now; the corner strip's colour and blur are on a pseudo element (as the bar's), so the credits box inside it blurs like the other boxes. A test fails for a translucent `background` of its own.
- **The default base map list has no OpenFreeMap Bright** (it is a colour variant of Liberty): Liberty, Positron, OpenStreetMap, Esri Gray, Streets and Satellite, Blank. A page can still ask for `ofm_bright` by key.
- **Documents and types follow the dashboard of this release.** `docs/design/dashboard_module.md` lists every module of `files.txt` (the tool registry, the bar, the navigation box, the Roads tool, the settings tool, the sections, the select box, the panel scroll, the tips, the window rules, the generation check and the natural breaks) and the default of `tiles`; `index.d.ts` types `rs.sections`, `rs.legend`, `rs.colorModes`, `rs.naturalBreaks` and the options `classes`, `breaks` and `fields` of `rs.setData`; `parameters.md` names `toolbar.navigation`; the agent guide (`skills/roadstyle/SKILL.md`) and `AGENTS.md` name the tile defaults and the one road layer.
- **The panel of a dashboard is 400 px wide by default** (it was 340 px), so the pages of one project share one panel width. A page that needs another width still sets `dashboard={"panel": {"width_px": ...}}`; fit the content to the panel and do not widen the panel for it.
- **The card behind the text starts at 40 %**, as the bar and the boxes do (`--rs-a-card` was 0.75). All three layers of the settings box start at 0.4; the person can still change each one.
- **The dashboard has one zoom table** (its default `minzoom`): the service roads and the living streets show from zoom 14; the steps, the platforms, the corridors and the roads (`highway=road`) from zoom 15; the
  roads with private access (`access_col`) not before zoom 15, whatever their class; every other class at every zoom, as in d20. The mapping of `minzoom` takes the key `"*"` (sets every class first:
  `{"*": 0, "service": 14}`) and the key `"@private"` (the first zoom of the private-access roads). `minzoom=False` is still every class at every zoom. The profile's own table (`default.yaml`) is unchanged for the map template.
- **The base map box has no explanation marks** (the italic "i", then a "?"): the rows of Hillshade, Labels and 3D buildings are self-explaining. The credits list is short: the long lists of image sources ("Sources: Esri, Vantor, ...") are left out and a long text is cut.
- **A page with a bar has no floating Layers box.** The style's own base-map layers (the duckOSM layers: landcover, water, buildings, ...) have one switch for all of them in the
  base-map box (`overlays_label`, default "Map layers"; `rsSetOverlays(on)`), and the legend box lists them with their colours, each swatch with a thin border so that a white
  or near-white colour shows. A page with no bar, or with no base-map box, keeps the Layers box.
- **The compass button also changes the tilt**: dragging it turns the map (left and right) and tilts it (up and down); a click sets north and the tilt back (`visualizePitch`).
  The attribution button has an italic serif "i" in a ring, so it does not look like a page's help button ("?").
- **`tiles` is `True` by default: every page embeds its roads as tiles.** MapLibre cuts GeoJSON roads into tiles in the browser and keeps every vertex, so on 22,000 roads (Nacka) the
  GeoJSON page draws 2.4 to 2.6 times the triangles of the tiled page at zoom 11 to 13, and pan and zoom stall for twice as long. `tiles=False` keeps the GeoJSON roads (and a page with a
  palette in a view needs it: an error says so). To keep the tiled page about as small as the GeoJSON page: the last tile zoom is **16** (`tiles.maxzoom`, was 18: 0.1 to 0.3 % of the
  pixels differ at zoom 17 to 20.5) and the embedded archive is **one gzip stream** (the tiles are not gzipped one by one; the page inflates it with `DecompressionStream`).
  The tiles are **MLT in every path** (a page, the map worker, `export_style`, `roadstyle tiles`; the same pixels, 60 % of the bytes: Nacka 20.0 MB); `tile_format="mvt"` gives MVT.
  The map worker keeps each tile in each format (an MLT tile was made again at each request). One rule for the tile paths: docs/design/tiling.md.
- **A road feature in a tile has no text at all but the street name of a name slot.** The tile cut (one rule for every path) writes the index of the dash pattern in `__rs_dash` and 1 or 2 in `__rs_cap`, and the expressions of the tile layers read them (`tiles/src/codes.rs`). The class text of a slot is `__rs_ci`, and a piece has no class text: `highway` is gone from the tiles, and the style's class tests (the class minzoom, the arrows' size and the names' size) read `__rs_ci`. The Roads filter hides a class by its place in `roadstyle:classes`, which has the filter's classes that the model lacks (Monaco: `ferry`) after the model's. One list of the keys of a road feature (`TILE_ROAD_KEYS`, `TILE_TEXT_KEYS`) and the test `tile_keys` check every path (a data column or a new text value in a tile fails it; so does a difference between the paths that the test does not name). On Nacka the tiles are not smaller (0 to 2 %): a text value was in a tile once.
- **One class key in a tile, and a level only when it is not 0.** `__rs_cc` is gone from the default: the class is `__rs_ci`, a place in the tile style's `roadstyle:classes` (the model's classes, the fallback number, then the Roads filter's classes that the model lacks, such as Monaco's `ferry`), the style's class lookups have the fallback for each added class, and the Roads filter reads `__rs_ci` (the style tells it which key: `roadstyle:controls.filter.class_key`; a filter on another column than the class column, `filter_col`, still has `__rs_cc`). A road feature with `lvl` 0 has no `lvl` key (3,506 of 31,058 Monaco pieces have it). The test `tile_keys` fails when a layer has more keys than `TILE_KEY_COUNT` (`simple` 12, `slots` 8). Packing the flags, the end shape, the piece kind and the dash into one number was measured and not used: it makes the default MLT tiles (up to 9 %) and the style (up to 8 %) bigger (docs/design/tiling.md, "Why not one number for the flags").
- **`rs.setData` is about 3 times faster on 22,000 roads** (17 ms to 6 ms; 71 ms to 23 ms with the CPU 4 times slower): the key-to-row index is made once and not for each call, a
  road's own fields are read with no copy, and the colour of a set is made once and not for each road.
- The value of a transparency slider is in the row of its label (two rows for a slider, not three).
- **The dashboard shows every road class at every zoom.** The template `dashboard` gives `minzoom=False` where the call gives none (a data page shows every road; the
  footways and the service roads were hidden below zoom 15). `minzoom=True`, or a dict, brings the hiding back. `render_edges` and the template `map` are as before.

### Fixed
- **The full sheet on a phone**: the sheet and the boxes of the bar used `vh`, which on a phone with its address bar visible is taller than the screen. The grip of the full sheet went under the bar and the sheet could not be lowered. They use `dvh` now (the visible screen).
- **The help window and the scroll area use `dvh`, not `vh`** (the merge of `rs.help` and `rs-scroll` with the phone fixes): `100vh` and `60vh` are taller than the visible screen on a phone. The test `tests/test_dashboard_css_units.py` keeps `vh` out of the dashboard's CSS.
- **The bar on a phone is one row**: when the tools do not fit, the row moves sideways under a finger (no scrollbar), with a soft fade at an edge that has more tools. A box of the bar opens under it as a fixed box of the window's width (the scrolling row would clip it). The fold button hides the bar: one small button stays, and the page keeps the choice. The tools are in `.rs-tb-scroll` inside `.rs-tb-row`, which are `display:contents` on a desktop.
- **The page's own buildings win over a vector base map's**: a page with its own buildings layer (a 3D layer named in `extrude`, as the duckOSM page's area) drew both its buildings and the vector style's (OpenFreeMap) at the same place. While the page's are on, the style's buildings, flat and 3D, are not drawn and the base-map box's "3D buildings" row is off; switch the page's off and the style's come back (`_ownBuildings` in `core.js`).
- **No hover on a touch-only device**: a tap on a phone makes the browser send an emulated mouse move, so a road showed its tooltip and its popup together. A device whose main input cannot hover (`(hover: none)`) has no hover tooltip and no hover light, on the roads and on the overlays; a tap is a click. A mouse is unchanged.
- **The Google 3D window's header is one row on a phone**: its "heights: Mapzen" credit is a row of the bar's attribution box there ("Ground heights: Mapzen, SRTM", with the Google credit while a Google window is open), not in the header.
- **The bars of the windows on a phone**: the bar of the Google 3D window (and of Street View) is one row; its tunnel note got a column of one word per line. The bar wraps, and the note has a row of its own.
- **`duckosm levels` (`solve_area`) takes the `crossing` rows of a level area.** The Rust `make_area` writes `crossing` pair rows (a path at a node where a car road
  goes on, 2026-10-25), but the Python solve path (`levels._indexed`, `solve_rules`) knew only meet, stack, near and order, so a solve stopped with
  `pairs: the relation 'crossing' is not meet, stack, near or order`. The Rust solver has the crossing stage: `solve_rules` takes the crossings and gives the ones that it did not
  keep, `solve_levels` passes them, `levels_info.json` has `crossings` and `crossings_not_kept`, and an edit can switch a crossing off. The Python engine
  (`engine="python"`) has no such stage: it stops with an error that says so (no silent drop of the rows). Södermalm (8,929 roads): 1,201 crossings, none broken.
- **Stored levels of roadstyle 0.17.1 are read.** A file whose `visualization.edge_levels` has the four numbers only and whose `edge_levels_meta` has `method` and no `source`
  gave `Referenced column 'source' not found` (the Rust reader) or "not from a level area" (`load_area_levels`), so the pages drew the automatic order. Both readers now take the method
  as the source, and the missing heads and caps are NULL (the default ends). The file is not written: no migration is needed. A meta row with neither column is still "not from
  a level area".
- The level editor's mode box (driving, walking, cycling, bus, private) was never shown: the editor's lean road table dropped the `modes` column. It keeps it now.
- `roadstyle serve --page DIR` gives the page `host_options.json` (the program's own file) in place of a 404.
- **A switch of a base-map layer hides the whole layer.** The style lists the layers of an overlay in `layers`, and some layers that draw the same data are not in the list (the fill pattern of the land, the icons of the points,
  the 3D buildings). `rsSetOverlay` and the one switch (`rsSetOverlays`) hid the listed layers only, so a pattern stayed on the map and an icon never showed. They find every layer of the overlay's source now (its source, or its source layer
  in tiles).
- **A box of the bar stays inside a phone's screen sideways.** The boxes moved up or down only; the base-map box was 143 px out of a 390 px screen. They move left or right too.
- **A box of the bar stays inside the window.** The settings box could reach above the top of the window when the window was not high: the bar moved a box
  with `margin-top`, which does nothing for a box that is fixed to the bar by its bottom edge. It uses `translate` now, for every box.
- **The "Colour by and legend" button is in the bar for a style that comes later.** A page that starts with `rsDashboard(map, {style: null, ...})` and gets its roads
  with `rs.setStyle` had a greyed button, because the tool was made once, at the start. Now `rs.setStyle` makes the tool when the new style has colour options
  (or the page has live data), in the place of the greyed button, and puts the greyed button back when a later style has none. A box that a tool brings later keeps
  inside the window, as the others do.

### Removed
- **The CARTO base maps and OpenFreeMap Bright are removed.** The keys `voyager`, `voyager_nolabels`, `positron`, `dark_matter` and `ofm_bright` are gone from
  `data/basemaps.json`. The base maps of roadstyle are now seven (each with its dark twin, when it has one): `ofm_liberty` (`ofm_fiord`), `ofm_positron` (`ofm_dark`), `osm`,
  `esri_gray` (`esri_dark_gray`), `esri_street`, `satellite` and `blank` (`blank_dark`). None needs a key.
  - **Fallback.** A page that asks for a removed key (`basemap=`, `basemaps=`, a view's `basemap`, the `basemap` of a saved look) gets `ofm_positron` and one warning for each such key.
    The rule is in one place, `current_key` of `page_options.rs`, with the list `removed` and the key `fallback` in `data/basemaps.json`. `rs.get_basemap` gives an error for a removed key.
  - **The default base map is `ofm_positron`** (it was `voyager`), in `defaults.json`, `StyleConfig.basemap` and the MCP programs. The MCP programs no longer pick `esri_street` when there is no key.
  - **No CARTO key.** The settings box has no "CARTO key" row, and the page code has no saved CARTO key. The warning "CARTO base map requested with no API key" is gone. A base map of roadstyle never takes a key:
    `api_key` goes only into a tile URL that you give, an xyzservices provider and a base map that you register. A key in a tile URL is now always `api_key=` (CARTO's `key=` is gone).
  - `Basemap.lonboard` (the name of a CARTO style) is gone.
  - OSM Carto, the colour scheme of OpenStreetMap (the palette `carto`, `basemap/osm_carto.yaml`), stays.
- **The Roads box is gone** (the floating box with a row for each road class, Bridges, Tunnels and the access kinds, `.flt-ctrl`). A page with a bar has no place for it, and it covered the bar. The filter calls stay
  (`rsSetClasses`, `rsSetBridges`, `rsSetTunnels`, `rsSetAccess`, `rsFilter`, `rsSetModes`, `rs.setFilter`; `rs.setStyle` keeps what a call switched off): the colour box, `rs.setFilter`, the views and the host pages use them.
  The keyword `filter_control` (and `--no-filter`) has no effect now. The class minzoom dimming of the rows went with the box. The map's other old floating boxes (Tunnels, View) are hidden on a page with a bar, as Colour by was.
- The settings have no "Reset transparency" button and no note about the key ("A key is saved in this browser only...").

### Changed
- **`line-dasharray` is only on the dashed pieces** (docs/design/tile_speed.md). The pieces that have a dash (a tunnel's gap and dashes,
  `__rs_k` 3 and 4, and a piece with its own pattern, `__rs_dash`) are drawn by a layer of their own (`roads-simple-dash`), under the layer of the other pieces: a tunnel is under the roads that cross it and under its own fill. The
  other pieces have no `line-dasharray`, so MapLibre looks up no dash pattern for them. The base look had a faint dotted fringe on the
  casing that this removes (about 1 % of the pixels).
- **The dashboard reads the road layer as a list of layers** (`RS_LEANS`, with `leanAt()` for the one that the map draws at its zoom). Pick,
  hover, select and Street View use the list, so the road layer can be more than one style layer (the dash layer).
- **MLT documentation:** the measured results (Monaco sizes, the Burnaby speed study and the page of duckosm-rust), when to choose MLT or
  MVT, and a note that the speed can depend on the browser and on the device. MVT stays the default until a comparison in several browsers.

### Changed
- **New defaults of the dashboard** (set them back with `dashboard={...}`, see `guides/migrating-dashboard.md`): the panel and the toolbox are at the **left**; the scale and zoom
  box is **hidden** (`scale_box`; the settings can show it); the base map is **blank** and the switcher is on, so the toolbox lists the base maps that need no key and a default
  page has no CARTO key warning; the panel hides the sections that the toolbox has (`base_map`, `colour_by`, `legend`), so it shows the query and the selected road.
- **The panel's scrollbar** is at its outer edge (at the left for a left panel, at the right for a right panel), shows only while the pointer is over the panel or
  the body scrolls, and has a soft fade at the bottom edge while more is below. The thumb is the text color at 47 % (light) or 40 % (dark): 3:1 against the panel.

### Changed
- **The toolbox is fixed.** Street View, Google 3D, the base map, 3D buildings and Colour by and legend are always in the bar, in the same places. A tool that the page cannot
  use is greyed out, and its tooltip says why (`rs.tools.list()` gives `disabled`).

### Added
- **Live data for a new day, with a guide.** `guides/live-data.md` shows the day picker: `live_data=True`, a picker in the panel (`dashboard={"panel": {"sections": ...}}`) and the new keywords
  `page_script=` and `page_style=` (the page's own JavaScript and CSS, the last of the body: no string edit of the HTML), which wait for the new event `rs:ready` (`window.rsReady`).
  `rs.setData` takes the URL of a JSON file; `edge_id` must be text (a 64-bit id is not exact as a JSON number). A live-data page has the legend tool (the toolbox box) with
  no colour option, and the box follows a new day. A select that a page adds to the panel gets the dashboard's own list.
- **Sections for the dashboard panel and rows for its legend.** `dashboard={"panel": {"sections": [{id, html, label, after, before}], "hide": [...]},
  "legend": {"rows": [{color, label}]}}` and the run-time `rs.sections` and `rs.legend` replace the string edits of the template's HTML (the old `edit=`). A section
  has a stable id (`base_map`, `colour_by`, `legend`, `query`, `selected_road`). The page's HTML follows the light and the dark theme: a kit for text, links, tables and
  boxes (`.sb-note`, `.rs-sec-box`) and the panel's variables. New guide `guides/dashboard-panel.md`.

### Fixed
- **`panel.width_px` had no effect** (the template wrote 340 px in five places): the panel, the map and the controls now use `--rs-panel-w`, which the first-paint script
  sets from the typed option.
- **`panel.side`, `panel.look` and the scale box were applied only by the settings button.** A page with no settings button (`layout="dock"`, or
  `toolbar.settings` false) ignored them. They are applied at the start, and a saved choice of an earlier visit is read only when the page has the settings button.

### Changed
- **The panel's frame look is the default** (`dashboard={"panel": {"look": "frame"}}`): full height, a translucent frame round the card, the corners on the
  map side curved. The card look stays a choice (`"look": "card"`, or the settings).
- **An old dashboard keyword says where it went.** `toolbar=`, `edit=`, `panel=` and `sidebar=` stop with a hint (not "did you mean `tooltip`"). The new guide
  `guides/migrating-dashboard.md` lists every old keyword and its new place.
- **One dashboard template.** `render_dashboard` is the only page with a panel. The names `template="classic"` and `template="report"` are errors,
  and **`render_report` and `--page report` are removed** (also the Report page of the studio, `sidebar_html("report")` and `ui/report`): use
  `render_dashboard`. The old docked form is `layout="dock"` (default `"overlay"`: the panel floats, with the toolbar). `duckosm.page(dashboard=True)`
  gives the docked dashboard. `phone.panel` is gone from the typed `dashboard` option (the panel is always a bottom sheet on a phone).
- **The boundary is a choice of the page.** `boundary=` is an input (roadstyle does not read it from a file). Its shade and its camera limit are
  off until `boundary_dim=True` and `boundary_limit=True`.

### Added
- **`dashboard={...}`: change any option of the template.** The partial option is merged over the template's (a wrong key or value is a `ValueError`;
  the template cannot change). New options: `toolbar.hold` (the bar stays hidden until the page calls `rs.tools.ready()`), `google_3d.mesh_altitude_m`
  (the selected road is one solid line 1.5 m above the mesh, also in a tunnel), and pins for the points of a 3D selection (`sel.points` of `rsG3dDraw`).
  These come from four commits of the `n8-engine` work (`0bc41ab8`, `a234f30d`, `435d108d`, `1e300999`); the port list is in the design doc.
- **Typed layers for the Google 3D window.** The new keyword `google_3d_layers=[{id, kind, source, match, scope, max, on, arrows, style}]`
  draws the features of a GeoJSON source of the page in the window (kinds `line`, `ribbon`, `polygon`, `points`); the window's Show menu turns
  each on or off. The list is a Rust type (`dashboard::Layer3d`, in `Google3d.layers`): a wrong key or `kind`, a repeated `id` or a
  `selection` layer without `match` is a `ValueError`. The run-time calls are `rsG3dLayers` (`register`, `list`, `isOn`, `setOn`, `refresh`).
  The guide `guides/google-3d.md` has the layers, the view switch, Follow and the low-camera note.
- **MapLibre Tile (MLT) as a second tile format**, with MVT the default. `export_style(..., tile_format="mlt")`, `roadstyle tiles
  --tile-format mlt`, `Tiler.tile(source, z, x, y, "mlt")` and `Tiler.style("mlt")` write or give the same tiles in MLT (the crate
  `mlt-core` encodes them: same ids, order, properties and geometry; no shared dictionary, FSST or FastPFOR). The style's vector source
  has `"encoding": "mlt"`, the XYZ files end in `.mlt`, and a PMTiles file has tile type 6. MapLibre GL JS 5.12 or later reads them. On
  Monaco the tiles are 41 % of the MVT bytes (63 % after gzip), with the same pixels. The tile budget has MLT limits
  (`mlt_view_bytes`, `mlt_max_tile_bytes`). A key with two value types in one layer (`__rs_cap`) is text in MLT. The wasm package
  grows by 0.49 MB (12.22 to 12.72 MB, 4 %; 3.04 to 3.19 MB gzipped).

### Removed
- **Python's own road-style and tile engine** (decision D0, 2026-10-27). The Rust engine is the only engine of the web page, the style,
  the tiles and the exports. `render_edges(backend="web")`, `export_style`, `export_inline`, `export_look` and `export_geojson` call it.
  Python is only the binding. Removed: the Python page and style code of `roadstyle.render_web` (what stays: `WebMap` and a few
  helpers that `levels` and the folium and lonboard backends use), `roadstyle.tiles`, the Python level editor (`roadstyle-levels
  edit` runs the Rust editor only; `--engine` and `--items` of that command are gone), and the extra `tiles`.
- **`simple=False`, the full look.** The simple look is the only look. `simple=` is now an error, in Python and in the Rust engine.
- **The folium and lonboard backends, and what only they used** (decision of 2026-10-28, a commit of its own so it can be reverted alone):
  `backend="folium"` and `backend="lonboard"` (the only backend is `"web"`), the Styler classes and `build_styler`, `color_by_class`,
  `color_by_value`, `style=`, the palette code (`PALETTES`, `RoadStyle`, `register_palette`, `load_palette`, `save_palette`, ...), `base_style`,
  `resolve`, `selection_style`, `make_legend`, `BaseLayerSwitcher`, the Leaflet output (`to_spec`, `to_geojson`, `to_html`, `to_iframe`, `save`,
  `save_spec`, `load_spec`) and the command-line formats `folium`, `rsjs`, `spec` and `geojson` (`roadstyle -f web` is the only one). The
  extras `numeric` and `lonboard` and the dependencies `folium` and `branca` are gone. A palette is a settings file (`./palettes/<name>.yaml`).
- **The keyword `engine=`** of `render_edges`, `export_style`, `export_inline` and `export_look`, and the environment variable
  `ROADSTYLE_ENGINE` for them. `engine=` is now an error. The drawing-order solver (`compute_levels`, `solve_levels`, `make_area`)
  keeps `engine=`; its default is now `"rust"`.
- **What a Python user must change:** remove `simple=` and `engine=` from calls; use `color_by`, `colors`, `cmap`, `vmin`, `vmax` or
  `width_by` in place of a `Styler` object (`style=`) for the web page; `pip install roadstyle` builds or loads the Rust module
  (`roadstyle._rust`), so a source install needs a Rust toolchain.

### Fixed
- **A casing gap on a tile edge** (2026-10-27): a wide road near the edge of a tile lost its casing in the next tile (Burnaby, z19.6).
  MapLibre draws each tile only inside its own edges, and the tiles had a buffer of 80 units (10 px) and only the features whose box
  touches the tile. Now a tile has the features whose box touches the tile and its buffer, and the Rust engine gives each zoom the
  buffer of its widest stroke (half the line width, the gap and the offset, 3 times where the width reads the live width;
  `roadstyle_tiles::buffer`; `buffer_px` where a width cannot be bounded). tiles.py reads `buffer_px` as px. Burnaby's buffers: 11.7 px
  up to z12, 16 to 30 px at z13 to z15, 106 px at z18.

### Changed
- **The road width is one table lookup** (2026-10-29, `docs/design/tile_speed.md`, "The road width expression"). `line-width` of `roads-simple` is a `let` that finds the row of the
  piece (kind, pair, bridge, two-way) and the group of its class one time, and one `at` in a table for each zoom stop (`layers/width_table.rs`). The widths are the same: 0 differences
  in 187,920 combinations in MapLibre's evaluator, and 0 pixels differ in 17 views of Burnaby. The expression is 14,580 characters in the budget's styles (before 26,312), the Monaco
  style 11 KB smaller, and MapLibre's parse and layout of the largest road tile is 7 to 9 % faster (z11 129 to 117 ms, z12 100 to 92 ms, z13 112 to 104 ms, the road layer alone).
  A width that a feature sets (metre widths, items) keeps the `case` form. The tile budget goes down (`line-width` 26,312 to 14,872); the style goldens of Monaco and Tartu change
  in the hash of `roads-simple`'s paint only, the tiles do not change.
- **The tiles of the low zooms are smaller** (2026-10-28, `docs/design/tile_speed.md`, "The tiles of the low zooms"). Below the last zoom, a layer that only
  `fill` and `line` style layers draw (the base map's land, water and paved areas; the layers of a circle, symbol or extrusion style layer are not changed) has its
  polygons cut to the tile and its buffer and simplified to 1/8 px, and a line that is together under half a pixel long and stays in the tile is left out. Burnaby,
  the largest tile: z9 638 KB to 323 KB, z10 841 KB to 518 KB, z11 1,158 KB to 958 KB; MapLibre's parse and layout of that tile: z9 154 to 73 ms, z10 202 to 114 ms,
  z11 246 to 193 ms; the pixels that differ by more than 64 of 765: 0.003 to 0.17 %. The tile budget has views of zoom 9 to 15 and the areas `monaco-base` and
  `tartu-base` (the page's look with the base map). The tile goldens of Monaco and Tartu change.
- **Tiles, contract 2** (steps 3 to 7 of `docs/design/tile_v2_plan.md`, 2026-10-27; the tile bytes of the page's look are 26 to 30 % smaller,
  the picture is the same). The style metadata `roadstyle:contract` is 2: a dashboard of contract 1 refuses it; the new dashboard reads
  contract 1 and 2.
  - A key set for each tile layer: the pieces keep the style's keys, the page's keys and the 3 filter keys (`__rs_cls`, `lvl`,
    `__rs_access`); a base-map layer (`roadstyle:base` names them) keeps the keys that its style layers and the popup read (`ov4`: `height`
    and `base`, not `osm_id`, `kind`, `name`); the slots lose `fl`.
  - The road's row is the MVT id of the pieces and the slots. The keys `__rs_edge` and `__rs_s` and the `promoteId` of the vector source are
    gone; the new key `r` (the rank) and the sort key `["+", ["*", ["get", "r"], 4294967296], ["id"]]`. The inline GeoJSON of the pieces has the
    row as the feature id too. The overlay items keep the property `__rs_edge`.
  - `__rs_edge2` is a field of the road table only. `rsFilter` adds the twin of each row from the table.
  - With the class colours only, a piece has no `__rs_fill` and no `__rs_casing` unless its road has another colour; the road layer reads the
    class colour by `__rs_ci`. The other colour modes (a colour by a column, a colour table, colour options) have no colour text in a piece
    either: the distinct fill colours and the distinct casing colours are two tables in the style, and a piece holds the place of its colour
    (`__rs_fill`, `__rs_fill__<i>`, `__rs_casing`). A page that reads these properties of a tile feature as colours must read the style's
    tables (the `let` variables of the layer `roads-simple`) or the road table.
  - `roadstyle:generation` (the first 16 hex characters of `edge_hash`) is in the style metadata. The tile URL has `?g=<generation>`, and the
    PMTiles metadata has `generation` and `contract`.
  - The dashboard checks the generation of the tiles. A style of another generation than its tiles (`roadstyle:generation` against the
    option `tiles_generation`, the document event `rs:tiles-generation`, or the `?g=` of the tile URL) gives one message on the map, hides
    the layers of the vector sources, adds no road interaction and sets `rs.error`. The page of `tiles=True` reads the generation from the
    PMTiles metadata.
  - `export_style` has no `roads` source, no `roads-fill` and no `roads-highlight` layer in the tiled style, and no `roads` tile layer. It
    writes `props.json` (the fields of each road by row; `roadstyle:interaction.props`): a click on a piece reads `props[feature.id]`.
  - The same for the base map: the feature id of a base-map or overlay feature is its row in its layer. The popup fields of an overlay (`roadstyle:popups`)
    are not in its tiles; `export_style` writes `props/<source>.json` (the fields by row) and names it in `roadstyle:interaction.base_props`. An overlay with no popup fields has no file. A base-map layer keeps only the keys that its style layers read (the caller's `keep` no longer adds keys to it).
    The inline export (`export_inline`) keeps the `roads` source. The tiles of its Tartu z12 view go from 8.1 MB to 0.29 MB.
  - **What a page that has its own copy of the dashboard must change (the page PR, step 8 of the plan):** (1) take the new dashboard and
    `level_editor.js` together; (2) remove `promoteId` from the `addSource` of the vector source `roads`; (3) read `f.id` for the road of a
    piece or a slot; (4) a tile protocol handler (`rs://`, `lv://`) must ignore the query of the URL (`?g=<generation>`): split the URL at `?`
    first; (5) make the new wasm package (`build_editor.sh`); the names of the wasm functions have not changed; (6) a page of the
    contract 1 style with the new dashboard still works (inline GeoJSON with `promoteId`), a page of the new style with the old dashboard
    shows an error.
- **Housekeeping.** Tests of removed modules are gone; the guard `scripts/check_no_python_shape.py` reads the tests for `"__rs_` names too.
- **An unknown keyword is an error** in `render_edges` (a `ValueError` that names the nearest known keyword). It was a warning.
  The page's own keys are typed: a value of another type is an error too.
- **Rust's own names** (the Rust API is the design). The functions of the Rust facade, the browser package and the Python module
  `roadstyle._rust` have names that say what they do. Browser package (`roadstyle-wasm`): `makeStyle` is `inlineStyle`,
  `makeSources` is `styleSources`, `tileSources` is `tilesOfSources`, `tileFiles` is `tilesOfFiles`, `makePage` is `pageFrom`.
  Rust facade and `_rust`: `make_style` is `inline_style`, `make_sources` is `style_sources`, `save_sources` is `write_sources`,
  `file_names` is `source_file_names`, `tile_files(_with)` is `tiles_of_files(_with)`, `make_tiled` is `tiled_from_parquet`,
  `tile_made` is `tiles_of_sources`, `make_page` is `page_of_json` (the typed call is `page_from`), `page_defaults` is
  `page_key_defaults`, `sidebar_defaults` is `sidebar_keys`.
- **The Rust crates have no Python design.** No `py_*` function (the helpers are `round_to`, `floor_divmod`, `category_text`,
  `cell_number`, `dash_number`), one yes rule for a road flag, one for a style expression and one for a setting, and no comment that
  names Python as the reference. `scripts/check_no_python_shape.py` runs in the Rust workflow and fails when one comes back.
- **Tiny pieces at low zoom** (2026-10-27, rule B, tile standard rule 7): below the last zoom, a tile leaves out a road whose pieces are
  together under 1 px (8 of 4096 units) unless it leaves the tile, and a casing end piece (`__rs_seam`) under 1 px. Every fill and every
  casing body piece stays. `roadstyle_tiles::drop_tiny`. The Python tile engine does not have it (D0 removes that engine). Burnaby (4 workers): z12 480 → 362 ms
  and 2.55 → 1.57 MB, z13 494 → 418 ms and 3.49 → 2.64 MB; 0.65 % and 0.74 % of the pixels differ, with no gap. The Monaco and
  Södermalm tile goldens and the budget change by this rule only.
- **Fewer features in the low-zoom tiles** (2026-10-27): the tiles leave out a piece that no layer draws at any zoom of the tile. The rule
  is the style's filter, as for the class minzoom, and now it reads a clause on the zoom with `<` and an "all" or "any" of clauses
  (`roadstyle_tiles::rules::ZoomRules::span`, tiles.py `zoom_span`). A casing end without lap (`__rs_seam`) is now only in tiles of z17
  and higher, and an end with lap only in tiles below z17. The drawn features are the same at every zoom. Burnaby z12 to z14 tiles: 13 to
  17 % fewer features and about 12 % fewer bytes. The tile goldens (Monaco, Södermalm, Tartu) change only by this rule.
- **Faster first tiles of the level editor's map** (2026-10-27): a piece's properties borrow its road's cells (`Props<'a, V>`,
  `Cells<'a>`; no owned JSON values), the engine reads each road one time for all of its pieces (`SimpleSource::piece_cells`,
  `Roads::own_plan`), and `Tiles::make` interns a value with no copy (`Val<'a>`, foldhash maps). The same tile bytes. Burnaby, the
  first tiles of a tilted view (pitch 60, z14, 21 tiles): native 482 ms to 295 ms, Node 521 ms to 359 ms
  (docs/design/tile_speed.md). The new benchmarks: `examples/bench_live.rs` and `roadstyle-wasm/bench_live_views.mjs`.
- **Faster first tiles** (2026-10-27): `Tiles::make` takes a property that is the same as the last feature's (the pieces of one road)
  with no lookup.
- **The road table without the roads' lines** (2026-10-26): `roadTable(fields?, lines?)` (wasm) and `road_table(fields=None,
  lines=False)` (Python) give the lines only with `lines`; `roadLines(rows)` / `road_lines(rows)` give the lines of some rows. The
  dashboard reads a road's line from the table's `linesOf(rows)` when the table has no lines (a click and `rsSelect` load it before
  they show). The static page's table keeps its lines. `LiveMap.roadLines(rows)` and `LiveMap.roadEnds()` (a Float64Array, 4
  numbers for each row; Tartu: 1 ms) read the stage 1 that the map holds; the level editor on a host map reads its end marks from the
  table's `endsOf()`, not from every line. Tartu, every field: 45.1 MiB to 39.2 MiB; with 7 fields: 18.5 MiB to 12.5 MiB.
- **Faster stage 1 and road table** (2026-10-27): the road table reads only the fields that it keeps (`table_rows_of`,
  `Road::iter_where`), and writes a cell with no JSON copy; `Mark::of` finds a name in a map (a search of every mark for each cell was
  most of the table's time); `round6` (the topology's nodes) has an exact fast path away from a half; `Values::id` makes no new
  text for a value that is there. The same bytes. Tartu, natively: makeSources 250 ms to 210 ms, the road table 305 ms to 146 ms
  (with 7 fields 300 ms to 81 ms), LiveTiles::new 285 ms to 230 ms.
- **Faster first tiles of a live map** (2026-10-26): a piece reads only the road cells that its tiles keep (`Road::own_where`; R1's
  read set and the class), not every cell before the filter. The tiles have the same bytes. Tartu, the first tiles of a 1280 x 800
  view (rust/roadstyle-wasm/bench_live.mjs): z11 74 ms to 54 ms, z14 168 ms to 113 ms in Node; z11 70 ms to 41 ms, z14 169 ms to
  96 ms natively.

### Added
- **A faster open of the level editor and its map** (2026-10-26): the page asks the worker for a road's facts and ends only when the
  panel needs them (LevelArea `factsOf`, `roadOf`, `ownEnds`, `find`, `levelsOf`, `edgeHash`), not for every road at the open, and it
  does not parse pairs.csv at the open. `editor.roads` is now the road ids; `editor.facts(ids)` gives the facts. Burnaby (76,189 roads)
  in Node: 3.8 s to 1.2 s (rust/roadstyle-wasm/bench_editor.mjs). `new LiveMap` makes each piece's properties when a tile first shows
  it, and each zoom's tree when a tile first reads it (`Tiles::add_waiting`, `waiting`, `make`); the tiles have the same bytes. Tartu in
  Node: `new LiveMap` 919 ms to 336 ms (rust/roadstyle-wasm/bench_live.mjs).
- **A fast redraw of new levels** (2026-10-26): `roadstyle::relevel::LiveTiles` (wasm: `new LiveMap(sources, look, prefix, keep)`,
  `relevel(rows)`) keeps stage 1 and gives some edges new levels, heads and caps. It runs stage 1 again, compares the pieces of the
  changed edges and of the edges at their end nodes, and replaces only those that changed in the tiles (`Tiles::replace_lines`); a
  slots or decks source only when it changed, and the slots are not made again when no fill level changed. The tiles then have the
  same features as a new map (tests/relevel.rs). A head or a cap: Monaco about 70 ms, Burnaby 0.8 s; a level change: Monaco about
  120 ms, Burnaby 1.7 s; a new map: about 5 s on Burnaby. `RoadTable::set_cells` and `set_values` set a column's cells.
- **The level editor opens on the host's map** (2026-10-26): `levelEditor({..., host: {replaceRoads(rows), edgeIdCol}})` makes no map
  of its own (no draw, stage 1, road table or stage 2 at open; Burnaby: 1.7 s in place of about 9.6 s). It uses the host's roads, road
  table and pick, and after an apply it gives `replaceRoads` only the levels.csv rows of the edges that changed. Without `host`, the
  editor is as before. The option `colors` ({select, hover, second}) sets the picked roads' colours: violet by default (#7c4dff,
  road 2 #4527a0, hover #b388ff), no orange.
- **The dashboard reads the interaction contract's version** (`roadstyle:contract`; docs/design/contract_schema.md, step 4). A style of
  a newer version than the dashboard knows (`CONTRACT` in `core.js`, `rs.contract`) is an error on the console and in `rs.error`, and
  the dashboard adds no road interaction for it, not a wrong map with no message. A style with `roadstyle:*` keys and no version is read
  as version 1, with a note. `rs.contract` takes the same constant.
- **`Look.withArg(key, value)` in the WebAssembly package**: the same look with one keyword changed, as the Python binding's
  `Look.with_arg`. The examples in `examples/dashboard_rust/` use it and no longer read or change a look's JSON fields (`args`,
  `theme`): a look's JSON is a format to save and load, not an API (docs/rust/browser.md). With `state: "live"`, the dashboard takes
  the selection colour from the style's `roadstyle:controls`; a host that adds the layers to its own map sets the global state from
  `roadstyle:state` (tiles.html).
- **The typed look, version 2 (T3 step 2, audit R16).** A look is now one struct for each section (`roadstyle_look::sections`: roads,
  casing, labels, arrows, bridges, tunnels, selection, data, overlays, boundary, background, access, camera, tiles, page, palettes,
  active, interaction, base_map), in place of the JSON values `theme` and `config` (StyleConfig's flat view) and the resolution's
  tables. `Look::to_json` writes version 2 (`LookFile`); `Look::from_json` reads versions 2, 1 and 0. The readers that have not moved
  read the JSON views of version 1 (`Look::views_value`), which are the same, byte for byte, for every golden look: a number keeps its
  written form (`Num`) and a colour its text (`Color`). A bad colour or an unknown key of a section is an error that names it.
  `rust/roadstyle-look/look.schema.json` is the JSON Schema of version 2, made from the types with the feature `schema` (a test fails
  when it differs). **No API key goes into a look**: the keywords `api_key` and `street_view_key` and the settings' `config.api_key`
  and `config.api_keys` are removed when a look is made or read, because a look is saved and published; the caller gives the keys to
  the page (`given`).
  **A host that reads the JSON of a look** (`json()` in Python, `toJson()` in JavaScript) gets version 2: its parts are now the
  sections (`part("theme")`, `part("config")` still give the views).
- **`roadstyle_look::MapOptions`, the typed map options (T3 step 1, audit N32).** The keys that change the output of stage 1, in groups
  (`columns`, `levels`, `color`, `width`, `roads`, `interaction`, `labels`, `arrows`, `tunnels`, `bridges`, `overlays`, `items`,
  `boundary`, `base_map`, `output`; docs/design/t3_map_options_and_look.md). `MapOptions::from_json` reads the nested form: an unknown
  key is an error with its path and the nearest known key (`"color.by_column": unknown key; did you mean "by"?`).
  `MapOptions::from_args` reads render_edges' flat keywords (the `args` of a look of version 1) and gives the names of the other
  keywords to the caller. Each `Look` has `map` (made from its `args`) and `other_args`; the readers move to `map` in N32 step 2. A map
  keyword with a value of the wrong kind (for example `hover_color="#zzz"`) is now an error when the look is made.
  `roadstyle_look::color::Color` is one colour value: "#rrggbb", "#rgb" or a CSS name, or a MapLibre colour text (`rgba(...)`).
- **The level editor in a page with no server.** `makeArea(edges, options)` (roadstyle-wasm; `roadstyle::level_area::make_files` in
  Rust) makes a level area's roads.parquet, pairs.csv and edits.csv in memory, the same bytes as the folder form. `duckosmPlan` gives
  the query `level_edges`, the edges of a duckOSM file's level area (duckOSM's `load_roads`, the same rows and columns on Monaco). The
  editor is a module, `static/dashboard/editor/level_editor.js`: `levelEditor({map, container, pkg, store})` on a host's map or one of
  its own, with `browserStore` (the files in the browser) or `httpStore` (`roadstyle serve`), the event `"solved"` (levels.csv and the
  map's table) and downloads of edits.csv and levels.csv. `roadstyle serve`'s page uses the same module. On a host map the editor's
  sources have names of their own (a host whose base map shares the roads' tile source keeps it), and the panel follows the page's
  theme (dark with the system, unless `data-theme` on `<html>` says otherwise). The engine runs in a Web Worker
  (`editor/level_worker.js`): on Tartu (64,828 edges) the longest main-thread task is 0.3 s, not 4.4 s. **A host changes one argument:**
  `levelEditor({..., pkgUrl})` (the URL of `roadstyle_wasm.js`) in place of `pkg`; the event's `draw()` gives a Promise, and `editor.roads`
  (the roads) takes the place of `editor.area`. The worker's calls are `static/dashboard/worker/call.js` (`caller`, `answer`), which the
  browser studio (`ui/studio`) uses too; a worker that stops rejects its waiting calls. On a phone the panel is a sheet at the bottom
  (`layout`: `"auto"`, a sheet up to 700 px wide; `"sheet"`; `"side"`), with a handle (one row, half, full), taps on the roads, 44 px
  targets, room for the keyboard, and a fold when a Street View or Google 3D window opens at the bottom.
  `browserStore` keeps every file in the origin's private file system, also the texts (pairs.csv of Burnaby is more than
  localStorage's 5 MB); a text that an older version kept in localStorage moves there when it is read.
- **`roadstyle:controls.filter.minzoom`** (both engines): `{class: zoom}`, the first zoom of each class of the filter panel that the
  class minzoom hides below a zoom, so a dashboard can dim such a row; null when the minzoom is off (`minzoom=False`).
- **`casing.drop_below_px`** (a profile key, both engines; default `1.0`, `0` = always a casing): no casing piece at a zoom where the
  whole casing line is narrower than this many px, so the fill draws alone there; the casing comes back at the first zoom where it is as
  wide. A bridge keeps its casing. The road layer's filter has the rule, and the tiles leave out the pieces that it hides.

### Changed
- **A path at a crossing goes under the road** (the level input, 2026-10-25). A path-class way (footway, path, cycleway, steps,
  pedestrian, bridleway, corridor) at a node where a car road goes on was a `meet`: the road's head went under the path's fill, which
  cut a notch into the road's outline and made a step in its casing (Burnaby's Canada Way at edge 1289720226#2f). Now it is a
  `crossing` (a new relation in pairs.csv: the road, the path, the road's end): the road's head there is over the path's fill, so the
  path is drawn under the road, as in OSM-Carto. Only where the other rules agree: one band (a footbridge or a tunnel mouth stays a
  meet) and the road's priority above the path's (a pedestrian street over a service road stays a meet). The solver has a crossing
  stage after the stack rules (`stages` has 5 values: stack, crossing, order, near, cost), so a bridge outranks a crossing; the answer
  gives `crossings_not_kept`. Monaco: 2,552 crossings, 2 not kept, no stack pair given up, 18 order wishes not kept (16 before);
  Tartu: 15,878 crossings, 0 not kept, 6 order wishes not kept (0 before); Burnaby: 42,424 crossings, 1 not kept. The goldens
  `monaco/rust_levels_solve.json` and `sodermalm/rust_levels_solve.json` change for this. `roadstyle_levels::PATH_CLASSES` is the one
  list of the path classes (the base map's edges and duckOSM's plan read it too).
- **A duckOSM map's base map has OpenFreeMap's colours by default: the theme "liberty".** The land, the water, the waterways and
  each landcover class have the colour of OpenFreeMap's "Liberty" style (its landcover's low opacity over its land colour, as one
  colour; a class that Liberty does not draw has its nearest class's colour). The only texture is the wetland's, as in Liberty (no
  trees in a forest): none below zoom 14, then faded in to opacity 0.5 at zoom 16, half the size, in the green of Liberty's reeds. Built-up land
  has the land colour, as Liberty draws it from zoom 12 on. The roads have Liberty's colours (orange motorways, yellow main
  roads, white minor roads), the railways its grey, and the buildings are lighter and show from zoom 14 ("osm": 15). The old look is the
  theme "osm" (`duckosm.page(db, theme="osm")`; `BaseMap { theme: "osm", .. }`). A theme can now take a texture away (`null` in
  `landcover_pattern`) and set how the textures draw (`landcover_pattern_style`: `minzoom`, `opacity` by zoom, `color`,
  `darken`, `pixel_ratio`); with no `landcover_pattern_style`, a theme draws its textures as before.
- **The level editor starts from the map's levels** (2026-10-25): `levelEditor({..., levels: {csv, edge_hash}})` takes the levels that
  the host's map has (duckOSM's `visualization.edge_levels`, with `edge_levels_meta.edge_hash`) and starts from them with no solve,
  when the hash is the area's; else it solves the whole area and `editor.answer().resolve.why` says why. `saveArea(store, area,
  edge_hash)` and `areaIsFor(store, edge_hash)` let a page make the level area only when its edges changed. On Burnaby (151,770 edges)
  the first open had a solve of 5.2 s and the level area of 3.7 s that the map had already done (docs/rust/browser.md).
- **The level editor solves less** (2026-10-25). A cap or head change runs no solve (they are drawing only, as the Python editor has
  them since 2026-10-08): the panel saves it at once, with no "Apply and solve" (the list and the button stay for relation edits, which
  solve locally). The editor starts from the stored levels when `levels_info.json` names the same inputs by content: `inputs` is the
  SHA-256 of `roads.parquet`, `pairs.csv` and `edits.csv` (`roadstyle_levels::inputs_key`; `roadstyle levels solve` writes it too).
  Before, it compared the files' times (also of `heads.csv`), so a page that writes the area again on each open (duckosm-rust's) solved
  the whole area on each open.
- **An unknown keyword of `render_edges` gives a warning** (T3), with the nearest known name: "render_edges: unknown keyword
  'colour_by' (did you mean 'color_by'?); it does nothing". Before, `render_edges` ignored it with no message. From roadstyle 0.27.0
  it is an error. The rule is one function, `roadstyle::options::unknown` (Python: `_rust.unknown_keywords`), which the MCP server's
  option check uses too, in place of its own list. `band_col` and `order` are now an error with both engines (before, the Rust engine
  ignored them).
- **The wasm module grows its memory by a quarter step** (`roadstyle-wasm`): when it grows, it takes a quarter of its size ahead (16 to
  64 MB), not its whole size (16 to 256 MB). Monaco: 110 MiB to 68 MiB after the map's two stages; Tartu: 221 MiB to 197 MiB, and 340 MiB
  to 138 MiB after the first style in Chromium, which is not slower (Tartu 1.7 s to 1.4 s). `liveBytes()` gives the bytes held and their
  peak, and `growSteps()` the growth steps, beside `memoryBytes()`. **To check:** Edge's first-style time on Windows with the quarter step
  (the step ahead was made for Edge's slow memory growth); this was not measured.
- **An input column `casing_level` or `fill_level` is the level input** (both engines). With no level keyword, the engine reads the
  input's `casing_level`, `fill_level`, `casing_start` and `casing_end` (duckOSM's stored levels) and does not solve. Before, it solved and
  wrote over them. The browser's `levels: "tags"` or `"solve"` (Rust engine) still computes them; an input column with one of these names
  is then kept as `__rs_kept_<name>`, with a warning. Computed positions are not written into the caller's table; the outputs give them
  under the same four names, after the road's columns (docs/reference/contract.md, "The drawing positions").
- **The engine's properties have one list** (`roadstyle_model::mark::Mark`, 64 names): `reads.json` is made from it by a test, the
  model no longer reads the page's file, and the engine has no global table of names (R17). A road's computed values (`Draw`) take 80
  bytes, not 288 (Tartu: 13 MB less in use after stage 1).
- **The Rust engine and the facade have typed errors** (target (e)). `roadstyle_engine::Error` has the kinds `Column` (with the
  column), `Options`, `Data`, `Limit` (what it counts and the most), `Unsupported` (the part that this engine does not draw) and the
  look's, the levels' and the model's errors; `roadstyle::Error` wraps each crate's error and has `Options`, `File` (with the file) and
  `Edits` (the level editor's input). No public function of the two crates gives a `String` error now. The messages name no binding:
  the Python binding adds "use engine='python'" to an `Unsupported` kind. A test feeds roads with a line of one point, a line of two
  equal points and no geometry through both stages: no panic.
- **The dashboard reads `filter_control` and `legend` from the page's options** (N32 step 2): they are page keys, with render's
  defaults (true). The style keeps the facts (`roadstyle:controls.filter`, the legend data in `roadstyle:color_options`). A style made
  before has its own `controls.filter.on`, which stays when the page gives no `filter_control`.
- **The Rust engine's style has no page keys `filter_control` and `legend`** (N32 step 2): the page gives them in its options
  (`RS_OPTIONS.filter_control`, `RS_OPTIONS.legend`, default true). `roadstyle:controls.filter` has no `on`, and a lone data styler's
  legend is always in `roadstyle:color_options`. A host page that gives neither shows both boxes.
- **One style writer** (T4 step 2, audit D3, N29, D11): `Styled::style_with(SourceMode)` and `write_style(w, SourceMode)`, where
  `SourceMode` is `Inline { maxzoom, tolerance }` (render's `data_maxzoom` and `data_tolerance`: keys of the writer, not of stage 1) or
  `Files(ext)`. Stage 1 no longer sets the two keys on its sources; the page takes them from its keys. The page reads the palette
  swatches of its views from the road table's rows (it wrote the table and parsed it again), and the road table is written with no
  JSON tree for each row. The outputs are the same, byte for byte.
- **`export` is a map option** (`MapOptions.output.export`; T4 step 2): it changes stage 1 (the roads source with its pick and
  highlight layers, the export's arrows, the controls), so it is in the look's `map`, not a key of the style writer.
- **Stage 1's output is `Styled`** (Rust: `roadstyle::sources::Styled`, was `Sources`; T4 step 1, audit N15). The roads are in their own
  field and not in the source list, so `Src` has no `Roads` variant. `Styled::shown()` gives the style's sources in order (the roads
  first when the style has them), and `Styled::source(name)` gives one of them. The bindings' classes keep their names.
- **Look version 2: `map` in place of `args`** (version 2 was not released; N32 step 2). A look file has the typed map options
  (`map`) and the sections, and no page key: the page takes its keys (`name`, `basemap_switcher`, `sidebar`, `views`,
  `hover_delay_ms`, ...) from its caller. Rust: `page_from`'s `given` has the call's keywords (the Python binding and the CLI give them).
  `Look` has no JSON views of version 1 (`theme`, `config`, `args`, ...). The call's other keywords are in `Look::other`, in memory only.
  `roadstyle::options::unknown` gives each keyword that no part reads, with the nearest known one. `Look.part()` (Python) gives "map",
  "sections", "palette", "settings", "features", "other" and "base_map_page" ("args", "config" and "theme" are gone).
  `roadstyle:interaction.hover_delay_ms` is the look's default, and `roadstyle:controls` has no `box_layout`: both are page keys.
  `simple=False` is still an error (Unsupported::FullLook). Looks of version 1 and 0 are read as before.
- **The Roads box dims a class that the map does not draw at this zoom.** With the class minzoom (the default since 2026-10-25), a
  class row is dimmed below its first zoom (`roadstyle:controls.filter.minzoom`), with the title "from zoom N". Before, the box listed
  the hidden classes as if they were drawn.
- **The tiles go to zoom 18** (both engines; `tiles.maxzoom`, was 15). The map scales the last zoom's tiles up, and the casing
  pieces' cut points round to that zoom's grid, so at zoom 21 and 22 a casing piece stood up to 4–5 px off its fill: thick on one
  side, missing on the other, with notches where the pieces meet. At 18 it is about 1 px. The archive of a tiled page doubles
  (Tartu: 13.3 MB to 26.7 MB). A planet build chooses its own last zoom.
- **Minor roads are hidden below their class's zoom by default** (both engines), as in OpenMapTiles and OSM-Carto: `minzoom` is on
  (the profile's table: residential and unclassified from 13, cycleway, track and pedestrian from 14, service, footway and path from
  15, tertiary from 11; motorway to secondary from 4 to 9). **The old look: `minzoom=False`.** `minzoom=None` now means the table too:
  a caller that passed `None` to draw every class at every zoom must pass `False`. Also on by default: `casing.drop_below_px` 1 (see
  Added). Tartu, one 1280 × 800 view at zoom 12: 5.6 MB to 1.2 MB of tiles (the largest tile 389 KB), made about 6 times faster.
- **The tiles read the zoom rules from the style** (both engines). A tile leaves out a feature that every layer drawing its source
  hides at every zoom of that tile, by the clauses `[">=", ["zoom"], E]` of the layers' filters: the class minzoom (`minzoom=True`) and
  `casing.drop_below_px`. The tiles of the last zoom keep every feature. Python's `build_pmtiles` takes `layers` (the style's) in place
  of `class_col` and `minzoom_table`. With `minzoom=True`, a source that a layer draws with no minzoom clause (the full look's
  `roads-highlight`) keeps every class in its tiles.
- **Smaller tiles** (both engines). The sort key `__rs_s` of a piece is an integer: 100,000,000 for each step of the key and 1 for each
  road (before: the key + the road × 1e-8, a double). The order does not change, and the step of a painted road is 50,000,000. A tile
  keeps no `__rs_*` flag that is false (every reader takes a missing flag as false), and the pieces (the tile layer `simple`) have no
  MVT id: the source's `promoteId` (`__rs_edge`) is their feature id. The map does not change. Tartu, one 1280 × 800 view (`bench_tiles.mjs`, wasm in Node, the middle of three runs): z12 7.1 MB to
  5.6 MB in 130 ms to 119 ms (the largest tile 3,268 KB to 2,529 KB), z14 6.6 MB to 5.3 MB in 130 ms to 115 ms.
- **A source's tiles start at the zoom where it is drawn** (both engines). Its first tile zoom is the first zoom at which a layer of
  the style draws it, not later than the tiles' last zoom; a source that no layer draws keeps its rule. The base map's buildings and
  points (drawn from zoom 15 or 16) are no longer in the tiles of zoom 6 to 14. The map does not change. Tartu, the tiles of one
  1280 × 800 view (`rust/roadstyle-wasm/bench_tiles.mjs`, wasm in Node): z12 8.6 MB to 7.1 MB (the largest tile 3,863 KB to 3,268 KB),
  z14 7.8 MB to 6.6 MB, made in 10 to 14 % less time; z15 does not change.
- **roadstyle's files have one copy, the crate roadstyle-assets** (audit N25). The profiles and palettes, the base map's files,
  `cmaps.json`, `basemaps.json`, `defaults.json`, the sprite, the dashboard's JS and CSS, the popup files, the page templates, the
  level editor's page and the vendored MapLibre moved from `src/roadstyle/{data,static,templates,vendor}/` to
  `rust/roadstyle-assets/files/`, with the same names under it. Each crate takes its files from there at compile time
  (`roadstyle_assets::text!`): a wrong name does not compile, and a binary has only the files that it names (the wasm module does not
  change). No crate builds in a file of `src/roadstyle/` now, so the crates can be packed (`cargo package`). Python has no copy: it
  asks the extension (`roadstyle._assets`, `_rust.asset(name)`), so a source checkout needs the built extension. The npm package
  `roadstyle-dashboard` packs from `rust/roadstyle-assets/files/static/`. The level editor's wasm package is now built to
  `$CARGO_TARGET_DIR/editor-pkg/` (rust/roadstyle-wasm/build_editor.sh).
- **Deprecated: the old paths `src/roadstyle/static/dashboard/`, `popup.css`, `popup.js` and `level_editor.html`.** They are a
  generated copy (`rust/roadstyle-assets/sync_old_paths.py`, checked by a test) for one release, for a page build that copies them
  from a roadstyle checkout. They go in roadstyle 0.27.0. They are not in the wheel.
- **`roadstyle-levels` is a leaf crate** (audit N26): its only dependencies are rstar and sha2, 17 crates in all (it was 49, with
  Arrow through roadstyle-model). The road flags' rule (`NO`, `yes_text`, `layer`, `level`, `directed`, `sql_yes`) is
  `roadstyle_levels::flags` now; `roadstyle_model::flags` re-exports it with the JSON value's `yes` and `maplibre_yes`. duckosm-rust
  can take the levels alone. CI fails when the levels depend on more.
- **`cargo test` at `rust/` builds 113 crates in about 1 minute, not 195 in 5** (review D1). The programs `roadstyle-cli` and
  `roadstyle-snapshot` (bundled SQLite, headless_chrome) are not default members: CI tests them in a step of their own (`-p`). Fat LTO
  and one codegen unit moved from `release` to a new profile `dist` (`inherits = "release"`), which the wheels (`maturin --profile
  dist`) and the wasm packages (`build_editor.sh`, `npm run build`) use. `roadstyle snapshot` is the default feature `snapshot` of
  roadstyle-cli.
- **`roadstyle_levels::ROADSTYLE_VERSION` is the crate's version** (review D13): it said 0.24.2 in 0.25.0, and duckosm-rust writes
  it into `edge_levels_meta.roadstyle_version`. No level check reads that value (they compare `edge_hash` and `n_edges`).
- **A level area's roads.parquet has the ids as Int64** (audit N28, both engines). `road`, `edges` and `reversed` are Int64 and
  list<Int64>, duckOSM's BIGINT edge ids, written by `make_area` in Rust and in Python (`roadstyle.level_area.write_roads`; an id
  column of text, which only the Python engine takes, stays text). The readers take both, so an area made before still opens:
  `read_roads` (new) and the editors give the ids as text in memory. `rs.level_input` keeps its in-memory frame as text, because
  duckosm-rust/tools compares the ids as text (a frozen repo). The level editor's answers are typed in Rust (`Answer`, the conflicts),
  and the program's `levels solve` reads them without a JSON parse back. The page's JSON does not change.
- **The program reads GeoJSON, Shapefile and GeoPackage roads** (audit N18). `roadstyle sources`, `page` and `levels make` read
  the roads by the file's extension (`.parquet`, `.geojson`, `.shp` with its `.dbf` and `.prj`, `.gpkg`) through roadstyle-io's
  readers. Before, they read only GeoParquet, though the program was built with the GeoPackage reader. Another extension is an error
  that names the file.
- **`serve` is a crate of its own, `roadstyle-serve`** (audit N17). The program (`roadstyle serve`) and the Python binding
  (`roadstyle._rust.serve`) call it, so the Python extension no longer builds roadstyle-cli: 105 crates, not 170, with no
  headless_chrome and no C SQLite. httparse (=1.10.1) parses the request line and the headers in place of the hand-written parser;
  tiny_http 0.12.0 was not used, because it has no limit on them. The limits and checks do not change (127.0.0.1, Host, Origin, 64 KB
  of headers, 16 MB of body). New: more than 64 headers is 431, a PUT with no Content-Length (a chunked body) is 411, a request that is
  not HTTP is 400, and each `serve` call answers with its own area's name (before, a second call in one process kept the first name).
### Security
- **The page does not run a script from its data** (audit N23), in both engines. The dashboard put road names, column values and the
  labels of overlays and legends into HTML with no escape, so a road named `<img src=x onerror=...>` ran a script on every page. Now one
  `_esc` (`static/popup.js`) escapes them, at each place. The page writers (`render_web._script_json`, `page.rs` `script_json`) write each
  `<` of the JSON in a page's `<script>` as `\u003c`, so a data value with `</script>` in it (a legend's label) cannot end the script
  either. The HTML that the page's author gives (`side_panel_html`, a sidebar's template, `rsInfoShow(html)`) is not escaped:
  `docs/design/dashboard_module.md`, "Trusted inputs".

### Fixed
- **A tap on a phone picks one road in the level editor** (2026-10-26): the dashboard's pick and the editor's tap line both picked, so
  the second pick could cancel the first road or add a road beside it (or a road "undefined"). The tap line now picks only when the
  dashboard picked nothing for that tap, with the road of the road table's row; the panel ignores a pick with no road.
- **A duckOSM map's base map no longer draws outside its area.** The cut of a duckOSM file keeps the whole ways and relations that touch
  its area (osmium's complete-ways strategy), so a river, its islands or a wetland reached kilometres past the boundary line, and the
  page drew them there. Every base-map feature is now clipped to the area's boundary (`main.boundary`, the row of the layer
  `landcover`, kind `background`): a polygon is cut, a line keeps its parts inside, a point is kept when it is inside, and a feature
  wholly outside is dropped (`roadstyle_io::duckosm::clip_to_boundary`, in Rust with `i_overlay`: the page, the Python reader and the
  tiles get it once; no DuckDB spatial extension). A file with no boundary is not changed. Burnaby: 64,416 -> 64,273 features in 373 ms;
  Tartu: 31,635 -> 31,526 in 29 ms; Monaco: 2,571 -> 2,536 in 16 ms. The reader also reads a boundary table that has no `osm_id` or
  `name` column (the boundary of a boundary file: before, its row was skipped and nothing could be clipped). The goldens of Monaco's
  style and tiles changed at the boundary only (35 features are beyond it), and the test of the sea at the tile edge now asserts the
  opposite: the sea beyond the boundary is cut.
- **The studio's Dashboard and Report pages have their sidebar again.** Since the page keys came from `given` only (N32 step 2), the
  wasm page (`makePage`, `Roads.page`) lost the page keys of its call (`sidebar`, `popup_mode`, ...). One function now makes them,
  `roadstyle::page_options::given_of` (the look's other keywords, and `name` and `road_popup` of the call), for the wasm page and for
  Python's page (`_engine.page_given`, through `_rust.given_of`), so the same keywords give the same page.
- **A live style on a host's own map has its global state.** The dashboard sets each value of `roadstyle:state` that the map does
  not have yet (at the start and in `setStyle`), and keeps the values that the map has. Before, a host that added a live style's
  layers to its own map (whose style has no such `state` block) got MapLibre errors, unless it set the values itself.
- **The 3D buildings of a duckOSM file have the height of all the digits of their tags.** The reader's SQL
  (`roadstyle_io::duckosm`, for Python and the browser) read a tag as `tags['k'][1]`. In DuckDB 1.5 and in duckdb-wasm, `tags['k']` is
  the text, so `[1]` gave its first character: `building:levels` "25" was "2", and the building was 7.32 m high, not 91.5 m. The SQL
  now reads `map_extract(tags, 'k')[1]`, which is a list in every DuckDB version. On Monaco, 104 buildings have a tag with two or more
  characters.
- **A road is picked again on a page whose style has no interaction contract** (a host's `makeStyle`, the duckosm-rust page, the
  level editor). Since R7 the dashboard picked a road only on the layers of the option `pick`, which only a style with the contract
  has: on the other pages no road had a hover, a tooltip or a click (`rs:select`), and Street View waited for a click. With no `pick`,
  the dashboard picks on the road layer of simple mode again. A test moves and clicks the real mouse on both kinds of page.
- **Two readings of a duckOSM file at the same time on one connection no longer break each other** (the duckosm-rust page: "Table with
  name e does not exist!"). The reader's temporary tables have the run's own names (`duckosmPlan`'s optional `run`, returned in
  `"run"`; each base-map layer's `"table"`; `"drop"` drops them), and `duckosmFeaturesSelect(specs, run)` takes the run. `roads_sql.js`,
  `features_sql.js` and Python's `duckosm.read` use them.
- **On a phone, the boxes start folded.** On a screen 700 px wide or less, the Roads, Layers and Legend boxes start folded,
  as the side panel starts closed; a tap on a box's title opens it. Before, the Roads box of a page with the default options
  covered about half of the map at 390 px. A wider screen does not change.
- **A look colour "#fff" no longer crashes `export_look`** (review D4: a panic in Rust, an abort in the browser). One colour module in the
  look crate (`roadstyle_look::color`) reads every colour of the look: "#rrggbb", "#rgb" and a CSS colour name; any other "#..." text is
  an error that names it. One mix rounds half up for the look and the export (the base map's look rounded half to even: some of its
  casing colours move by 1 in one channel).
- **The duckOSM reader reads a file with no `private_edges`** (an older file, granville_island): the union typed its `access` as an
  integer, and the roads failed with "Could not convert string 'bus' to INT32". mapstyle's SQL had the same fault. And the reader's plan
  gives the base map's queries also for a file with no network ("roads" is null, "roads_error" says why).

### Dependencies
- **The `numeric` extra no longer installs matplotlib.** Only the colour ramps used it, and they are data now
  (`data/cmaps.json`). A matplotlib colormap name still works for `cmap`. branca stays: folium's page elements use it.

### Changed
- **The dashboard tests no layer id for a prefix** (R7). The road filters act on the layers of the road roles (`sources`, `roadstyle:sources`), and a road is picked on the layers of the new option `pick` (`roadstyle:controls`). A deck is known by its role `decks`.

- **The colour ramps have one source for both engines**: `src/roadstyle/data/cmaps.json` (branca's 269 schemes and colour names, and the
  180 matplotlib colormaps at 9 stops). Python's `ColorRamp` reads it, as roadstyle-look does, and no longer asks branca or matplotlib:
  all 445 ramps give the same colours as before (tests/test_colors.py).
- **The look's and the readers' errors are typed** (Rust only). `roadstyle_look::Error`: a saved look that is not read, a later look
  version, wrong options, an unknown name, a YAML file that is not correct, an image that is not read. `roadstyle_io::Error`: bytes that
  are not a file of the kind, data that the call cannot use, a wrong argument, stored levels that are missing or of other edges, a CRS
  that is missing or not read, a Parquet writer that stopped. Each has the same message text as before; `String::from(error)` gives
  it, so a caller whose errors are text keeps its `?`. Python and JavaScript show the same messages.
- **The road model's and the tiles' errors are typed** (Rust only; docs/design/target_architecture.md, T3). `roadstyle_model::Error`:
  a column that the model does not take (`Column`, with the column's name: a column type that it does not read now names its column)
  or a geometry that it does not take. `roadstyle_tiles::Error`: tile settings that are not correct, or an archive with no tile
  (`Empty`). Both enums are `#[non_exhaustive]`. Tile zooms after 24 (MapLibre's last zoom), a first zoom after the last and a buffer
  below 0 are errors: before, a `maxzoom` after 31 stopped the program (an overflow in the archive). `Tiles::new`, `tile_stage` and
  `Tiles::archive` return a `Result` (`archive` gave `None` both for bounds that are not longitude and latitude and for no tile).
- **A road's key is a type: `roadstyle_model::RoadKey`** (Rust only; docs/design/target_architecture.md, (b) item 4): `table << 32 | row`,
  below 2^53 while the table is below 2^21 (`RoadKey::TABLES`; a larger table is `Error::Key`). The engine writes the keys of the
  roads (`__rs_edge`, `__rs_edge2`, the decks' `__rs_edges`, the slots) through it and reads a row back from a key. A build has one
  table (0), so a key is its road's row and the output does not change.
- **The column keywords are roles, not renames** (Rust only; docs/design/target_architecture.md, (b) item 2, audit R6 part 3):
  `highway_col`, `bridge_col`, `edge_id_col` and the other 12 resolve one time to column indexes (`roadstyle_model::Roles`). The stages
  read a role's cell by its index and the road layers write the table's own name in their expressions, so the engine renames no column
  in or out (`ColumnMap`, its `__rs_kept_*` columns in between and the output name maps are gone). **A keyword that names a column the
  roads do not have is an error** (`roadstyle_model::Error::MissingColumn`, with the nearest column names, for example `highway_col: the
  roads have no column fclas (the nearest: fclass, class)`); before, the keyword was not used, and the engine read the column of the
  contract name (`highway`) when the roads had one. The outputs do not change (the goldens are equal).
- **One fixture, three languages, one hash** (docs/design/target_architecture.md, (i) item 6): the wasm package in Node
  (`rust/roadstyle-wasm/cross_language.mjs`) gives Monaco's style and road table with the size and hash of the native golden
  (`monaco/rust_style.json`), as the Python binding does (`tests/test_binding.py`). CI runs it in the Rust job on the dist build that
  the job makes already. The wasm `Look` has `withArg(key, value)` and the wasm `Sources` has `style()`, as the Python binding has.
- **The level editor's road table is lean**: the worker writes only the fields that the page reads of a row (the dashboard's
  `reads.json`, `table`), live data's id and the road that a click picks. On Tartu (64,828 edges) the table is 27.0 MB, not 49.2 MB, and
  its parse takes about 64 ms, not 107 ms (the open time stays about 5.6 s). `write_road_table(s, fields, w)` (Rust), `road_table(fields=None)`
  (Python) and `roadTable(fields?)` (wasm) take the field list; with none they write every field, as before.
- **The base map goes through stage 1 as typed tables** (audit R10, step 2; docs/design/r10_feature_table.md). The Rust engine reads
  features.parquet into one table (Arrow columns and one coordinate buffer), cuts the sea out of it, and keeps each base-map layer as a
  table until it writes the GeoJSON text, not a JSON tree for each feature. The output is the same bytes (the styles, the files and the
  tiles of Monaco and Tartu). On Tartu, stage 1 needs 284 MB, not 403 MB, and the base map's part of make_sources takes 58 ms, not 115 ms. Stage 2 cuts the tiles from the tables too: make_tiled takes 1,752 ms, not 2,074 ms, and 344 MB, not 483 MB.
- **export_look: the yes/no tags use the engine's rule** (audit R6, both engines). A oneway, tunnel or bridge value is yes unless it
  is missing or "", "no", "false" or "0" (lower-cased), as on the map that the engine draws. Before, the exported look had lists of
  yes values, so tunnel=covered and other values not in the lists were not tunnels in it. Of Monaco, Södermalm and Tartu, only
  Tartu's 6 edges with tunnel=covered change (edge_id 362803906715553762, 2028099516943553165, 2430057063666112407,
  4366746885451034747, 6872884880915285120, 7467383434792342616): they are now tunnels in the exported look. The engine's own
  yes/no check (roads.rs) uses the same rule (`roadstyle_model::flags`).
- **Python gives the roads to the Rust engine as an Arrow table, not as GeoParquet bytes** (audit R15). The binding
  (`roadstyle._rust`: `make_style`, `make_sources`, `Tiler`, `compute_levels`, `make_area`) reads any object with
  `__arrow_c_stream__` (GeoPandas' `to_arrow`, a pyarrow table, DuckDB's `arrow()`) through the Arrow C stream interface. Bytes are a
  `TypeError`. The output does not change. On Tartu (64,828 edges), `compute_levels(method="tags")` takes 66 ms, not 123 ms: there is
  no Parquet encode in Python and no Parquet decode in Rust. `duckosm.read` gives Arrow tables. In Rust, `roadstyle_io::read::roads_from`
  and `table_from` read Arrow batches, and the facade has `tiled_of` and `features_of` for roads that a reader gave.
- **The Rust engine makes the whole page in one call** (audit R3). `roadstyle::page_options::page_from(roads, look, options, given)`
  runs stage 1, the arrows or the tiles, the views and their palettes, builds the options of `rsDashboard` (typed: `page::PageOptions`)
  and writes the page. Python's `render_edges(engine="rust")`, the new command `roadstyle page` and the browser's `makePage(roads,
  look, options, given?)` call it. Python gives only what it alone knows: the data steps, the look's options, the base maps' keys and the
  Google Maps key. A view's palette resolves its look in Rust (Python makes no extra looks). The page writer gzips the road table and
  the big sources itself; the two engines' pages are the same byte for byte but these blobs, which are the same when read back.
- **`rust/roadstyle-wasm/bench.mjs` measures the browser's path** in Node: `makeSources` and `tileSources` with the base map, and the
  wasm memory after them (Monaco 110 MiB, 7.0 KiB for each road; Tartu 213 MiB, 3.1 KiB). docs/rust/parity.md has the table, and the
  target architecture's (j) the memory target for each road in the browser.
- **A test that the Python binding passes the output through** (`tests/test_binding.py`): on Monaco, the binding's style, road
  table and page are the Rust facade's texts byte for byte (the hashes in the Rust goldens, which `tests/areas.rs` makes). A page
  gives the CARTO no-key warning once, not once for each CARTO base map of the switcher.
- **The areas' goldens are the Rust engine's own** (2026-10-24: the Rust API is the design). `tests/areas.rs` checks the style and
  the tiles of Monaco, Södermalm and Tartu against summaries in git (`rust_style.json`, `rust_tiles.json`, about 2 KB each), which
  `ROADSTYLE_BLESS=1 cargo test` writes. The comparisons with Python's `golden_style` and `golden_tiles` are gone; the levels, the
  colour cases and the looks are still checked against Python.
- **`examples/bench.rs` measures the stages** (review 4, D9): the time, the peak memory and the memory after each stage, on Monaco
  and Tartu (`cargo run --release -p roadstyle --example bench`; the numbers are in docs/rust/parity.md). The archive (PMTiles) and
  the CLI's XYZ folder make each tile once, with no cache (`Tiles::build`; `Tiles::tile` keeps its cache for a map): Tartu's archive
  7.2 s to 6.4 s, peak 663 MB to 596 MB, and no 68 MB of cached tiles after it.
- **One style builder, and the page writes each source once** (review 4, D3 and N29). `Sources::style_with` makes the style with
  no source's data in it, and `Sources::write_with` writes it, with each source's data written into the text as it goes. Stage 2
  (`tile_stage`) and the page (`page_from`) use them: no source is cloned, written and parsed back any more. The page's JSON is
  `serde_json`'s compact text, each `<` as `\u003c`; Python's `json.dumps` copy in Rust (`pyjson`) is gone. On Tartu, the Rust page:
  peak memory 1.91 GB to 0.60 GB and 4.1 s to 2.5 s (no gzip), 1.84 GB to 0.42 GB and 6.3 s to 5.5 s (gzip); `make_tiled` stays
  at 173 MB (it tiles every source).
- **An exported style tells an app's dashboard its roads** (audit 3, N27, both engines). `export_style`'s metadata has
  `roadstyle:sources` (the road roles) and `roadstyle:controls.pick` (the layers that a road is picked on), from its final layers, as a
  live style has them. A dashboard on an exported style finds and picks the roads with no layer-id prefix.
- **The Rust tests compare with Python's own output again** (audit 3, N27). The goldens are made again with today's Python
  (`goldens-2.tar` on the pre-release `rust-test-data`; `goldens-1.tar` stays for the older commits), and the test helper that
  rewrote the old goldens (`as_decided`) is gone.
- **The dashboard gets its road layers from the engine** (R7, both engines). `roadstyle:sources` has only the road roles: the
  overlays (`ov<i>`) are in their own list, `overlays`, and the boundary is not a road. The new control `pick` lists the layers that a
  road is picked on: `roads-simple` (the full look: its fill layers) and the 3D decks' tops, not their casing.
- **`roadstyle:controls` has no page keywords** (rule 5, R3). It has the facts of the look and of the roads that a host's dashboard
  needs (the filter panel, the overlays, the tunnel look, `select_color`, `pitch_3d`, ...). `tiles` and `views` are not in it any more:
  they are the caller's page keywords, which the page gives in `RS_OPTIONS` and a host gives to `rsDashboard` itself.
- **`sidebar="dashboard"` or `"report"`**: the bundled sidebar of `render_dashboard` and `render_report`, in both engines. It sets
  `name`, `basemap_switcher`, `filter_control` and `road_popup` where the call gives none (`pages.SIDEBAR_DEFAULTS`). The two
  functions now pass `sidebar=` to `render_edges`, so the Rust engine makes these pages too, and the CLI with `--sidebar`.
- **The page has its options in one object** (audit R3, step 1, both engines). The template's 38 placeholders of the dashboard's
  options and the camera are one `__RS_OPTIONS__`: the JSON object `RS_OPTIONS` has the options of `rsDashboard` and `camera`
  (`center`, `pitch`, `bearing`, `max_pitch`, `bounds`), and the page calls `rsDashboard(map, {...RS_OPTIONS, style})`. The page
  writers fill in the frame's four tokens in one pass, so a value is not read again. A script that read the page's text
  (`maxPitch:70`, `\n  tiles: true,`) reads `RS_OPTIONS` now.
- **`js/roads_sql.js` and `js/features_sql.js` run the SQL of `duckosmPlan`** (roadstyle-io's `duckosm.rs`), the one copy that
  Python runs too. They have no SQL of their own now. Their functions and arguments do not change, and a new `readCatalog(q, catalog)`
  gives the catalog that `duckosmPlan` reads. Load the module (`init()`) before you call them. On Monaco they write the same
  `roads.parquet` (stored levels and tags, every mode) and `features.parquet`, byte for byte, as before.
- **The simple look reads the colour of `rsColor` and `rsColorBase` from the feature state `rs_c` only** (audit N8, part 2, both
  engines). The fill is the active option's colour under `rs_c`; an item's colour is `rs_c`, else its own; a painted road sorts on top
  by the global state `rs_top` (the rows that `rsColor` painted, start value `[]`). The state has `rs_top` in place of `rs_colors` and
  `rs_base`. The full look (`simple=False`, Python only) keeps `rs_colors` and `rs_base`.
- **Every style reads a road's colour and width from the feature state** (audit N8, both engines). The road layer reads
  `["coalesce", ["feature-state", "rs_c"], <baked colour>]` and each width and offset stop × `["coalesce", ["feature-state", "rs_w"], 1]`,
  in every style, not only with `live_data`; `live_data` now only adds the metadata `roadstyle:live` and the page's option `live`.
- **`rsColor` and `rsColorBase` write the feature state `rs_c`** (audit N8, the dashboard). A road gets one colour on the row that draws
  it: the colour of `rsColor`, else that of `rsColorBase`, else that of `rs.setData`. A road of a two-way pair drawn as one line
  (`__rs_dup`) gets its colour on its twin's row. The rows that `rsColor` painted are in the global state `rs_top` (a list of rows, with
  no colours), which the sort key reads: a painted road stays on top of the others of its level. The global states `rs_colors` and
  `rs_base` (a colour for each road, which made MapLibre lay out every tile again) are not written any more on the simple look. The full
  look (`simple=False`) keeps them until it is removed.
- **The base maps are a data file**, `src/roadstyle/data/basemaps.json`: one list for Python (`roadstyle.basemaps.BASEMAPS` and the
  switcher's default set) and the studio in the browser. The values are the same as before.
- **The look is a crate of its own, typed and versioned** (`rust/roadstyle-look`, design step (c), audit R16). `Look::resolve` makes
  the look one time from the palette, the profile, the settings and the keywords; `Look::from_json` reads a saved look of version 1 or of
  version 0 (the `look.json` of 0.25.0, with no `schema_version`). A look of a later version, or an unknown key, is an error that names
  it. The look has `schema_version: 1`; all else in it is as before, and every style is the same (the Rust goldens, Monaco and Tartu).
  The engine reads the typed parts that the look makes one time (the road width model, the class styles, the slots and the decks), not
  the JSON again in each stage: before, one `make_tiled` parsed the look 3 times and made the width model 4 times. The look crate and
  the road model do not depend on each other.
- **The bindings take a look handle, not its text.** JavaScript: `resolveLook(options)` gives a `Look` (`makeLook` is its old name for
  one version), `Look.fromJson(text)` reads a saved look, and `makeStyle`, `makeSources`, `new Tiler` and `exportLook` take the `Look`.
  Python (`roadstyle._rust`): `resolve_look(options)` and `Look.from_json(text)`, with `json()`, `part(key)` and `with_arg(key, value)`.
  **A host that passes the look's text** (the duckosm-rust map worker, the GeoLibre plugin's worker) changes one line when it moves to
  this version: `makeStyle(roads, Look.fromJson(lookText), ...)`, and the same for `new Tiler(...)`.
- **The engine has no hidden state between calls** (audit R17). The class filter's column goes with the roads through the stages, and
  the warnings come back with the output (`Sources::warnings`, the third value of `make_tiled`), not in thread-locals; the user's own
  profiles and palettes go through the look's resolution. A colour option's fill name uses the one table of property names. The Python
  binding keeps the warnings of its calls for `take_warnings()`, so the Python warnings do not change. The property names' table
  (`props::intern`) and the level solver's cache stay global for now: the first is part of R11, the second belongs to the level solver.
- **The road layer reads its class tables by an index** (R8, both engines). Each width and offset table over the classes is one
  `["at", ["get", "__rs_ci"], ["literal", [...]]]`, and each feature of `simple` has its class index `__rs_ci`. A piece keeps only what
  the road layer and the page read on it, so it has no `highway` any more (the page reads the class from the road table). On Tartu:
  the road layer 63.5 KB to 31.7 KB, the `simple` source 40.3 MB to 39.5 MB.
- **The features carry only what is read** (R1, both engines). A road piece keeps the properties that the layers' expressions, the
  page's modules (`static/dashboard/reads.json`), the popup and the tooltip read; a road keeps its fields and the stage values that are
  read; the road table keeps the fields, the stage values that the page reads on a row, and the fills. The GeoJSON, the GeoParquet files
  and the tiles follow the same rule. On Tartu: the page 16.0 MB to 14.5 MB, the `simple` source 58.9 MB to 40.3 MB, the `roads` source
  64.7 MB to 53.4 MB. The level editor's update in place sends its features as the page has them.
- **Every simple style can be driven by a dashboard.** The pieces have their road's row as their feature id (`promoteId: "__rs_edge"`
  on `simple`, `{simple: "__rs_edge"}` on the vector source of a tiled style), and the road layer has the glow of a selected or hovered
  road, in both engines and in every style: a page, `export_inline`, `export_style`, and a host that calls `makeStyle` or
  `makeSources` directly. Before, only a page had them, so no road glowed on a host's map.
- **A view's palette on a Rust page is a restyle in Rust.** Stage 1 runs one time. Each other palette of `views` restyles the same roads
  in memory (no second read, no second level solve, no JSON text), and the Rust engine merges the properties that differ
  (`roadstyle-engine::palettes`, as `render_web._merge_palettes`). On Tartu with two palettes: 13.4 s to 5.7 s, peak memory 1.84 GB to
  0.87 GB. A page with no views does not parse the road table in Python any more (4.8 s to 4.0 s).
- **The palette copies of a page have a fixed order.** `_merge_palettes` writes `<key>@<palette>` in the order in which the keys first
  differ, not in the order of a Python set (which changes with the hash seed). A feature gets a copy only when its feature in that palette
  has the key: a casing piece has no `__rs_fill@<palette>: null` any more. The map does not change.

### Added
- **A base-map layer's overlay entry names its 3D layer** (`roadstyle:controls.overlays[].extrude`, the fill-extrusion's id), so a host's
  dashboard finds the 3D buildings on a page, whose layers have no metadata. The dashboard reads it (`features.js`, with the page's
  prefix), not the layer metadata: before, `rsSetBuildings3D(true)` did nothing on `roadstyle.duckosm.page`.
- **`roadstyle.duckosm.page(db, mode, ...)`: mapstyle's `render_map` on the Rust engine.** The page of a duckOSM file: its roads, its
  base map and the shared dashboard with the base map's controls (modes, kinds, each layer's clicks, tooltip and popup). The keywords of
  render_map: `theme`, `paths`, `layers`, `only`, `interaction` (a layer's start `{clickable, tooltip, popup}`; a layer that the map does
  not have is a warning) and `dashboard=True` (the report page with the colour option "Modes"); the others are render_edges' keywords.
  The base map's look gives the page its base map: blank, in the theme's land colour, with the raster maps in the switcher. The route
  planner stays mapstyle's. In Rust, `page_options::page_from` takes the base map's rows (`features`), and so do the Python binding's
  `page_from` and the browser's `makePage`.
- **`duckosm.read(levels="auto")`, the default of `duckosm.page`** (render_map's rule): the stored levels when the file has
  `visualization.edge_levels`, else the engine solves them, with the warning "no visualization.edge_levels in this file: roadstyle solved
  the levels; run duckosm levels to store them". Stored levels of other roads stay an error, and `levels="stored"` stays strict (now with
  the reader's message, not DuckDB's, when the file has no table). `layers` can be a list of layer names, as in render_map.
- **What the dashboard needs to draw a duckOSM map's page** (for its port of mapstyle's page scripts): the base map's look bakes the
  restricted roads' colour (private, bus, pedestrian, delivery) into every colour option's fill (`access_col: "access"`; mapstyle's
  `layers.js` painted the same colours on the page); `roadstyle:controls.modes` gives the map's modes with their counts of roads
  (`[[mode, count], ...]`, from the map option `modes`); `roadstyle:controls.box_layout` is `"stack"` for a base map's page; and each
  base-map layer's entry in `roadstyle:controls.overlays` has its start `interactive` (mapstyle's rule: not for landcover, water, paved
  and the decoration lines) and its `kinds` with their counts, most first. On Monaco all 17 layers equal mapstyle's.
- **`rs.setData(rows, {stepped: true})`**: each road gets the ramp's nearest stop, not a colour between two stops, and the legend shows the
  same steps. SonoFlow's Daily page colours so, which lets it move to live data in the simple look with the same look.
- **The dashboard has mapstyle's page functions** (docs/design/mapstyle_page_scripts.md), found by their roles in the metadata, not by
  layer ids: `rsSetModes` / `rsGetModes` / `RS_MODES` (the roads of some modes, from `roadstyle:controls.modes` and the road table's
  flags), `rsSetKinds` / `rsGetKinds` / `RS_KINDS` (a base-map layer's kinds), `rsSetInteraction` / `rsGetInteraction` (a layer's
  clicks, tooltip and popup), `rsSetBuildings3D` / `rsGetBuildings3D` (the layers with `roadstyle:group` "buildings 3D", with a button
  and a Layers row), and `box_layout: "stack"` (the Roads and Layers boxes folded, Layers under Roads). `rsFilter` on an overlay now
  keeps each layer's own filter. The engine writes the new metadata (`modes`, the overlays' `interactive` and `kinds`, `box_layout`)
  in a later change.
- **The Rust engine reads Shapefile and GeoPackage road files** (`roadstyle-io`: `shp.rs`, `gpkg.rs`, `crs.rs`). Each gives the
  `RoadTable` of the GeoJSON reader, with the same column types. A file's CRS goes to EPSG:4326 with the rule of Python's
  `validate.to_wgs84`: no CRS is an error, EPSG:4326 stays as it is, another CRS is reprojected (proj4rs, pure Rust; an EPSG code
  through crs-definitions, a WKT text through proj4wkt). A CRS that the reader cannot read is an error that names it. GeoPackage is
  SQLite (C), so it is the feature `gpkg`, for the native programs only. The wasm package has `readShp(shp, dbf, prj?, name?)`, and
  CI fails if `roadstyle-wasm` depends on SQLite.
- **The map of one mode from a duckOSM file** (`only=True` in `roadstyle.duckosm.read`, `export_inline` and `export_style`, as mapstyle's
  `render_map(only=True)`): the `edges` and `private_edges` of one network. The stored levels were solved for every mode together, so each
  road must have its stored row (as Python's `load_area_levels(subset=True)`), else an error that names how many and one of them; then the
  look's `levels` keyword names these roads. JavaScript: `duckosmPlan(..., only)` and `duckosmSubsetLevels`. On Monaco the driving and
  walking maps are mapstyle's but for the 3D decks and, in these maps only, 87 name slots and 1 to 2 attached points of the Rust engine.
- **The base map's look for Python callers**: `roadstyle.duckosm.base_map(mode, theme=, paths=)` (the palette, the settings, the base
  map's part and the mode's map options), `roadstyle.duckosm.theme(name)` and `roadstyle.duckosm.recolor(colour, transform)`, all made
  by the Rust engine. The mapstyle shim reads them. `Look.part` also gives `palette`, `settings` and `features`.
- **mapstyle's export_style on the Rust engine**: `roadstyle.duckosm.export_style(db, out_dir, base_url=, mode=, theme=, paths=)` writes
  the map of a duckOSM file as style.json, vector tiles (the roads and the base map), the sprite and the popup's files. On Monaco its
  style.json has mapstyle's layers and sources. The Rust engine's `export_style` now writes, as Python's does, every tile with data
  (the base map can reach past the roads) and an empty file for each other tile in the roads' box, and keeps the base map's images.
- **mapstyle's export_inline on the Rust engine**: `roadstyle.duckosm.export_inline(db, mode, theme=, paths=)` reads the duckOSM file
  (`roadstyle.duckosm.read`), makes the base map's look (`roadstyle.duckosm.look`: with render_map's map options) and runs stage 1 in
  Rust. On Monaco its style is today's mapstyle style in 6 choices of mode, theme and path style, with the differences that were decided
  (ids as BIGINT, `source` and `target`, the last digit of a centroid, the PNG bytes) and one that is open: the 3D decks of the Rust
  engine are not Python's on all of Monaco (1,312 against 1,311, for the same roads). The background's land is the boundary less the sea
  in every path, as mapstyle makes it, cut in Rust (`duckosm::cut_sea`, i_overlay 9.0.1): no reader needs DuckDB's spatial extension
  (in the browser it is 6 MB and about 1.2 s). On Monaco its points are mapstyle's to 9 places; 0.2 ms.
- **A duckOSM reader with one copy of its SQL** (the mapstyle merge, step 2): `roadstyle-io::duckosm` makes the SQL that reads a duckOSM
  file: the roads of every mode with their stored levels and the columns that `render_map` adds, and the base map's tables (`features.*`).
  It is the SQL of `roads_sql.js` and `features_sql.js`. Python runs it with `roadstyle.duckosm.read(db, mode)` (the engine's input files as
  GeoParquet bytes, and the look's `levels` keyword); JavaScript gets it from `duckosmPlan`, `duckosmLevels` and `duckosmFeaturesSelect`.
  On Monaco the roads are mapstyle's roads, value for value and in the same order (plus `source` and `target`), and the base map's rows are
  the browser's `features.parquet`.
- **`rampStops(cmap, n)` in JavaScript**: `n` colours at even steps along a ramp (a branca scheme, a matplotlib colormap, or a list of
  colours), as Python's `ColorRamp(cmap).stops(n)`: for example a colour for each category of a column in the studio. The ramps and their
  data (`cmaps.json`) are now in the look crate (`roadstyle-look::Ramp`); the engine's legends use the same `stops`.
- **Roads from a GeoJSON file in Rust** (`roadstyle-io::geojson::read_roads`, for the studio in the browser). It gives a `RoadTable`, as the
  GeoParquet reader does: one row for each feature, a column for each property (Boolean, Int64, Float64, else text), and a LineString's
  points as the line. The facade's `sources_of(roads, look, ...)` is stage 1 of the roads that any reader gave. JavaScript:
  `readGeoJson(bytes)` gives a `Roads` handle (`length`, `columns()`, `sources(look, features?, planner?, name?)`). Monaco's roads as
  GeoJSON make the same style as their GeoParquet file.
- **The base map's look in Rust** (the mapstyle merge, step 1): `Look::resolve` takes `base_map: {mode, theme, paths}` (a duckOSM map's
  travel mode, its theme and its path style) and makes mapstyle's look with no Python: the mode's palette and settings (`mode_settings`),
  the theme's colours, and the base map's part of the look (the layers of `layers.yaml`, the 3D heights, the base map's style, the
  texture and icon images). mapstyle's style files are now roadstyle's (`src/roadstyle/data/basemap/`); the textures are colour masks
  drawn one time from mapstyle's `patterns.py`, coloured by the engine. The 64 looks of the GeoLibre plugin (4 modes x 4 themes x 4 path
  styles) are equal to mapstyle's (`rust/roadstyle-look/tests/basemap.rs`; a texture by its pixels). A mode's palette has a fixed class
  order; mapstyle's came from a Python set and changed with each run.
- **Live data on the web page** (R22, `dashboard_module.md`): `rs.setData(table, {key, colorBy, widthBy, ...})` joins a table to the roads by
  `edge_id` or the row and colours and sizes them through feature state, with no new style; `rs.clearData()` takes it away. It needs a style
  made with `live_data=True`. Tartu, 64,828 roads: 78 ms to set a colour on each road.
- **Live data on the road layer** (`live_data=True`, the Rust engine only). The road layer reads its colour and its width factor from
  MapLibre feature state on the road's row (`rs_c`, `rs_w`), with the baked values as the fallback. A host or the dashboard's
  `rs.setData` changes them with no new build. The pieces have the road's row as their id (`promoteId: "__rs_edge"`, also on the vector
  source), and the metadata `roadstyle:live` names the states, the default ramp and the no-data colour. Off by default: the styles of
  today do not change. With the Python engine, `live_data=True` is a `ValueError`.
- **The two stages of the Rust engine as their own calls** (docs/rust/architecture.md, "The three stages and the one call").
  Stage 1 makes the style and its sources; stage 2 cuts the vector tiles from them, with no roads and no look.
  - Python: `export_geojson(edges, out_dir, format="geojson" | "geoparquet", keep=None, **kwargs)` writes stage 1's files:
    `style.json`, one file for each source and `road_table.parquet` (every field of each road, by its row; the roads' own file has
    their drawing values only). `tile_geojson(src_dir, out, format="pmtiles" | "xyz")` makes the tiles from these files. The tiles
    are the tiles of `export_style` and of `render(tiles=True)`. The Rust engine only.
  - Browser package: `makeSources(...)` (with `fileNames(format)` and `file(name, format, keep)`), `tileSources(sources, prefix, keep)`
    (from memory, with no GeoJSON text) and `tileFiles(fileSet, prefix, keep)` (from the files, in a `FileSet`).
  - Rust: `roadstyle::make_sources`, `save_sources`, `source_file`, `tile_sources`, `tile_files`, `tile_files_with`, `tile_made`,
    `vector_style`; `roadstyle_tiles::stage::TileOptions` (stage 2's rules); `roadstyle_io::write::parquet` (Parquet and GeoParquet)
    and `roadstyle_io::read::features` (a GeoParquet file as GeoJSON).
  - Tartu: all sources 130 MB as GeoJSON files, 22 MB as GeoParquet files; the road table 3.2 MB.
- **`compute_levels(engine="rust")` takes all its keywords**: `band_col`, `order` (`"priority"`, `"class"`, a column or None),
  `band_dist`, `head_m`, `max_level`, `margin`, `min_positions` and `near_rules`. Before, a keyword not at its default went to the Python
  engine. The Rust solver has no time limit, so it does not use `time_limit`.
- **The level editor in Rust**: `roadstyle-levels edit` opens the editor page of `static/level_editor/`. The solver runs in the page
  (roadstyle-wasm `LevelArea`: Monaco loads in 75 ms, solves in 0.1 s), and the Rust program `roadstyle serve <area folder>` (the new
  crate `roadstyle-cli`) gives it the area's files and saves your changes (only `edits.csv`, `heads.csv`, `caps.csv`, `levels.csv`,
  `levels_info.json`). The panel is the same. `--engine python` opens the Python editor. The page's files are in the program (and in the
  Python extension); build the page's WebAssembly package with `rust/roadstyle-wasm/build_editor.sh` before you build them. The server
  answers only to its own address (`Host`, against DNS rebinding), saves only the page's own changes (`Origin`), and takes at most 16 MB. `solve_levels(..., engine="rust")` and `roadstyle-levels solve
  --engine rust` solve the same tables with the Rust solver (no `max_positions`, no time limit).
- **The roadstyle program** (`rust/roadstyle-cli`, docs/rust/cli.md): `roadstyle sources` (stage 1), `roadstyle tiles` (stage 2, PMTiles
  or XYZ), `roadstyle levels make|solve` and `roadstyle serve`, with the option names of the Python keywords.
- **The levels' make in Rust**: `make_area(engine="rust")` and `roadstyle-levels make` (default `--engine rust`) write the same
  roads.parquet and pairs.csv as Python's `level_input`, faster (Tartu 0.7 s, Python 13.2 s).
- Rust: `roadstyle_levels::levels(edges, options)` replaces `compute(edges, method)`. `Options` has the keywords of `compute_levels`, and
  also `fixed` (numbers that stay as they are, as `solve_levels(fixed=...)`) and `edits` (the rows of `visualization.level_edits`, as
  `solve_levels(edits=...)`). `edge_hash(ids)` is public.

### Changed
- Browser package: `roads_sql.js` has `makeRoads(q, catalog, opts)`, one time for each file, and `writeRoads(q, mode)`, which writes
  only `roads.parquet` for each mode. `edge_id` and `osm_id` stay BIGINT, and `source` and `target` (duckOSM's node ids) stay in
  `roads.parquet`. The SQL copy of the tags rule and the JavaScript copy of the edge hash are gone: `makeRoads` returns the look's
  `args.levels`, `"tags"` (the engine computes the levels with the tags rule) or the stored levels' `{edge_hash, n_edges}` (the engine
  checks them).

## [0.25.0] — 2026-10-23

**The Rust engine, as an option.** roadstyle 0.25.0 has a second engine, in Rust, inside the package (the module `roadstyle._rust`). The
default stays the Python engine: a map made with 0.24.3 is the same with 0.25.0, except for the Python fixes below. Select the Rust engine for one call with
`engine="rust"`, or for all calls with the environment variable `ROADSTYLE_ENGINE=rust`.

**The Rust engine is experimental.** The Python API that selects it (`engine="rust"`, `ROADSTYLE_ENGINE`) is stable. The engine's inside
(the crates and the functions of the WebAssembly package), the `roadstyle:*` metadata in the style and the `__rs_*` property names can
change in the next versions.

- **What the Rust engine does:** `render_edges` (the web page, also `tiles=True`, `simple=False`, `views=`, overlays and items),
  `export_inline`, `export_style` (XYZ and PMTiles), `export_look`, `compute_levels` (`method="tags"` and `"solve"`, with the defaults), the
  data colours (`color_by`, `color_table`, `color_options`, the legend) and the look (`palette`, `profile`, `settings`). Its output is the
  Python engine's output: the same style and page byte for byte, and tiles with the same features (`tests/test_engine_parity.py`, and the
  whole test suite runs with `ROADSTYLE_ENGINE=rust`). One known difference: where the two directions of one road have the same line, a
  name or arrow slot can go to the other direction (4 slots on Monaco, 10 on Tartu). The name and the arrow on the map are the same.
- **What stays Python only:** `style=` (a Styler object of Python), the `compute_levels` keywords other than the defaults, the folium and
  lonboard backends, and mapstyle's half of the look. With `engine="rust"` these give an error. With `ROADSTYLE_ENGINE=rust` the Python
  engine makes them, with a warning.
- **Speed** (Tartu, 64,828 roads, the whole web page): 19.1 s with Python and 6.2 s with Rust; with `tiles=True`, 147.5 s and 12.2 s.
- **New metadata in the style:** `roadstyle:color_options` (the legend data), and on the page's style `roadstyle:contract`,
  `roadstyle:state` and `roadstyle:controls` (the interaction contract, `docs/reference/contract.md`).
- **For the users of the Rust engine in the browser** (duckosm-rust's page, the GeoLibre plugin): the engine now follows `labels=False` and
  `arrows=False` in the look's `args`. Before, it always drew the names and the arrows (see "Added").
- **Docs for the Rust engine** (`docs/rust/`, the "Rust engine" part of the site): a first map, how to switch the engine, use it in
  the browser, make tiles and build from source, the keywords of each engine, the crates, how a map is drawn (GeoJSON or tiles, XYZ or PMTiles), and how the
  engine is built, with its parity and speed.
- **Python fixes** (they change the output of the Python engine too): the title of a tiled page, the paint order of a painted road in a
  tiled style, the width of a 3D bridge deck with another class column, the order of `export_look`'s no-casing classes, and the order of
  the bridge shadows. See "Fixed" and "Changed (output)".

### Packaging
- **Wheels for each platform.** roadstyle was a pure-Python wheel. Now each wheel has the Rust module in it, and the release builds one
  wheel for each platform: Linux x86_64 and aarch64 (manylinux), macOS x86_64 and arm64, and Windows x64. The wheels are abi3, so one
  wheel serves every Python from 3.10. `pip install roadstyle` takes the wheel of the platform; nothing else changes for the user.
- **The source distribution needs Rust.** On a platform with no wheel, pip builds the sdist with maturin. If no Rust toolchain is on the
  `PATH`, maturin installs a temporary one for the build (the package puccinialin), and the build takes some minutes. With
  `MATURIN_NO_INSTALL_RUST=1` it does not, and pip stops with "Cargo, the Rust package manager, is not installed or is not on PATH". Then
  install Rust (https://rustup.rs) and run `pip install roadstyle` again.

### Added
- **The Rust engine from Python** (`docs/design/rust_library.md`, phase P5). `export_inline(..., engine="rust")` makes the style with roadstyle's Rust
  engine, the extension `roadstyle._rust` (`rust/roadstyle-py`; a development build: `python rust/roadstyle-py/build.py`). The default stays
  `engine="python"`; `ROADSTYLE_ENGINE` sets it. The Rust engine needs the drawing levels in the roads (`casing_level`, `fill_level`); without them it
  gives an error, and it never goes back to Python without a message. `tests/test_engine_parity.py` checks that the two engines give the same style.
- **`compute_levels(..., engine="rust")`** computes the four level columns with the Rust solver (`roadstyle-levels`), the same as Python for
  `method="tags"` and `"solve"` with the defaults. Other arguments give an error with `engine="rust"`.
- **The Rust engine computes the drawing levels** when the keywords name no level columns, as `render` does (`compute_levels`, method "solve", with
  its defaults). Before, the Rust engine needed `casing_level` and `fill_level` in the roads.
- **The Rust engine takes the column keywords** (`highway_col`, `tunnel_col`, `bridge_col`, `layer_col`, `edge_id_col` and the level, head, cap,
  `directed_col` and `driving_col` columns), with the same style as Python: the user's names in the data and in the road layers.
- **The Rust engine takes more of render's keywords**, with the same style as Python: `labels`, `arrows`, `road_fill`, `road_popup`, `road_tooltip`,
  `hover_delay_ms`, `data_maxzoom`, `data_tolerance`, `select_color` and `hover_color` (also on the overlays), `access_col` (the access colours),
  `head_m`, `offset_zoom`, `minzoom` (true or a table), `cap_col` (the end columns only when they are named, as in Python) and `boundary`.
- **The Rust engine draws metre widths** (`width_m_col`, `width_m_zoom`, `casing_m`, `casing_min_px`), with the mitre ends where a flat end meets another
  metre road, as Python. Before, it stopped with an error on such roads.
- **`export_style(..., engine="rust")`** writes the style and the XYZ tiles with the Rust engine (`Tiler`). The style is the same as Python's byte for
  byte, and the tiles have the same features. `format="pmtiles"` stays Python only for now.
- **The Rust engine draws the 3D bridge decks** (`view_3d=True`, the default of `export_inline` and `export_style`): the same deck features as Python,
  with the same properties. The engine makes the ribbons with its own mitre offsets, not with GEOS, so a corner can differ by the rounding (1e-6 deg).
- **The Rust engine draws the caller's overlays and the road items** (`overlays=`, `items=`): every kind of `Overlay` (fill, line, circle, text), a
  style of the settings, a colour per feature, metre widths, dashes and zoom ranges, overlays on edges, and the line items in metres in the one road
  layer with their mitre ends. The same style as Python, inline and in tiles.
- **`render_edges(..., engine="rust")`** makes the web page with the Rust engine: the roads' style comes from Rust, and Python writes the base map
  and the page. The page is the same as the Python engine's page, byte for byte (with 3D decks: the same page, the decks' corners to the
  rounding). With `tiles=True` the archive has the Rust engine's tiles (the same features as Python's when decoded); the rest of the page is
  the same. `simple=False`, `style=` (a Styler object) and the other backends stay Python only and give an error with `engine="rust"`.
  Time on Tartu (64,828 roads): 19.1 s with Python and 6.2 s with Rust; with `tiles=True`, 147.5 s and 12.2 s.
- **`export_style(..., engine="rust", format="pmtiles")`**: one archive of the Rust engine's tiles.
- **The full look in the Rust engine** (`simple=False`, `full.rs`): a casing and a fill layer for each drawing position with their end-cap
  twins, the dashed classes, the tunnel and bridge looks and the bridge shadows, over the sources `casings`, `halves` and `shadows`. The same
  style as Python byte for byte, inline, in tiles and on the page, with the road-wide end caps of `twin_casing: "each"` (`_twin_ends`).
- **`views=` with `engine="rust"`**: the View menu, and a view's palette (the colours of each palette in the page, as Python's
  `_merge_palettes`, from a Rust style of each palette). Not with `tiles=True` (the tiles have one palette).
- **`ROADSTYLE_ENGINE=rust` runs the whole test suite.** With the Rust engine as the default, a part that the Rust engine does not have
  (folium and lonboard are other renderers; a Styler object, `compute_levels` keywords other than the defaults) is made by the Python
  engine with a warning. With `engine="rust"`
  given, it is an error. The engine's own warnings (a two-way pair whose directions disagree) are Python warnings, and the Rust look takes
  the settings in force (`roadstyle.json`, `$ROADSTYLE_CONFIG`, `use_settings`). CI runs the suite with each engine.
- **`compute_levels(engine="rust")`** gives `levels_given_up` and `levels_orders_not_kept` as Python does.
- **The Rust engine takes `filter_col`** (the class filter: `__rs_cls` on every piece, the filter panel) and the user's own profiles and
  palettes (`./profiles`, `./palettes`, `~/.config/roadstyle/`), as Python does.
- **The page writer in Rust** (`roadstyle::page`, phase P6): render_web's `_page_html` in Rust, with Python's JSON text (its separators, its
  `\uXXXX`, its floats), so `render_edges(engine="rust")` writes the page with it and the page is Python's byte for byte. The browser package
  has it as `makePage` (the duckosm-rust page and the GeoLibre plugin can write a whole page). The page's three scripts (the gzip loader,
  simple mode's recolouring, the tiles' setup) are static files now (`static/page/`), the same text for both writers.
- **`export_look(engine="rust")`** and `exportLook` in the browser package: the simple look for another app's data layer, the same as
  Python's. Python's `export_look` writes the no-casing classes in order now (they came from a set, so the look changed from run to run).
- **The `rs` object** (`static/dashboard/api.js`, the runtime API of the interaction contract): `window.rs` and the value of `rsDashboard`
  have `getState`, `setState`, `can`, `link` (the state in the URL, `#rs=`), `on` and the controls' actions with the roads' edge ids. A page
  opened with `#rs=` applies that state. The `window.rs*` functions and the `rs:*` events do not change.
- **A PMTiles writer in the crate** (`roadstyle_tiles::pmtiles`, `Tiler.archive` in the Python binding and in the browser package): the
  archive of the pmtiles package's Writer (the same header, entries and tiles), with no time in its gzip streams, so the same map gives the
  same archive. The Rust engine's tiled pages and `export_style(format="pmtiles")` use it.
- **The interaction contract in the style** (`docs/design/rust_library.md`, "The interaction contract"). With the look's `args.state = "live"`,
  the Rust engine makes the style of the page: the global state stays in the expressions (MapLibre's `state` block), and the metadata has
  `roadstyle:contract` (1), `roadstyle:state` (the start value of each `rs_*` state) and `roadstyle:controls` (the options of `rsDashboard` that
  come from the style: the filter panel, the overlays, the tunnel look, the road fill, the fill layers, the items, the arrows' rules, the
  select colour). The dashboard reads `roadstyle:controls` for each option that the page does not give, so a page with a Rust style (the
  duckosm-rust page, the GeoLibre plugin) gets the same controls as the Python page.
- **The Rust engine parses floats exactly** (serde_json `float_roundtrip`), so a coordinate from Python has the same last digit.
  **Note for the users of the Rust engine:** the engine now follows `labels=False` and `arrows=False` in the look's `args`, as Python does. Before,
  it always drew the names and the arrows. The looks of the GeoLibre plugin and of duckosm-rust's page have both false (from mapstyle's
  keywords): set them true there, or the maps have no names and no arrows after an update of the engine.

### Changed (output)
- **The bridge shadows in one order** (`simple=False`): each shadow line runs from its lower end, and the lines are in the order of their casing
  number and their first point. Before, the order came from GEOS's line merge. The map does not change.

### Fixed
- **The direction columns in the Rust engine** (`directed_col`, `driving_col`): the engine read the columns `is_directed` and `has_arrows`
  also when the keywords did not name them. Python reads them only when they are named (their default is None). Now the Rust engine does
  the same, so roads with these columns get the same style from the two engines.
- **The title of a tiled page** (`tiles=True`): it was "ends" (a loop of the tiled branch used the name of the title). Now it is the map's name.
- **The width of a 3D bridge deck with another class column** (`highway_col`): the deck read a column named `highway`, so with another class
  column every deck had the fallback width. Now it reads `highway_col`.
- **The paint order of a painted road in a tiled style** (`tiles=True`, `export_style`): `roads-fill` and `roads-highlight` shared one layout, so
  the +500 of a painted road was added two times to each. Now each layer gets it one time. The order on the map does not change.
- **The Street View marker on vector tiles** (simple mode, the Rust engine's tiles). A road clicked on a tile piece had no line in the
  page, so Street View had no spot: no marker, no heading, no steps, and Linked mode did not move the marker. Now the clicked piece's
  own line is used, and the spot has the road's properties from `engine.props`.

### Changed
- **One wheel with the Rust engine in it** (decision 5 of `docs/design/rust_library.md`). The package builds with maturin: each wheel has the
  module `roadstyle._rust` (abi3, one wheel for Linux x86_64 and aarch64, macOS x86_64 and arm64, and Windows), and the release workflow
  builds them. The files of the package do not change. An install from the source needs a Rust toolchain.
- **`export_style` writes the legend data** in `roadstyle:color_options`, as `export_inline` does.
- **`export_inline` writes the legend data** in the style's metadata `roadstyle:color_options` (the page's `COLOR_OPTIONS`), when the map has data
  colours, as the Rust engine does. The dashboard module reads it.
- **The Rust engine is a set of crates** (phase P2): `roadstyle-model`, `roadstyle-io`, `roadstyle-levels`, `roadstyle-engine`, `roadstyle-tiles` and the
  facade `roadstyle`. The crate `roadstyle-rs` stays for one version, as the old name of the facade.
- **The map controls are ES modules** (`static/dashboard/`, `docs/design/dashboard_module.md`). The controls and the road interaction of the web page
  (colour by, legend, road filter, find, panel, Street View, Google 3D, base map, overlays, tunnels, views, arrows, hover and click) were one script in the
  page template. Now each control is a file, and `rsDashboard(map, options)` adds them all to a MapLibre map. The pages that use the Rust engine can
  import the same files. The Python page puts them in the page as one script, so a saved page still works offline. The look, the texts and the
  `window.rs*` API do not change.
- **The dashboard on roads that come later** (`dashboard_module.md`, "Roads that come later"). `rsDashboard` returns an object with
  `setStyle(style)`: a page gives a new roads style after each build, and the controls stay. New options: `prefix` (the page added the
  style's sources and layers with it), `engine: {props}` (one road's properties on request) and `style: null`. In simple mode with
  vector tiles a road glows through its pieces (`promoteId: {simple: "__rs_edge"}` on the `roads` source).

## [0.24.3] — 2026-10-22

### Fixed
- **A short road is cut once** (`short_road_heads.md`). A road shorter than its two heads was cut at `h0` and at `n - h1`. These are the same point only in exact
  arithmetic, so the last bit of `cos` and `hypot` decided whether a middle piece under 2 cm and a second seam and lap came between them. glibc, Pyodide and Rust's
  wasm math library gave three different answers (Monaco: 78 of 8,561 edges differ between native Python and the GeoLibre plugin's Pyodide). Now the road is two
  pieces and one seam on every platform. The map looks the same: the extra piece was less than a pixel wide.

## [0.24.2] — 2026-10-22

### Fixed
- **The glow of a hovered or selected road follows its pieces after an update in place** (simple mode). 0.24.1 kept the list of the pieces of a road once. The level
  editor swaps a road's pieces (`GeoJSONSource.updateData`), so a road could glow through pieces that were gone. The list is made again when the data changes.

## [0.24.1] — 2026-10-21

### Added
- **`max_pitch=` on a render call** (web): the most the map can tilt, in degrees. The default stays 70 (`camera.max_pitch`). `max_pitch=60` keeps the page from the
  views where the one tile zoom (see 0.23.0) loads more tiles: up to 60 degrees MapLibre itself uses one tile zoom.

- **`data_tolerance=` on a render call** (web): how far MapLibre simplifies the road geometry in the tiles it cuts. Default `None` keeps roadstyle's `0.05`. `data_tolerance=1`
  makes a sweep to a new area at zoom 12 about three times faster on a page of 22,000 roads (687 to 226 ms; the first tile 2.4 s to 0.6 s), because zoomed out one
  tile holds a whole district.

### Changed
- **Simple mode with inline data cuts no tiles of the roads source.** The roads source drew nothing in simple mode: it held two layers only, the invisible layer that
  found the road under the cursor and the layer that glowed a hovered or selected road. MapLibre cut it into tiles all the same, and copied the whole page state
  (the colour of each road set by `rsColor`) into each paint expression and back from the worker with each tile. On a page of 22,000 roads one such reply held
  about 2.8 million characters. The page took 40 to 70 ms to read it, and each tile that came in during a zoom froze the page. The two layers are now hidden, so the
  source is cut into no tiles. A road is picked on the fill pieces of the road layer (`roads-simple`). A hovered or selected road glows through the state of its
  pieces: their fill goes toward the highlight colour by the selection opacity, as the old layer drew it. On a Nacka page at zoom 12 to 16 (headless Chromium) the
  frozen time of a scripted zoom fell from 9.2 s to 6.4 s, the frame rate rose from 17-34 to 22-42 frames a second, and with a real graphics card the tasks over 30 ms
  fell from 24 to 12 (1.1 s to 0.5 s). Picks at 380 points gave the same road as before. A highlighted road ends square at its ends, not round.
  `tiles=True` and `simple=False` keep the old layers. The one tile zoom for the whole screen stays: it is what keeps a road at one width in a tilted
  view (no horizontal line where two tile zooms meet), and it costs tiles only above 60 degrees. With one road source cut into tiles, not two, a tilted view
  freezes less than before: in a scripted zoom at 66 degrees the frozen time was 0.8 to 2.3 s, against 2.9 s on the old page.

## [0.24.0] — 2026-10-20

### Added
- **The style in config files: profiles and palettes** (docs/design/style_config.md). A **palette** holds only colors (road
  classes, names, arrows, bridges, tunnels, selection, data maps, overlays, boundary, background): `data/palettes/amber.yaml`,
  `carto`, `highsat`, `mono`. A **profile** holds everything else (widths by zoom, class order and minzoom, zoom ranges, sizes,
  dashes, caps, the tunnel look): `data/profiles/default.yaml`, `highsat`. Python reads them and builds the style; it holds no
  style value (a test checks the colors). `render_edges(profile=..., palette=...)` take names; own files go in `./profiles/` and
  `./palettes/` and state only what they change. `profile="highsat", palette="highsat"` is today's high-saturation look.

- **`rsColorBase` and `access_col` follow the page state.** `rsColorBase(groups)` is the state `rs_base` (under `rs_colors`); the colour of an access kind is baked in the road's
  fill (the palette key `access`, in every colour option), so the page builds no expression for them either.
- **`rs.export_style(edges, out_dir, base_url=...)`: the roads for other map apps.** It writes `style.json` (the style of the
  `tiles=True` page), the road tiles as a `tiles/{z}/{x}/{y}.pbf` folder (`format="pmtiles"`: one `roads.pmtiles`) and a sprite
  with the one-way arrow. GeoLibre, RustGIS, QGIS and MapLibre pages open the style by its URL. Every GeoJSON source goes into
  the tiles, because RustGIS draws none. The page's JavaScript (popups, the `rs*` API, the controls) is not in the style.
  `basemap=None` removes the base map. The arrows follow fixed rules close to the page's (side streets from zoom 17, about
  330 px apart), and `view_3d=True` is the default, so the style has the bridge decks. Design: `docs/design/style_export.md`.
- **`rs.export_look(path)`: the simple look for a data layer in another app.** It writes MapLibre layers with no source that
  read the raw duckOSM columns (`highway`, `oneway`, `tunnel`, `bridge`, `casing_level`, `fill_level`): the class colours and
  widths, a casing, one casing and one fill layer per drawing position, tunnels faded, two-way roads side by side. An app puts them on a data layer, for
  example a duckOSM DuckDB or GeoParquet layer (the GeoLibre plugin, on the branch `geolibre`, does that). Not in the look: names, arrows, 3D decks (they need `export_style`).

### Changed
- **Links are 0.6 of their main class's width everywhere.** The web map drew 0.6 and folium / lonboard used `link_scale` 0.7.
- **Folium's selection colors are the web map's:** select `#7c4dff`, hover `#b388ff` (were `#EE00FF` / `#D000FF`).
- **`defaults.json` holds only the settings that are not a look:** `basemap`, `camera`, `annotations`, `tiles`.
- **`palette="highsat"` alone uses the default widths and dashes.** highsat's own (no casing on minor classes, longer dashes)
  are the profile `highsat`.
- **One-way arrows on side streets from zoom 16.5** (was 17): theme `arrows.main_below`, which the page reads.
- **The page builds no style expression** (docs/design/style_config.md, step 2). The Colour by menu, `rsColor`, `rsSetRoadFill`,
  a view and the Tunnels box set state values (MapLibre `global-state`); the expressions that read them are made in Python, once.
  The page no longer recolours anything when it opens. The functions and events of the JS API are the same. The style has the start
  values in `state`: `rs_co`, `rs_colors`, `rs_fill_on`, `rs_tun_*`, `rs_ov_<n>`.
- **The arrow icon, the arrow placement rules and the Tunnels box lists come from the profile** (`arrows.icon`, `arrows.place`,
  `arrows.main`, `tunnels.steps`, `tunnels.ratios`), and folium's hover look from the palette and the profile.
- **A view can switch the palette:** `views={"Night": {"palette": "mono"}}`. The page holds each view's palette (built once more,
  merged by the state `rs_palette`): the road colors, names, arrows, bridges, tunnels and the Roads panel's swatches change together.

### Deprecated
- Style values in the older settings layout (`palettes`, `selection`, `roads`, and the style keys of `config`) are read for one
  release, each as its profile or palette key, with a `DeprecationWarning` that names it.

## [0.23.0] — 2026-10-20

### Added
- **`find_control=True` and `rsFind(text)`.** A "Search roads…" box on every page, not only in panel mode. `rsFind(text)` is always defined and returns the ids of
  the roads that match (an id or a name).
- **`overlay_control=False`** hides the Layers box. **`Overlay(popup_window=False)`** (or `overlay_popup=False` for the page): the overlay stays clickable and
  fires `rs:select`, but a click shows no popup.
- **`outline` and `width` for circle overlays:** the ring colour and the ring width.
- **`access_col="access"`:** roads with `private`, `bus`, `pedestrian` or `delivery` get the kind's colour and a row each in the Roads box
  (after Bridges and Tunnels), with `rsSetAccess`, `rsGetAccess` and `RS_ACCESS`. mapstyle can use these rows instead of its own copy.
- **`side_panel_html=` and `host_panel_width=`:** a collapsible side panel for the host page, with the docked panel's » handle, « button and `rsPanelShow`.
- **`render_edges(..., levels_db=file)`** reads the stored drawing order (`visualization.edge_levels`) of a duckOSM file for the given edges, which can be
  some of the edges it was solved for. The ids can be int64 or text.
- **`rsColorBase(groups)`:** recolour groups under those of `rsColor`. A host that paints its own roads no longer loses them when another caller uses `rsColor`.

### Fixed
- **Road widths no longer step at a line across a tilted (3D) map.** MapLibre loads the near tiles of a tilted view at a higher zoom than the far tiles,
  and a width that depends on the zoom and on the feature is baked per tile and clamped to that tile's zoom. The page now uses one tile zoom on the
  whole screen. A tilted view loads more tiles (121 against 21 in a test at pitch 72).
- (Not reproduced: an overlay hover that lights every feature with the same number. A test now guards that one feature is lit.)

## [0.22.2] — 2026-10-20

### Added
- **`load_area_levels(con, edges, subset=True)`** reads the stored order for some of the edges it was solved for (a map of one mode of the file).
- **A level area of a database keeps your edits in it.** Each solve copies `edits.csv`, `heads.csv` and `caps.csv` to
  `visualization.level_edits`, `level_heads` and `level_caps`, so the database file holds everything. A new area folder gets
  the files back from there (`make_area(..., db=...)`, `rs.restore_area_inputs`).

### Fixed
- **A solve never deletes the tables of your edits.** A folder without `heads.csv` or `caps.csv` (a new one, or one that lost the file)
  dropped `visualization.level_heads` / `level_caps` of the database at the next solve. The tables are the master: a missing file leaves its table.
- **The arrows of a tilted (3D) map.** They were placed by road length on screen, measured from the vertical pixels, which the tilt squashes
  (8 times at zoom 17): almost every road looked too short and the 3D view kept a few arrows. The scale now comes from the zoom and the latitude.
- **`roadstyle.__version__` from a source checkout** (`PYTHONPATH=.../src`) is the version of its `pyproject.toml`, not of another installed copy.
- A test that needs the optional `mapbox_vector_tile` is skipped without it.

- **The panel search finds a road by its id again when the page sets its own popup fields.** The docked panel's search
  (`popup_mode="panel"`) read only the popup fields, so a page with `road_popup=["name", ...]` and no `edge_id` answered
  "no match" for an edge id. It now always reads the id column (`edge_id_col`) and `edge_ref` as well.

## [0.22.1] — 2026-10-17

### Fixed
- **Google 3D on a hill:** Google's center is in metres above sea level, and roadstyle gave 0 m, so on high ground (Monaco, 120 m)
  the 3D camera came much closer than the map's. The page now reads the ground height under the center from the free Terrain Tiles
  on AWS (Mapzen, Terrarium PNGs, no key) and gives it to Google. The window bar credits them; if they do not load, it shows
  "⚠ no ground heights".

## [0.22.0] — 2026-10-17

### Added
- **`google_3d=True`: a Google 3D window.** A map button opens Google's photorealistic 3D view in a floating window. Its camera and the
  map's move together (center, turn, tilt, zoom), and a clicked road is drawn in it. While it is open, the map's center moves beside it. Where the map cannot follow (its `maxBounds` box, its maximum pitch), the 3D view goes back to the map's camera. It uses the Street View key (`street_view_key`,
  default env `GOOGLE_MAPS_KEY`); without a key it is an error. JS: `rsSetGoogle3D(on)`, event `rs:google3dchange`. Default `False`.
- **A live map in the docs** (`maps/live.html`): Södermalm with every control, Google 3D and a *Colour by* menu (road class, speed limit,
  lanes), kept inside Södermalm. The docs build reads the Google key from the repo secret `GOOGLE_MAPS_KEY`.
  The README, the docs home and the docs header link to it.
- **A guide to set up the Google key** (`docs/guides/google-key.md`): billing, the Maps JavaScript API, the Websites list and the API
  restriction, with the console errors and their causes. The Street View and Google 3D guides link to it.
- **`data_maxzoom=`:** the last zoom MapLibre cuts the page's GeoJSON sources into tiles at. Above it, MapLibre enlarges those tiles and does
  not cut them again at each zoom step. Default `None`: MapLibre's own.

### Changed
- **One loader for Google's script:** the Street View window, the Street View page and the Google 3D window share it, because a page can
  load Google's script only once.

### Fixed
- **A solver stage at its time limit never fails the solve:** there is always an answer, so a stage stopped before it found one keeps
  the answer of the stage before (it holds every rule so far); any stage stopped with an answer keeps it and the next stages go on. A
  warning names the stage, and `levels_info["status"] == "TIME_LIMIT"`. A Monaco all-modes solve failed on GitHub's slower machine.
- **Street View opens empty:** closing the Street View window forgets the last road, so opening it again waits for a road instead of jumping back to the last one.

## [0.21.1] — 2026-10-10

### Added
- **A link to a place in the level editor:** `?at=lon,lat,zoom` opens the editor there (a reload after Apply keeps your own view).

### Changed
- **Hover waits for the mouse to rest:** a road or an overlay item lights up and shows its tooltip only after `hover_delay_ms` (300; 0: at once); leaving clears it at once.

## [0.21.0] — 2026-10-10

### Added
- **`minzoom` on a road item** (`items=`): the item shows from that zoom on (e.g. zebra stripes, a smear of white zoomed out).

## [0.20.0] — 2026-10-09

### Added
- **Items in the level editor.** `roadstyle-levels edit AREA --items module:function` (`serve(..., items=f)`): `f(roads)` gets the table the editor draws (one row per edge, `edge`) and returns `(overlays, render_edges keywords)`, e.g. a lane table's lanes as the roads' own items (`items=`), redrawn in place with their road on Apply; overlays attached to edges draw the whole page again. Without it the page is unchanged.
- **`items=` — a road's own items in the road layer.** `render_edges(..., items=gdf, items_popup=[...])` (simple mode): line items (lanes, lane lines, marks) that name their road in the edge id column, with `width_m` and optional `order`, `offset_m`, `color`, `dash`, `pick`, become pieces of the one road layer above their road's fill, with no source or layer of their own. A `pick` item is clicked and highlighted as itself through the road layer (`rs:select` `detail.item`, popup `items_popup`); the others let a click through to their road. `Overlay` stays for what is not a road.
- **`labels.size` setting:** the street names' size per zoom (`[[zoom, px], ...]`), the same for every class (roads in metres).
- **`casing_min_px`.** A casing in metres (`width_m_col`) is at least this many pixels each side of its fill, so a thin casing (lanestyle's 0.14 m) stays visible zoomed out. Default 0: exact metres, as before.

### Changed
- **An edge with items keeps its fill** under them: its ends (round, flat, square) are the road's own; lanes alone left a round casing end empty.
- **`twin_casing: "each"` with metre widths** shifts each direction by metres too, so each direction's own casing and fill sit side by side.
- **Square ends** are drawn by a 0.5 m piece in the piece's own direction (a 1 cm piece pointed any way after rounding, and a reverse direction's landed on the other half).
- **Round ends too** (simple mode): a round road end on a piece that also ends at a cut (a casing head, a fill half) is drawn by a 5 cm piece at the road end; the piece itself ends flat. A round cap at the cut reached past a short road's flat other end.
- **Level editor: Apply places names and arrows again only for the changed roads' name groups** (their chains numbered by their first road, the same in a part of the map as in the whole): Monaco 1.2 s in place instead of 3.8 s.
- **Level editor: a rule that does not hold says why.** Adding a rule already in edits.csv that the solver cannot keep names the rules of its loop ("not kept: it makes a loop with ..."), in the check and in Apply's message, not only "already in edits.csv"; a click on an order wish not kept (Issues) shows its loop.
- **Level editor with road items: no page reload on Apply.** A change that moves a road's fill number redraws that road and its own items (`items=`: lanes, lines, marks) in place; each item has an id per road and rank. Overlays attached to edges still draw the whole page again.
- **A hover or click finds what is drawn on top** (simple mode): where a road is drawn over another road's picked lanes (a plaza over a tunnel's unseen lanes), the road on top is found, not the lane under it.
- **Faster pages with names:** a class's width at a zoom is kept once read (the name slots asked once per crossing): the level editor's Monaco page with lanes is built in 9 s instead of 30 s.
- **The tunnel look keeps each colour's alpha:** a colour moves toward the tunnel colour but stays as see-through as it was, so an unseen item (`rgba(0,0,0,0)`) stays unseen on a tunnel instead of a see-through strip, darker where two overlapped.
- **Flat ends that go on close the bend** (simple mode): a flat end of a road in metres is pushed on to meet the road that goes on most straight (60 degrees at most) in a mitre, and a line item's end meets the item of its colour that starts within 2 m (two links' lanes), so no wedge of the road under them shows on the outer side of a bend. Dead ends and sharper turns stay as they are.
- **Street View key from the environment.** `street_view_key` defaults to the environment variable `GOOGLE_MAPS_KEY`, so every map built where it is set (the level editor, mapstyle and lanestyle pages included) offers the linked panorama. A passed key wins. The key is written into each page: never publish a page built with an unrestricted key.
- **A two-way pair with metre widths is drawn in metres.** When both directions have a `width_m_col` width, from `width_m_zoom` on the pair's one casing is both directions together (their two inner casings once) and each direction is shifted by half the other direction's fill, so the carriageway is centred on the line. Before, the shift and the pair casing's extra width were class pixels, so lanes drawn as items in metres did not match their casing.

## [0.19.0] — 2026-10-09

Lane items in the fill's place: line items attached to an edge are drawn in the one road layer at their edge's position, each with its own width in metres; the level editor's bus mode.

### Added
- **Line items at their edge's fill position (simple mode).** `Overlay(edge_col=..., order_col=...)` LINE items go into the one ordered
  road layer at their edge's fill position, in order, so a bridge above covers them; an edge that has items draws no fill of its own (its
  items are its fill). Per item: `width_m_col` (metres, exact at every zoom: the layer's width and offset curves are base-2 exponential up
  to zoom 22 on a page with items), `offset_m_col` (metres, + = right), `dash_col`, flat ends; `select="item"` selects one item (picked by its
  own width). At most 38 items per edge (a clear error beyond). Shape and point overlays as before; the full look unchanged.
- **The level editor's bus mode:** a *bus* mode box (a bus line runs on the road, duckOSM `bus.route_edges`) and the road's **bus lines**
  in its card (`bus_lines`, merged over both directions by `level_input`).

### Known
- An overlay's own show/hide switch, `rsFilter(ids, label)` and `rsColor(ids, color, label)` do not yet reach items drawn in the road
  layer; the level editor's in-place update does not rebuild items; a selected item's highlight is drawn above all roads.

## [0.18.1] — 2026-10-09

One-way arrows only on cars' one-ways, the same rule in every page, tiles and the level editor; empty DuckDB columns no longer crash.

### Added
- **`rs.is_directed(edges, driving_col="driving", cycling_col="cycling", highway_col="highway")`**: the one definition of a directed edge
  for `directed_col` (mapstyle's): an edge open to cars or bikes that is not a path class (config `single_line_classes`). A one-way street
  whose reverse is a bus / bike lane is two halves with one arrow, on the car edge; a walking-only reverse is no half (one line).

### Fixed
- **An empty column from DuckDB no longer crashes `render_edges`:** a column with no values comes as a nullable dtype (pandas NA), and
  `v != v` / `v in (...)` raised on it; one test for a missing value (None, NaN, NA) is used everywhere.
- **One-way arrows only on driving roads (`driving_col`).** An edge gets an arrow only if it is one-way and driving: `driving_col="driving"`,
  an edge with false never gets one, even with a copied `oneway`. `driving_col` decides the arrows only; the drawing (two directions or one
  line) is `directed_col`'s. A two-direction pair with one one-way edge has its arrow on that edge, pointing its way, in its own half. A one-way street's
  reverse edge lying on the same line no longer cuts the chain's slots. Also with `tiles=True`. Default `None`: every edge counts as driving.
- **The level editor draws and decides arrows like every page.** It no longer calls a road one-way when it has no reverse edge in any mode:
  each edge carries its own `oneway`, `driving` and `directed` (new `roads.parquet` columns `edges_oneway` / `reversed_oneway`,
  `edges_driving` / `reversed_driving`, `edges_directed` / `reversed_directed`, written by `rs.level_input` / `make_area`; `directed` with
  `rs.is_directed` when the edges have `driving`) and the editor draws with `directed_col="directed"`, `driving_col="driving"`. An area made
  before this must be made again (the editor stops with that message).

## [0.18.0] — 2026-10-09

Simple mode is the default look (one road layer, MapLibre 5.24), a two-way road has one casing, tunnels fade toward Sand at 60, names and
arrows stay off crossings, and the level solver works from the tables with near rules off.

### Added
- **The level editor's guard before a rule is added** (`rs.levels.rule_conflicts`, `POST /api/check`): an exact duplicate, or a loop of the
  solver's own difference rules through the new one (found, yours, and the list waiting to be applied), named in plain words; you may add it anyway.
- **`render_edges(..., simple=True)`** (web): every road piece in ONE line layer instead of a few hundred (Monaco all modes: 310 layers
  to 7), ordered by `line-sort-key` position by position, casings before fills, with each casing cut into its heads as in the full look;
  colour and width per feature. A bridge has a wider casing and a blurred shadow evenly around it. Leaves out twin end caps;
  names, arrows and edge items are drawn above all roads. The full look is unchanged (`simple=False`).
- **The tunnel look moves toward a colour you choose** (`tunnel_toward`, default `Sand`, #d6cfc4): a name in `tunnel_towards` (Slate, Dark, Light, Graphite, Navy, Stone,
  Sand, Teal) or any `#rrggbb`, the same on every base map (Dark or Light on the base map's own theme sinks a tunnel into the map and keeps each class hue).
  `rsSetTunnelStyle({toward})`, `RS_TUNNEL_TOWARDS` and a colour list in the Tunnels box.
- **The level editor's *Start new session* button:** what is in `edits.csv` now moves under *Already in edits.csv* and the list of changes
  starts empty; nothing is deleted.
- **Credits:** a *Built on* section in the README and on the docs home page (MapLibre GL JS, OpenStreetMap and openstreetmap-carto, HiGHS,
  GeoPandas, Shapely, lonboard, folium).

### Changed
- **Street names and one-way arrows stay off crossings:** the annotation slots are cut back by half the crossing road's drawn width plus 2 m
  (at least 2 m + 2 m for a footway, so a zebra too) around every point where another road meets or crosses the street, bridges and tunnels
  over it included; the stretches between are divided into slots on their own. A street through a plain node stays one stretch. Names keep
  `line-center` and the class sort key. An arrow needs a stretch of 8 m, a name 20 m (with `slot_m` 100): a one-way stretch of 8 to 20 m
  is an arrow slot (Monaco: 254 of 394 one-way chains have a piece, 177 when arrows also needed 20 m). See docs/design/arrows_and_names.md.
- **A two-way road's dead end is square by default** in the level area (`level_area.defaults`, `rs.auto_ends`; `levels.dead_end_cap`): an end with no `meet` row on a road that has both directions. With one casing around both directions, two half-width round fill ends left a notch at the tip. One-way roads and ends that meet a road keep their rule; `caps.csv` always wins. `render_edges` does the same without a level area or cap columns (`_mark_twin_dead_ends`): a pair's end that no other edge has an end point at (lines crossing or touching mid-line do not count) is square for the casing and both fills, unless the data gives that end a cap (`cap_col` / `cap_start_col` / `cap_end_col`, `"round"` too); `twin_casing="each"` keeps the blob.
- **A two-way road has one casing around both directions** (setting `twin_casing`, `"one"` by default; `"each"` = the look
  before), with the level columns given or computed by `render_edges` itself (a plain call). The pair's casing is cut once, from the first edge's pieces, unshifted and as wide as both directions together; the other edge has no
  casing piece; each direction keeps its own fill, colour and caps. Ends are caps, no blob (`twin_end_caps` applies to `"each"` only); the
  first edge's start is the second's end, so each cap is the first edge's own at that end. The twins must agree reversed (casing numbers, heads,
  caps), else a warning names the pair. Simple mode, the full look and `tiles=True`; the bridge shadow and the tunnel dashes follow the one
  casing; the pieces name both edges (`__rs_edge2`), so the casing shows while either direction does. A bridge such as Avenue de France
  (Monaco) was two dark bands with square ends.
- **The level editor draws both directions of a two-way road** as the final map does (one edge each, the other direction running the road's line
  backwards with its heads and caps swapped): either direction picks the road, the search finds either edge id or edge_ref, the road card
  lists each direction's edge id and edge_ref (`rs.level_input` now writes `edge_refs` / `reversed_refs`; an area made before shows the
  other direction's id only), and the update in place after an Apply carries both edges' pieces.
- **A two-way footway, path, steps, cycleway ... is one full-width line, not two lanes** (setting `single_line_classes`, default footway, path, steps,
  pedestrian, cycleway, track, bridleway, corridor, platform; `[]` = lanes for all). Of a reverse pair only the first edge is drawn (so two reversed
  dash patterns never overlap); the second is flagged `__rs_dup` and draws nowhere (simple, full look, `tiles=True`, the level editor). Both edges
  keep their data and name each other (`__rs_edge2`): a click, `rsSelect` and the tooltip show "Direction 1" and "Direction 2" with each one's own
  fields, `rs:select` carries `detail.twin`. Filters and colours treat the line as both edges: it shows (and takes a colour) while either edge is in
  the `rsFilter` / `rsColor` set; hiding one direction alone is not possible (the class, bridge and tunnel switches hit both alike). No arrows.
- **The level solver works from the tables only** (`pairs.csv` + `edits.csv`): a stack is written at make (`rs.level_input`, `roadstyle-levels make`,
  `duckosm levels`, and inside `compute_levels`) as one row per part of the upper road that crosses the lower one (`a_end` `start` / `main` / `end`),
  worked out once with the heads of that time (`heads.csv`, else `head_m`); no whole-road stack rows. The solver lifts exactly the named parts of the
  enabled rows, with no geometry and no head lengths, so a head change never solves (the editor's `what_solver_sees` check is gone). Rows union; an
  edit with `enabled=false` switches off that exact row. `solve_levels` loses `parts` and `near_rules`; `near_rules` moved to `level_input` /
  `make --near-rules` (written as `near` rows, kept last). An old `pairs.csv` with whole-road stack rows, or an edit stack with no part, is an error
  that says what to do (make again / name the part). Monaco all modes: 4,918 whole-road rows to 487 part rows; 14.8 s, 0 given up, 22 wishes not kept.
- **The level editor redraws only the roads an Apply changed, in place** (no page reload): the server finds the roads whose levels, heads
  or caps are drawn differently and sends their features (roads, simple pieces, and the names / arrows when a fill number changed), built
  by `render(_edges=...)`; the page swaps them with `GeoJSONSource.updateData`. More than 1,500 changed roads: the whole page again, said
  in the status line. Monaco all modes, one cap: 6.1 s to 0.7 s from Apply to drawn. The roads and simple sources carry feature ids
  (the roads source its index, as `generateId` gave; a piece `16 * edge + k`).
- **A local re-solve keeps the untouched roads' numbers exactly** (`level_area.solve_local`): the result is shifted back when the solver's ground
  moved, so the editor's update in place sees only the roads that really moved (fixed roads that moved by different amounts: an error).
- **Simple mode's line-sort-key has a per-edge tie-breaker** (`+ edge * 1e-8`, under the smallest key step of 0.05; at most 1,000,000 edges, more is
  an error that says to pass `simple=False`): pieces with the same key are drawn by edge, so a road redrawn in place keeps its place.
- **The level editor's stack box**: start head / main / end head, several at once, one row each; *whole road* adds all three. *Switch off all found
  stack rows of this pair* (one switch-off per row) to override a found stack.
- **The level solver's near rules are off by default** (`near_rules=False` in `level_input` and `compute_levels`; CLI `make --near-rules` turns them on).
  A part that only comes near the road under it is not lifted (as if switched off); `attrs["levels_near"]` is empty. Monaco all modes: 14.4 s, 9 positions, 0 given up,
  against 45.9 s, 27 positions with 11,911 near rules, 1,477 of them broken anyway.
- **`tunnel_control=True` works in simple mode:** the *Tunnels* box, with its palette and dash-ratio selects, and `rsSetTunnelStyle({strength, toward, palette, ratio})` recolour the one road layer (and the names, arrows and items that take the tunnel look).
- **Simple mode draws dashes and end shapes (MapLibre 5.24 per-feature `line-dasharray` and `line-cap`):** a tunnel's casing is two pieces in the one layer, a solid one in the palette's gap colour (clear for *One colour*) and the dashes on top, 3 px wider than a casing; a dashed class's fill (footway, path, steps ...) has the full look's dash pattern; each road's end shapes (`cap_col`, `cap_start_col`, `cap_end_col`, the level editor's round / square / flat) are drawn per piece, two different ends as two fill halves and casing heads, as the full look. A casing's main piece stays round.
- **Simple mode: the bridge shadow and the wider bridge casing grow with the zoom:** none below zoom 14 (no shadow, the full look's bridge casing), linearly to the full values at zoom 17 and above (they were too strong zoomed out).
- **`simple=True` is the default** for every web map (`render_edges`, the dashboard, report and street-view pages, the level editor): one road layer (with the dashes and end shapes above),
  a blurred bridge shadow. `simple=False` draws the full look. `tiles=True` works with simple mode: the pieces of the one road layer are a layer
  (`simple`) of the embedded archive, read by `roads-simple` as a vector source layer; the command line (`--tiles`) and the Studio (vector tiles) use simple mode too.
- **One tunnel slider for every colour**: the steps 0, 25, 50, 55, 60, 65, 70, 75, 100, and `tunnel_strength` defaults to 60 (was 35), and the default target is Sand (was slate), so the default tunnel look changes.
- **The level editor does not solve for a head change** (see the first entry: the solver takes no heads).
- **The level editor:** with two roads picked, the rules between them come first, above the road cards; the map's end marks stand beside
  every start / end in the boxes and lists; a local re-solve with more drawing positions is kept (no full solve for that alone), a full solve
  is a note, not a red error, and an error stays until clicked (also in the console and the server log).
- **Casing cuts:** a seam reaches 0.5 m each way from its cut (a quarter of the shorter piece at most; a 2 cm seam lost its direction above
  zoom 18), seams are drawn from zoom 17 in simple mode as in the full look, and below zoom 17 a flat lap lies across each cut, so a bridge's
  outline has no thin gap.

### Fixed
- **Both directions of an unclassed road are a pair:** a missing class (None, NaN, "") is one value when edges are paired or grouped
  (`_cls`: two-way marking, the twin casing, slots), so an edge pair with no `highway` is drawn as a pair, not as two different roads
  (NaN != NaN). `render_edges` warns once when edges have no class, naming how many and up to 5 ids: they are drawn with the default
  style; usually bad data, e.g. an area outline (`area:highway`) taken as a road (Monaco way 1549041737).
- **The notebook preview draws again, with the bundled MapLibre (5.24 from the CDN, was 3.6.2):** 3.6 rejected simple mode's per-feature
  `line-cap` / `line-dasharray`, so the default map was blank. Why the preview had been held at 3.6: it is an `<iframe srcdoc>`, whose
  `location.origin` is `"null"`, while MapLibre's worker reports the notebook server's origin; MapLibre 4.0 to 5.19 drops worker messages
  whose origin differs, so no source ever loaded (style never finished, zero roads). 5.20 accepts the `"null"` origin. Checked headless in
  Jupyter Notebook 7.5 and JupyterLab 4.5: simple, `simple=False` and `tiles=True` draw their roads. A test pins the CDN version to the vendored one.
- **The level editor refuses an exact copy of a rule already in `edits.csv` on Apply** (copies kept a rule working after one copy was deleted).

## [0.17.1] — 2026-10-07

### Fixed
- **pyarrow is a dependency:** a level area writes `roads.parquet` (`roadstyle-levels make`, `duckosm levels`); without pyarrow it failed.
- **The solver's last stage at its time limit keeps its best numbers** (cost and fewest positions; what is over what is fixed by the stages
  before), with a warning and `levels_info["status"] == "TIME_LIMIT"`, instead of failing: an all-modes area failed on a slower machine.

## [0.17.0] — 2026-10-07

### Added
- **`Overlay(select="road" | "item")`** for items attached to a road: `"item"` selects the item itself (its own select and hover highlight,
  its own popup with the road's Street View link, `rs:select` with `item` = `{overlay, id, properties}` next to the road's `id` and
  `properties`); `"road"` (default) selects the road as before. The item still hides with its road. Overlays now take the page's
  `hover_color` / `select_color` for their highlight (they kept the default colours).

### Fixed
- **Each direction of a two-way road selects its own edge:** a click or hover takes the road right under the cursor before the tolerance box
  around it, which reached both directions near the middle and picked the one drawn last.
- **The class filter hides a road's street names and arrows with `filter_col` too:** every piece of a road (fill, casing pieces, fill halves,
  end caps, name and arrow slots) carries `__rs_cls`, its road's `filter_col` value (else `highway_col`), and the class filter reads it; the
  slots carried only the chain's `highway`, so with `filter_col` set the names and arrows of a hidden class stayed.

### Changed
- **One lookup for every piece of a road** (docs/design/edge_items.md, step 2): `rsFilter` on the roads, the class filter and the bridge and tunnel
  switches hide a road's items attached with `Overlay(edge_col=...)` too (they carry `__rs_edge`, the index of their road, and its class and level as
  `__rs_cls` / `__rs_lvl`), and `rsFilter` now hides the bridge shadows and 3D decks of the filtered roads (shown while any of their edges is).
  Hovering an attached item highlights its road; clicking it selects the road (`rs:select` with the road, its panel and Street View; an interactive
  item's fields come along in `overlays`). `rsFilter(ids, label)` on an attached overlay combines with its roads' filters. An overlay that belongs
  to no road is as before.
- **Every piece of a road names its edge** (docs/design/edge_items.md, step 1): `roads` features carry `__rs_edge` (their index), and the casing pieces, seams, fill halves, end caps, name and arrow slots carry `__rs_edge` (and `__rs_edge2` for a two-way pair) in place of `__rs_road` / `__rs_road2`; bridge shadow lines and 3D decks carry `__rs_edges`, the list of their edges (a list, no longer a string). The map looks and behaves as before.
- **The road tooltip waits** until the mouse rests on a road for `hover_delay_ms` (300 ms; `0`: at once): a mouse passing over the map shows none. The hover highlight still follows at once.
- **`roadstyle-levels make | solve | edit FOLDER`**: the level step and its editor come with the package (`roadstyle.level_area`:
  `make_area`, `solve_area`; `roadstyle.level_editor`), in place of `scripts/level_input.py`, `scripts/solve_levels.py` and
  `scripts/edit_levels.py`. The area folder and its files are as before.
- **Lanes pair only within one class:** two edges on one line in opposite directions are a two-way street's two lanes only when they
  are the same class (names, arrows and end caps too): a footway lying on a street the other way round left the street one narrow, shifted lane.
- `rsFilter` (and the editor's mode boxes) hides a filtered road's fill halves too (a road with two different end shapes kept its colour).
- **Fast filters:** `rsFilter`, `rsColor`, the class / bridge / tunnel switches and the editor's mode boxes look ids up (a MapLibre `match`)
  and set the filters without MapLibre's grammar check (~6 ms a layer): a switch on a page of ~500 layers froze it for seconds.
- The level editor shows only the roads of the modes you tick (driving, walking, cycling, private), when the roads have `modes`; display only.
- The level step keeps a `modes` column (who may use a road, e.g. `driving + walking`) and the level editor shows it in the road's card.
- **Roads on the same line join only if they are the same kind** (`highway`, `tunnel`, `bridge`, `layer`): a footway lying exactly on a tunnel's
  piece was joined with it, and the tunnel piece took the footway's tags (solved and drawn as a footway).
- The priority order warns when the edges have no `junction` column: no road is then known as a roundabout (it lost them silently).
- **An area of a database:** `make_area(edges, folder, db=...)` ties the area to a .duckdb file (`area.json`); every solve of it, the editor's
  too, writes the result with each edge's ends into `visualization.edge_levels` (`rs.save_area_levels`), and `rs.load_area_levels(con, edges)`
  reads it back (refusing other edges). duckOSM's `duckosm levels` makes such an area for all modes.
- **The editor's *Apply and solve* re-solves only the roads around the change** (`roadstyle.level_area.solve_local`,
  `rs.solve_levels(fixed=...)`): the roads within three relations of the changed ones are solved again with the same rules, every other road
  keeps its numbers. When the local result breaks a crossing the previous one kept, has more order wishes not kept, near warnings or drawing
  positions, or the solver fails, the whole area is solved instead and the page says so and why. `roadstyle-levels solve` stays a whole solve.
- **Leaner pages:** a road layer is made only where some feature can be drawn by it (a position without a bridge has no bridge layers, none
  without square ends has no square-end layers, ...); the look is the same. The all-modes Monaco page: 485 road layers before, 291 now.

## [0.16.0] — 2026-10-07

### Added
- **The level step on its own** (`docs/design/level_input.md`): `rs.level_input(edges)` (the solver's input from any edges: `roads`, one row per road, and `pairs`,
  `meet` / `stack` / `order`), `rs.solve_levels(roads, pairs, edits=...)`, and `scripts/level_input.py` / `scripts/solve_levels.py` writing `roads.parquet`, `pairs.csv`,
  an `edits.csv` you own, and `levels.csv`. `compute_levels` is the two in one call.
- **The level editor** (`scripts/edit_levels.py AREA_DIR`): a local page to write `edits.csv`: pick two roads, see their pairs, switch one off or add one;
  every change is solved at once and shown, an edit the solver refuses is not saved.
- **A stack edit on one part of A** (`a_end` = `start` / `main` / `end`): added, that part of A's casing is after B's fill even at a junction; switched off,
  only that part of a found pair is left out. The editor has the part chooser.
- The editor warns when a new order (road 1 after road 2) meets an active stack of road 2 over road 1: the stack outranks it, so the order would be given up.
- The editor: you choose which road is on top for an order or a stack (it was always the road clicked first); changes wait in a list until *Apply and solve*,
  one solve for all, with a busy layer over the map until the new map is drawn.
- `level_input` keeps the edges' `lanes` (shown in the editor's cards). A delete in the editor names its row as the page saw it: if edits.csv changed since, nothing is applied.
- **Your own stacks are always real** (never a near warning), and the order wishes let go are named (`attrs["levels_orders_not_kept"]`) and
  listed in the editor's Issues tab.
- **Street names fit their road:** 9/10 of the road's fill width (at most the old 10 to 14 px), and none where that would be under 8 px:
  names on secondary roads from zoom 16, on tertiary and residential streets from 17 (a service road shows none: the name data stops at z18).
- **The casing follows the same line as the fill:** the casing pieces and fill halves are simplified like the roads (`tolerance` 0.05, was MapLibre's 0.375):
  the outline no longer wobbles along curves.
- **A bridge shadow** (`bridge_shadow`, on): a soft dark shadow shifted 2 px down-right, drawn like an extra casing: every part of a bridge
  (start head, main part, end head) at its own casing number, so it lies over what the part crosses and never on its own road at a joint;
  parts at one number joined into one line, lines meeting end to end (flat ends); none over the last 3 m where a bridge comes down.
- Hiding the bridges (`rsSetBridges(false)`, the filter panel's *Bridges* row, a view's `bridges`) hides their shadows too.
- **Bridge casing slate** (`bridge_casing_color` `#64748b`, the colour tunnels fade to; black was too dark).
- **Casing that closes:** a bridge's heavier casing keeps each piece's cap (it was always flat: two bridge pieces could not close at a bend or
  a junction), and a round seam of casing at each cut inside a road closes the outline on a curve (from zoom 17: below it a seam reached past
  a 5 m head and showed as a bump on a flat end). The fill halves of a road with two
  different ends only paint; the road stays clickable in its own (transparent) fill layer. Default caps stay round.
- **Automatic head lengths and caps per road end, as an option** (`rs.auto_ends`, at zoom 18; `solve_levels.py --auto-ends`; the default stays 5 m and round:
  made for one zoom, the heads were too short at the others): heads as long as the drawings overlap at the join (before
  solving), caps round unless the round end would lie over a lower road or out of the joined roads (after solving, from the levels);
  `heads.csv` / `caps.csv` override (empty = automatic), and `levels.csv` carries each edge's ends as drawn. `rs.class_width_px`.
- **Three casing parts for every road; no length in the solver:** `solve_levels(empty_main=...)` (the roads whose main part is drawn with no length,
  from `rs.empty_mains(roads, head_m, heads)`) replaces its `head_m`: an empty main part is never lifted. A short road's heads count one by one,
  so given-up pairs are counted honestly (Monaco 22, was 16 undercounted). Head lengths per road end are the drawing's: `render_edges(head_start_m_col=...,
  head_end_m_col=...)`; the editor's *heads* inputs (`heads.csv`).
- **End shapes:** `cap_col` takes `"square"` (flat, as long as round), and `cap_start_col` / `cap_end_col` set one end each (an edge with two different ends is drawn
  from its casing heads and two fill halves). The editor: *start* / *end* round / square / flat per road (`caps.csv`), and the road's drawn width and lanes in its card.
- **Near rules last:** a stack rule whose part of A does not cross B (only near) is kept after the order wishes and, broken, is a warning
  (`attrs["levels_near"]`), not a given-up pair; `rs.casing_parts` gives the parts (replaces `empty_mains`), `solve_levels(parts=...)`.
- The editor has an **Issues** tab (given up in red, near warnings in amber): the crossing pairs the solver could not keep, A's parts under B's fill in red, each clickable.
- `examples/levels/monaco/`: hand-made level tables for Monaco (`edits.csv`, `heads.csv`, `caps.csv`).
- The editor has a search box: an edge id (either direction of a road) or an edge_ref, or a part of one; a hit is picked and shown.
- **An `amber` palette**: motorway `#f28c28`, trunk `#f5a623`, primary `#f4c542`, secondary `#f7df72`, tertiary `#b8d986`,
  residential `#d7dee8`, living_street `#cbd5e1`, service `#94a3b8`, track `#a3a3a3`; the other classes, the widths and the casings as `carto`.
- **`views=`**: a *View* menu next to *Colour by*. A view is a name and a set of settings applied together: the colour option, the road fill, which overlays show, the road classes,
  bridges, tunnels, 3D and the base map (`{"Lanes": {"road_fill": False, "overlays": {"lanes": True}}}`). The page opens with the first view; `rsSetView(name)` applies one from a host page.
  An unknown setting, or a name the page does not have, is an error. Design: `docs/design/core_model_and_views.md`.
- **`rsSetRoadFill(on)`**: the roads' own fill on or off in the page; with `road_fill=False` it can now be shown again.

### Changed
- **Meet or cross:** roads of different bands that only meet (a tunnel mouth, a bridge end) follow the priority order; roads that cross keep the band. With `band_col`
  the caller's bands decide everywhere. A short road on top keeps its pair on its fill (it was dropped). Monaco: tunnels on top at 223 of 350 mouths, every crossing right.
- **`render_edges` takes no `band_col` and no `order`** (an error says to compute the levels first); without level columns it calls `compute_levels` with its defaults.
  `compute_levels(order=...)` defaults to `"priority"`.
- **One arrow per one-way road in the window** (`docs/design/arrows_and_names.md`): the page puts one arrow in the middle of each one-way road's visible part,
  and keeps it there while it stays in the window; below zoom 17 only the main classes, none on a road shorter than 100 px on screen, and 150 px between arrows; the arrows no longer repeat along every 100 m slot (they crowded zoom 15). A tiled map keeps the old arrows.
- **The *Tunnels* box is off by default** (`tunnel_control=False`): it was the tool for choosing the tunnel look; the look it chose stays the default.
- **The default palette is `amber`** (`palettes.DEFAULT_PALETTE`) in place of `highsat` (too sharp); `carto` was tried first, but its white streets
  vanish on a light base map. `palette="highsat"` keeps the old look.
- **The order where roads meet:** `compute_levels(order="priority")`, now the default of `render_edges`: where roads of one band meet, a roundabout's fill is over a tunnel's,
  a tunnel's over a bridge's, a bridge's over the road class (`junction_col`, default `junction`: `roundabout` or `circular`). The band is unchanged, so a road that crosses over a tunnel
  still covers it. `order="class"` keeps the road class alone.
- **The tunnel look, v2's slider** (`docs/design/tunnel_look.md`): `tunnel_strength` (0-100, 35) moves everything on a tunnel, its fill, street names,
  arrows and attached items, toward slate, opaque (replaces the 72 % see-through fill and its underlay). The casing is two layers with MapLibre's dash, 3 px wider:
  a palette's two colours, dash on gap (`tunnel_palette`, default `Graphite + silver`), or slate dashes with empty gaps (`One colour`), moved toward slate with the rest; dash ratio 1:1 (`tunnel_casing_dash`). The two-tone casing
  (`tunnel_gap_shade`, `tunnel_dash_shade`) is gone. A *Tunnels* box (`tunnel_control`) and `rsSetTunnelStyle({strength, palette, ratio})` move it in the page; the slider has five steps (Normal colors 0, Subtle 20, Balanced 35, Strong 70, Full 100).
- **No light dashes on a tunnel's fill by default** (`tunnel_fill_dash: []`, v2's look); `[1.2, 1.2]` brings them back.
- **An arrow that would touch a street name is left out** (MapLibre places the names first; an arrow never pushes a name away).
- **`road_fill=False`**: the tunnel pattern is drawn over the items of its position, so a tunnel reads as a tunnel on the lanes; a hovered interactive overlay wins over the road under it.
- **Faster page building:** the casing pieces and the arrow and street-name slots are cut with a small numpy cutter instead of shapely's `substring` (the same lines), and a slot of a group of one edge no longer searches for its edge.
  A page of a city of 64,000 roads builds about 40% faster.

## [0.15.0] — 2026-10-04

### Added
- **`render_edges(road_fill=False)`**: the casing of each road, not its fill (the fill layers stay in the page, invisible, for clicks and hovers). The items attached with `Overlay(edge_col=, order_col=)` are then the fill: the use of a library that draws lanes,
  dash lines and connectors itself. Design: `docs/design/edge_overlays.md`, *Three ways to use it*.

- **Overlay styles**: an `Overlay` can name a `style` that a library passes in `settings=` (`config.overlays.styles`; roadstyle ships none) and has new fields: `width_m` (a width in metres, exact from `min_zoom`), `dash`, `min_zoom` / `max_zoom`, and
  the kind `"text"` (`text_col`, `text_size`, `text_color`, `text_halo`), a text along a line or at a point. They work for overlays attached to edges too. Design: `docs/design/overlay_styles.md`.

### Changed
- **A settings file can be YAML** (`.yaml`, `.yml`; PyYAML is now a dependency) as well as JSON. **A settings file that cannot be read is an error**: `settings=` (and `use_settings`, and the files roadstyle finds itself) with a file that is missing, not JSON / YAML or not a mapping raised nothing before and was skipped; it now raises a `ValueError` that names the file, and the settings stay as they were.

## [0.14.0] — 2026-10-04

### Added
- **Overlays attached to edges**: `Overlay(edge_col=, order_col=, color_col=)` and `render_edges(edge_id_col="edge_id")`. A feature is drawn at the position of its edge's fill number, after the fills and before the arrows of that position,
  by `order_col` (global, lower first), so a lane, a marking, a zebra crossing or a sign is over its own road and under every road above it. An edge id that is not among the roads is an error. `rsFilter` on such an overlay keeps each layer's position and order.
  Design: `docs/design/edge_overlays.md`; guide: *Overlays*.
- **The one-way arrows and the street names are connected to the roads**: each piece of road that carries one belongs to the edge under its middle point (`__rs_road`, and `__rs_road2` for the twin of a two-way street) and has that edge's fill number. `rsFilter` on the roads now hides the arrows and names of the edges that are not shown
  (before, only the class filter reached them). Tiles carry the same properties.

## [0.13.1] — 2026-10-04

### Added
- **`compute_levels(min_positions=True)`, on by default**: also minimises the span of the numbers (the highest minus the lowest), so the page has fewer positions, that is fewer layers. It has a lower priority than a stack or an order wish
  and a higher one than compaction, so nothing more is given up; the casings may lie a little farther from their fills. Stage 0 stays a minimum-cost flow. Estonia driving: 9 positions become 5, and the solve takes half the time;
  Vancouver walking: 6 become 5, the solve takes 4.5 times longer; on smaller networks the time is the same. `min_positions=False` leaves it out. The option is stored with the numbers (`min_positions` in `visualization.edge_levels_meta`).
  Numbers saved by 0.13.0 were computed without it: `load_levels` stops with a message that says so, and they must be computed again (or read with `min_positions=False`). Section 7.3.1 of the design.

### Changed
- **A road with no `highway` takes no part in the class order** (`order="class"`): no wish is made for it, with any road, instead of an error. The same for a null number in an `order` column (it was 0.0).

## [0.13.0] — 2026-10-03

### Breaking (0.13.0)
- **Position drawing is the only way the web map draws.** `render_edges(edges)` computes the two positions of every edge itself
  (`compute_levels(method="solve", order="class")`) and draws by them; with `casing_level_col` / `fill_level_col` it draws your own numbers. The three bands
  (below ground, ground, above), the class order as a drawing order, `order_col` (now a `ValueError`) and the separate bridge layers are gone.
  `band_col` stays as an input of the solver. A bridge keeps its heavier black casing, a tunnel its faded, dashed look. See `docs/design/levels_split_casing.md`, section 12.
- **scipy and ortools are core dependencies** (the solver); there is no `levels` extra.
- **`compute_levels(method="solve")` is 2 to 9 times faster:** stage 0 is solved as a minimum-cost flow (OR-tools) instead of an LP with HiGHS; every row of the LP is `x_i - x_j <= c`, the dual of a flow.
  Same optimum on the five reference networks (objectives 130, 1008, 868, 1608, 4786), same number of positions; where several optima exist the numbers can differ in about 2% of the cases. Vancouver driving 29 s to 6 s, Vancouver walking 345 s to 22 s, Estonia driving (738,655 edges) 1,085 s to 352 s; the preparation of the rows is vectorised. `levels_info["solver"]` says `flow` or `highs` (stages 1-3 and an uncertified stage 0 still use HiGHS).
- **`tiles=True` carries the positions**: the archive holds the casing pieces and the twin end caps as tile layers (`casings`, `ends`) next to `roads` and `slots`, and the page reads them
  from the one source (docs/design/levels_split_casing.md, 12.1). Monaco: 3.3 MB tiled against 2.3 MB inline. For a big network compute the positions once (`compute_levels`, `save_levels`).
  Measured: 75,866 edges 6 s, 249,278 edges 22 s, 738,655 edges 352 s (7, 6 and 9 positions).
- `compute_levels(order="class")` raises a `ValueError` for a null road class.

### Added
- **`rs.save_levels(con, levels)` / `rs.load_levels(con, edges, ...)`**: the result of `compute_levels` saved in a duckOSM file, in the new schema `visualization` (`edge_levels`: one row per `edge_id`; `edge_levels_meta`:
  the parameters, the number of edges and a hash of the ids), and read back. Both calls are explicit; reading checks the parameters and the edges and raises an error that says what differs, it never recomputes silently.
- **`rs.compute_levels(edges)`**: the `casing_level_col` / `fill_level_col` positions of every edge. The default `method="solve"` is the optimization (real variables, a margin `margin`, a range `max_level`,
  slack variables for Stack and the order wish; stage 0 as a minimum-cost flow, HiGHS when a wish must be given up). It takes a band (`band_col`, else the tag level), a divided casing (`head_m`) and an order (`order`, a column or `"class"`);
  pairs that cannot be satisfied are reported, not hidden. `method="tags"` is a closed-form rule on `layer` / `bridge` / `tunnel` and the shared nodes.
  It returns `casing_start`, `casing_level` (main), `casing_end` and `fill_level`. The specification is `docs/design/levels_split_casing.md`; the guide is *Which road is on top*.

### Changed
- **The bridge look in position mode** (with `casing_level_col` / `fill_level_col`): a bridge edge is drawn with its heavier black casing and flat ends again, in an extra casing layer of its own casing
  position (`roads-casing-bridge`, `-lv<p>`); the other casing layers leave bridge edges to it.
- **Twin end caps with a divided casing:** the cap's casing ring is painted at the head number of the lane that ends there (`casing_start` / `casing_end`), and is hidden where another road at the node is painted below
  that number; a pair drawn flat with `cap_col` gets no cap.
- **The end caps of two-way pairs follow the positions** (with `casing_level_col` / `fill_level_col`): for each position, the caps' casing is drawn right before that position's casing layers and
  their fill right before its fill layers (they were drawn before all positions and after all positions), and a cap hides its casing where a road at the node is painted below it by position.
- **`casing_start_col` / `casing_end_col` / `head_m`: a divided casing.** The casing of each edge can be drawn as a start head, a main part and an end head, each at its own number, from its own source of pieces;
  the fill stays one line; the main piece ends flat (butt caps, through the `cap_col` twin layers) so that its end cannot reach into the heads, the heads stay round. `compute_levels(method="solve")` returns `casing_start`, `casing_level` (main), `casing_end` and `fill_level`, with the heads swapped for the reversed direction of a road.
- **One-way arrows and street names follow the positions too** (with `casing_level_col` / `fill_level_col`): one layer of each per position, right after
  that position's fill layers, instead of tiers chosen by the `layer` tag and one name layer above everything. A tunnel's arrows were drawn under all road
  layers in this mode; they are now above their own road.
- **With `casing_level_col` / `fill_level_col` the position alone decides the drawing order, with no exception.** The class order
  (`z_order`), the level (`layer`), `band_col` and `order_col` no longer order anything, and a bridge is drawn at its positions like
  any road instead of in its own deck layers (it keeps its colours; the heavier black deck casing is not drawn; the 3D decks of `view_3d` still follow the tags).
  Without the columns nothing changes.

## [0.12.0] — 2026-10-03

### Added
- **`casing_level_col` / `fill_level_col`: the drawing order of each edge** (docs/design/level_columns.md). Two integer columns: the
  position in the drawing order where an edge's casing is drawn and where its fill is drawn. At each position every casing of the
  position is drawn first, then every fill, so edges that share a node merge cleanly and an edge drawn at a higher position is over the
  lower one with its own casing. One casing layer and one fill layer (with the tunnel look and the dashed classes) for each position
  that occurs, in position order; position 0 keeps the layer ids; `rsColor` / colour-by reach every fill layer. They replace the three
  bands for every edge but a bridge. Without the columns nothing changes.
- **`cap_col`: square ends per edge** (docs/design/square_ends.md). A column of true / false: an edge with a true value is
  drawn with butt caps (casing and fill) instead of round ones, by a `-sq` twin of each band's casing and fill layer
  (`roads-casing-sq`, `roads-fill-sq`, `roads-low-*-sq`, `roads-high-*-sq`), because MapLibre sets `line-cap` per layer. For a road
  drawn in pieces (a stretch at another level), so the pieces meet without a ring. Nothing changes without the keyword.
- **A tunnel keeps its look in any band.** With `band_col`, a tunnel put at ground level (or high) now draws its two-tone casing
  dashes (`roads-casing-dash`, `roads-high-casing-dash`), light fill dashes (`roads-fill-pat`, `roads-high-fill-pat`) and faded
  fill there too, as in the low band. Without such a tunnel there are no such layers.

### Changed
- **One drawing rule for every road: levels and looks** (docs/design/levels_and_looks.md). A road's *level* decides its draw
  band, nothing else: three bands, low (below ground), ground, high, from `lvl` (the OSM `layer`, else 1 for a
  bridge, -1 for a tunnel) or a caller's `band_col` (which now also moves a tunnel). A tunnel or a bridge is only a *look* on a
  road of its band, as sublayers and data: the tunnel's two-tone casing (`roads-low-casing-dash`), light fill dashes
  (`roads-low-fill-pat`) and faded fill (a data-driven opacity); the bridge's deck casing and fill, drawn after the plain high
  roads. **Removed:** the stretch cutting (`_stretches`: a tunnel, and a plain-layer road, cut into ground and under
  stretches), the `tpieces` source and every layer made for it (`roads-tunnel-*`, `roads-tunnelgr-*`, `roads-lowp-*`,
  `roads-plaingr-*`, `roads-highp-*`), `__rs_piece` / `__rs_pieced` / `__rs_gstart` / `__rs_gend` / `__rs_tfill`, and the page code
  that followed a stretch to its edge. A tunnel is now drawn whole, under every ground road: at its mouth a street's round end
  can show over the start of the tunnel's casing. The one-way arrows of a tunnel are no longer covered by its ground
  stretches, and anything built on a map follows the band of the road it is on.
- **Colour-by reaches the dashed layers.** A footway, path, steps ... edge is drawn by a `-dash<n>` layer; it now takes the
  active colouring too (`rsSetColorField`, `rsColor`), so a pattern and a colour scheme work together.

## [0.11.0] — 2026-09-30

### Added
- **Line widths in metres** (`width_m_col`, `width_m_zoom=16`, `casing_m=0.15`). A column of real
  widths (lanes, a road's `width` tag, a canal) is drawn exactly that wide from `width_m_zoom` on,
  at every zoom (base-2 exponential interpolation, each line at its own latitude), with its casing
  inside the width, so lines side by side touch with a thin divider. Null widths and maps without
  the column keep the class widths (docs/design/metre_widths.md).

## [0.10.0] — 2026-09-30

### Changed
- **Tunnels get light dashes on their fill** (`tunnel_fill_dash`, default `[1.2, 1.2]`, and
  `tunnel_fill_dash_color`, a translucent white that suits any road colour; `[]` turns it off), on
  top of the dashed casing, so a tunnel reads as one at a glance. A dashed class keeps only its own
  dashes.
- **A tunnel is an ordinary road with a tunnel style** (mapstyle's `docs/design/junctions.md`,
  rule 1). A tunnel was drawn in the lower band along its whole length, so at its mouth the street's
  round end lay across it and the street looked like a dead end. Now it goes to the lower band only
  where it really passes under a road it doesn't join (4 m either side of the crossing; at a shallow
  crossing, the whole stretch within 4 m of the road, but never into a mouth); the rest is drawn
  with the ground roads, in the tunnel's colours (an opaque faded fill, the two-tone dashed casing)
  with butt ends. A path above doesn't make an underpass. The edge stays one feature (clicks,
  filters, `rsColor`); its stretches are drawing pieces (source `tpieces`, `__rs_road` = its id).
  Replaces the tunnel mouth pieces: **`tunnel_portal_m` is removed** (an old settings file that
  sets it still loads; the key is ignored).
- **A road with only a `layer` tag acts the same, in the plain look.** One that passes over or under
  no road is drawn with the ground roads, so a `layer=-1` tunnel approach no longer looks cut off
  from the road it joins. One that does (a raised walkway over a street) is cut into stretches: over
  the road (clearing its drawn width at z17) in its own band with butt ends, the rest with the
  ground roads. A caller's `band_col` value still wins. Bridges keep their band.

### Added
- **Two-way roads end like one road.** A two-way road is drawn as two lanes side by side, each
  with its own round end, so every dead end and junction showed two bumps with a dip between
  them. Now each end of a two-way pair gets one round cap as wide as the whole road, under the two
  lanes (new source `ends`, layers `roads-ends-*` per plain band), except where a road drawn in a
  lower band meets that end (a tunnel mouth: the cap's ring would cross it). The lanes are unchanged, so
  both directions stay separately clickable. A cap draws only where both lanes share a colour, so
  maps coloured per direction keep their ends as before. It follows the class filter, the bridge
  and tunnel toggles, `rsFilter`, `rsColor` and the colour options. Setting: `twin_end_caps`
  (default `true`). Adds about 8–11 % to a page. Design: `docs/design/twin_ends.md`. Where a road
  in a lower band meets the end (a tunnel mouth), the cap is fill only: no ring across that road.
- **`directed_col`: say an edge is undirected.** Two-way roads are found by geometry (the same
  line, reversed), so a footway stored both ways, or a one-way street with a walking-only reverse
  edge, was drawn as two lanes. A pair is now two lanes only when neither edge is false in
  `directed_col`; otherwise it is one line, centred and full width. Null = directed (the geometry
  rule).

### Fixed
- **Dashed classes keep their dashes in tunnel and layer stretches** (each stretch layer gets the
  dashed sibling layers the whole-edge layers have).
- **Roads in the low / high bands can be clicked and hovered again.** Since 0.9.2 a road with a
  non-zero `layer` and no bridge / tunnel tag (a raised walkway) draws in `roads-high-*` /
  `roads-low-*`, and so do edges moved by `band_col`; those layers were missing from the pick
  pattern, so the road couldn't be selected.

### Changed
- **Link roads draw below every street, as in every established map style.** A `*_link` used to
  sort just under its parent class, so a `primary_link` covered the residential street it meets.
  Links now sort below every non-link street and above `service`, in their parents' order
  (`roads.z_order`: motorway_link 1.9 … tertiary_link 1.7), as openstreetmap-carto, OpenMapTiles,
  Mapbox Streets and OSM Americana do. A link the table doesn't list still sits just under its
  parent; settings can override any value. Design: `docs/design/junction_order.md`.

## [0.9.3] — 2026-09-30

### Added
- **A Tunnels row in the roads filter panel**, next to Bridges: switch every tunnel off and on, with
  its street names, arrows and mouth. From your own page: `rsSetTunnels(on)`. Shown only when the
  data has tunnels.
- **Draw order per edge: `band_col` and `order_col`.** Which road draws over which no longer has
  to come from its class and level alone. `band_col` names a column of -1 / 0 / 1 that puts an
  edge, casing included, under (`roads-low-*`) or over (`roads-high-*`) the ground roads: a
  sidewalk under its street, a zebra crossing over it; tunnels and bridges keep their band.
  `order_col` names a numeric column that orders edges inside their band instead of the class's
  `z_order` (clamped to -400 … 400, so `rsColor` still lifts a route over everything on its level).
  Both optional and per edge; without them the style is unchanged. Design:
  `docs/design/draw_order_per_edge.md`.

## [0.9.2] — 2026-09-30

### Changed
- **`rsColor` raises the roads it paints to the top of their level.** A highlighted route is no
  longer covered by a street it crosses: its line-sort-key goes up by 500 (levels are 1000
  apart), so a bridge above it still passes over it. `rsColor(null)` puts the order back.
- **Draw order follows the OSM `layer` tag.** Where roads cross, a tagged `layer` now decides
  which one is drawn on top (untagged: a bridge is 1, a tunnel -1, anything else 0). Before, a
  positive `layer` without a `bridge` tag counted as ground level, so a raised walkway was drawn
  under the street it passes over. The look still comes from the tags: deck styling and 3D decks
  only for `bridge`, the tunnel casing only for `tunnel`. Raised roads that aren't bridges draw
  plain in new layers `roads-high-*` (above the ground roads, below the bridges); lowered roads
  that aren't tunnels in `roads-low-*` (after the tunnels). A negative `layer` without a `tunnel`
  tag no longer gets the tunnel look.
- **Tunnel casings in two tones, never with empty gaps.** The dashed tunnel casing (osm-carto)
  left gaps where you couldn't tell whether two tunnel pieces connect. Now the casing is two dark
  shades of the road's own casing, a solid one with darker dashes on top (new layer
  `roads-tunnel-casing-dash` on top of `roads-tunnel-casing`): it is continuous, and the dash
  still says "tunnel". Settings: `tunnel_casing_dash` (default `[2, 2]`), `tunnel_gap_shade`
  (`0.25`) and `tunnel_dash_shade` (`0.5`): how much darker than the road's casing (an already
  dark casing, as in `mono`, keeps its own tone under the dashes).

### Fixed
- **A road running into a tunnel no longer looks cut off.** Tunnels draw under the surface roads,
  so at a tunnel mouth the surface road's casing and round end were painted across the tunnel's
  start like a wall. Now the first metres of the tunnel draw at street level (a new `portals`
  source and `roads-portal-fill` layer), and the road visibly runs into it. Recolouring
  (`rsColor`, `color_options`) and `rsFilter` reach those pieces too. Length: the
  `tunnel_portal_m` setting (default 8 m; `0` turns it off). A tunnel that passes under a street
  within 12 m of its mouth gets no piece, so that street stays whole. Feature ids and the JS API
  are unchanged.

## [0.9.1] — 2026-09-29

### Added
- **`roadstyle-mcp` on PyPI.** The MCP server under its own name, so the install is
  `claude mcp add roadstyle -- uvx roadstyle-mcp`. It has no code of its own: it installs
  `roadstyle[mcp]` (same version) and provides the command. Released together with roadstyle.
- **A Claude Code plugin.** `/plugin marketplace add Khoshkhah/roadstyle`, then
  `/plugin install roadstyle@roadstyle`: the MCP server and the agent skill in one install.
- **Listed in the MCP Registry** as `io.github.Khoshkhah/roadstyle`, published by the release
  workflow.

### Changed
- The license is declared as an SPDX expression (`license = "MIT"`), which setuptools requires
  from February 2027.

### Fixed
- **Base maps no longer go blank when you zoom in far.** Every base map has a last zoom level with
  real tiles: 16 for Esri's Light Gray and Dark Gray, 19 for Esri Streets, Satellite and
  OpenStreetMap, 20 for CARTO. Past it the map showed grey "Map data not yet available" squares
  (Esri answers with a real image, so nothing could tell) or nothing at all. Each base map now
  carries its `maxzoom`, and the map scales its last level up instead. New `Basemap.maxzoom` field
  (default 19); xyzservices providers bring their own.
- **Switching base maps updates the attribution.** It kept the first map's credit ("© CARTO" on
  an Esri map). Switching now rebuilds the base-map source, in the same place under the roads.
- **Roads appear even when the map starts late.** A map opened off screen (a background tab, a
  notebook output scrolled out of view) builds its sources only once it is shown; the inline data
  loader stopped waiting after 60 s and the map stayed empty. It now keeps waiting, and clears the
  self-check banner if the roads arrive after it appeared.

## [0.9.0] — 2026-09-29

### Added
- **osmnx edges render as they are.** `rs.render_edges(ox.graph_to_gdfs(G, nodes=False))` used to
  fail with `TypeError: unhashable type: 'list'`: osmnx keeps every differing tag of the OSM ways it
  merged as a list (`name=['Götgatan', 'Ringvägen']`). Each list now becomes its first present value
  (a merged `tunnel=[nan, 'yes']` stays a tunnel), and the `(u, v, key)` index becomes columns. New
  notebook `notebooks/10_osmnx.ipynb`.
- **An MCP server: roadstyle as tools for AI agents.** `pip install "roadstyle[mcp]"`, then
  `roadstyle-mcp` (stdio). Tools: `render_place` (any place name, roads downloaded with osmnx),
  `render_file` and `snapshot`. Each saves the map and returns its path, a summary and a PNG
  preview. A misspelt option is an error naming the closest valid keyword, errors reach the agent
  with their message, a download falls back to a second Overpass server, and without a CARTO key
  the map uses the keyless `esri_street` base map instead of watermarked tiles.
- **A warning for edges tagged both bridge and tunnel.** They are drawn as bridges; the usual cause
  is osmnx merging a tunnel with the bridge next to it. The warning names the osmnx setting that
  keeps them apart.

## [0.8.6] — 2026-09-28

### Fixed
- **The Street View window stays inside the map.** It could be dragged anywhere in the browser
  window, so on a page with a side panel it could end up under the panel - most easily by moving it
  while the panel was hidden and then showing the panel - and could not be reached again. Dragging now
  stops at the map's edges, and when the map changes size the window is pulled back inside.

## [0.8.5] — 2026-09-28

### Fixed
- **Classic -> Linked still showed a small panorama in a corner in a real browser** (0.8.4's fix held
  only headless). A panorama now exists only while it is on screen: hiding it (Classic, the window
  closed, a message) drops it, and the next Linked view builds a new one in a visible box.

## [0.8.4] — 2026-09-28

### Fixed
- **Classic -> Linked showed a black Street View panel** (one tile in the corner), on the window
  and on the side-by-side page: the panorama was set while its box was still hidden, so it drew at
  0x0. The box is shown first now, then the panorama is set and told its size.

### Added
- **`rsGetStreetViewSpot()` and the `rs:streetviewspot` event: where the Street View spot is, exactly.**
  The edge (`id`, `properties`), metres along it (`m`) and its length, the point (`lng`, `lat`), where
  the viewer looks (`heading`) and the road's own direction (`roadHeading`) - for placing something
  at a precise spot and direction. `source` says whether it is current: `"panorama"` when Linked put it
  there, `"map"` after a click or step (Classic cannot report the viewer's walk).

## [0.8.3] — 2026-09-28

### Added
- **`street_view_key=` on every map's floating Street View window**, not only on
  `render_street_view`: with a Google Maps JavaScript API key the window's bar offers the same
  **Linked** (a panorama; the map marker walks with the viewer) / **Classic** (the keyless embed)
  switch, remembered in the browser. Without a key the window is unchanged.

## [0.8.2] — 2026-09-28

### Added
- **`street_view_key=` on `render_street_view`: the map marker walks with the viewer.** With a
  Google Maps JavaScript API key the panel is a real panorama instead of the keyless embed: every
  step and turn inside it moves the marker (and pans the map to keep it in view), and only Google's
  own street imagery is shown - the embed also offered people's indoor photos. Without a key the
  page is unchanged. **Both versions stay on the page:** a switch in the panel's bar flips between
  **Linked** (the panorama) and **Classic** (the embed) at the spot the viewer is at, remembered in
  their browser. The walking marker is snapped onto the road as drawn, in its lane.
- **`rsSetStreetViewMarkerAt(lng, lat, heading)`**: the marker at any spot, off the clicked edge if
  need be; the next selection or step returns it to the edge.

## [0.8.1] — 2026-09-28

### Changed
- **The switcher offers Light Gray first, and always a blank map.** The default `basemaps` list is
  `esri_gray`, `positron`, `osm`, `satellite`, `voyager`, `dark_matter`, `blank`.
- **No black text on the web map.** The legend, the filter control, the base-map menu, popups and
  hover tooltips, the map's own buttons (2D/3D, Street View), the scale bar and the attribution use
  soft slate (`#334155`, `#475569`) instead of `#16181d` or the browser's black.

## [0.8.0] — 2026-09-27

### Changed
- **The base-map button is a map control**, last in the top-right column after zoom, 2D/3D and
  Street View, with their size and look; its menu opens to its left. It used to sit on `<body>` at
  the bottom right, so a host page with a side panel had to move it by hand
  (`.bm-icon{right:...}`); now it moves with an inset `#map` like the other controls, and those
  old host rules are outranked and do nothing.

### Added
- **`zoom_readout=`** (default `True`): `False` leaves out the "z 13.2" read-out beside the scale bar.

## [0.7.1] — 2026-09-27

### Added
- **`rs.render_street_view(..., layout="below")`** (CLI `--layout below`): the map on top and
  Street View under it, with a divider dragged up and down; `panel_width` is then its share of the
  height. `"beside"` (next to the map) stays the default.

### Changed
- The side-by-side page's header is one compact row (title · road name, then ◀ ▶) instead of two.
- The Street View pages switch to their phone layout only under 520 px (was 700): a docs page's
  text column (~690 px on a laptop) showed the side-by-side page stacked, without its divider, and
  the floating window as a full-width sheet.
- Docs: a **Street View** page with a live demo of each version (the floating window, beside the
  map, below the map); the Manual's colour-by demo opens on the data, its samples drop the
  default `backend="web"`.

- **Docs redesigned**: by task (Get started; seven short guides, each one screen with a live map;
  Gallery; Reference tables; Studio), roadstyle's colours and logo, cards and tabs. Old URLs
  redirect.

### Fixed (layout)
- `render_edges(backend="lonboard", view_3d=True)` (any web-only keyword) raised a TypeError from
  `lonboard.Map`; web-only keywords are now dropped, as on folium.
- The overlay **Layers** control sat on top of the base-map button; it now sits above it (and
  follows a host page's side panel like the button).

### Fixed
- Stepping Street View along a road (◀ ▶) pans the map when the marker nears its edge, so the
  marker stays in view.
- **A map whose Street View window was left open stopped working (0.7.0).** Reopening the window
  on load ran before the marker's state existed; the error stopped the page before any road was
  drawn, so nothing could be selected. The window now reopens once the map has loaded.
- The window's remembered state (open, place, size) is kept per page, not per site: a window
  enlarged on one map no longer reopens over another page's small embedded map. A reopened
  window is also kept to at most 60% of the map and inside it.
- On a two-way road the Street View marker sat 2.5 m right of the centre line, which is off the
  drawn road when zoomed in. It now sits on its direction's lane as the map draws it (the
  layer's own line-offset at the current zoom); Google still gets the 2.5 m lane point.

## [0.7.0] — 2026-09-26

### Added
- **Street View marker and steps.** While Street View is shown (the window, or the side-by-side
  page), a marker on the map (a dot and a viewing cone) shows where it stands and which way it
  looks. **◀ ▶** buttons walk 15 m back or forward along the edge, so a road can be followed
  without clicking the map again. JS: `rsStreetViewStep(m)` (event `rs:streetviewmove`),
  `rsSetStreetViewMarker(on)`.

### Fixed
- `rsSelect(id)` anchored its popup (and now the Street View spot) at the edge's middle VERTEX,
  which on a two-point edge is its end; it now uses the middle of the length (inline and tiled).

## [0.6.0] — 2026-09-26

### Changed
- **The Street View window is the default** (`street_view="window"`): every map gets a Street View
  button. `street_view=True` keeps the old plain link in the popup, `False` turns it off.
  `render_street_view` pages keep only their own panel.

## [0.5.0] — 2026-09-26

### Added
- **`rs.render_street_view(edges)`**: a page with the map and Google Street View side by side.
  Click a road and Street View shows it, looking the way the edge runs (no new window, no API
  key). A draggable divider shares the width (`panel_width=42`, `resizable=True`); on a phone,
  Street View sits under the map. Google's embed loads only in a served page (http/https);
  opened from disk, the panel says how to serve it and links to Street View instead.
  Live demo in the web-backend docs.
- **`street_view="window"`** (web backend): a Street View button on the map opening a floating
  window that follows each clicked road: drag it by its title bar, resize it by its corner; it
  opens at the map's corner (clear of the host page's own panels) and remembers open state,
  place and size per browser. Nothing is loaded from Google while it is closed. The popup link
  opens it instead of a new tab. JS: `rsSetStreetView(on)`, event `rs:streetviewchange`.
- **CLI `--page dashboard | report | street-view`**: the ready-made pages from the shell, with
  `--panel-width` / `--no-resize` for the street-view one.

### Changed
- The Street View link (and `rs:select`'s `detail.streetView`) now points at the nearest spot on the
  clicked edge's own geometry, the road's centre line, instead of the raw click. Clicks on a
  drawn lane, or at an overview zoom, landed metres off the road, so Google often picked a
  nearby indoor photo (a shop interior) instead of the road's Street View imagery. A two-way
  road's twin edges (one line) then each step 2.5 m right, into the middle of their own lane,
  so the two directions no longer share one spot.

## [0.4.2] — 2026-09-26

### Added
- **`street_view=True`** (web backend): a Google Street View link in the road popup / panel, at
  the clicked point and facing the clicked edge's direction, so a road's two directions get
  opposite headings. A plain maps URL, no API key; `street_view=False` turns it off.
  The URL also rides on `rs:select` as `detail.streetView`, for host pages with their own panel.
- **`skills/roadstyle/SKILL.md`**: an agent skill for code that *uses* roadstyle (the one call,
  the data contract, the JS API, the traps); **`AGENTS.md`** for agents working on the repo;
  **`llms.txt`** at the docs site root.
- **`rs.snapshot(..., scale=)`**: device pixel ratio (default 1); `scale=2` for sharp PNGs on HiDPI screens and in print.

### Changed
- Field names in the click popup and the hover tooltip are **bold**, values plain.
- Docs site merged from 15 pages to 9 (Home, Manual, Gallery, Studio, Web backend, Embedding,
  Parameters & API, Palettes/base maps/settings, Engines); the old URLs redirect. Parameters &
  API is now the one complete keyword reference, per backend.
- PyPI summary rewritten; the CLI's `--palette` accepts `mono`.
- README cut to a one-screen overview with a sharp 2x hero image (`docs/build_gallery.py`);
  the parameter tables live in the docs, base maps & API keys moved into the docs (now the palettes page).

### Fixed
- `rs.snapshot(html_string, ...)` raised `OSError: File name too long` instead of rendering it.
- `render_edges(backend="folium", tiles=True)` (or `view_3d`, `street_view`, … any web-only
  keyword) raised a `TypeError` from `folium.Map`; web-only keywords are now dropped on folium.

## [0.4.1] — 2026-08-29

### Added
- **Base map API key resolution & third-party provider support**:
  - Full API key resolution for commercial tile providers (CARTO, Mapbox, Stadia, Thunderforest, Jawg, MapTiler, etc.).
  - Added `roadstyle.set_api_key(key, provider=None)` and `roadstyle.get_api_key(provider=None)` for session management.
  - Added `api_key` parameter across all rendering backends (`render_edges`, `render_web`, `render_folium`, `render_lonboard`, and `to_spec`).
  - Automatic environment variable resolution (`CARTO_API_KEY`, `MAPBOX_API_KEY`, `STADIA_API_KEY`, `THUNDERFOREST_API_KEY`, `ROADSTYLE_API_KEY`).
  - Persistent config file support in `~/.config/roadstyle/roadstyle.json` and `./roadstyle.json`.
  - Automatic injection of `?key=` parameter for CARTO basemaps to prevent "API KEY REQUIRED" watermark.

### Fixed
- **`name=` shows as the page heading.** `render_dashboard` / `render_report` (and the studio's
  *Title* knob) now put the name in the sidebar's `<h2>` as well as the browser-tab `<title>`;
  before, the heading was stuck on the template's hardcoded text.

## [0.4.0] — 2026-07-24

### Added
- **`roadstyle studio`** — the Streamlit workbench now ships inside the package (`roadstyle/studio/`)
  and launches from one command: `pip install "roadstyle[studio]"`, then `roadstyle studio` (no repo
  checkout). The subcommand forwards every extra argument to `streamlit run`, so
  `roadstyle studio --server.port 8502` behaves as usual. Sample networks download on first use
  (cached under `~/.cache/roadstyle`), or are read straight from the repo when run from a source
  checkout. The `ui/studio/` tree keeps only the shared `samples/`.
- **`roadstyle[all]`** — one extra that pulls every user-facing extra
  (`numeric`, `basemaps`, `lonboard`, `duckdb`, `arrow`, `tiles`, `studio`).
  `[dev]` now builds on it (`roadstyle[all]` + pytest/ruff/mypy) instead of
  hand-listing packages — so it gains `streamlit` and can't drift.

### Fixed
- **Web backend honours `legend=`.** `render_edges(backend="web", color_by=…, cmap=…)` (and the CLI
  `--color-by … -f web`) now render the data styler's legend — a continuous ramp or categorical key,
  drawn as a single legend-only entry (no *Colour by* dropdown) — matching the folium backend.
  Previously a data-coloured web map showed no key unless you used `color_options`. `legend=False`
  opts out; class-styled maps are unchanged (they carry the road-type filter, no legend).

## [0.3.0] — 2026-07-24

### Added
- **`render_dashboard()` / `render_report()`** — one call renders a self-contained page: the styled
  map with the built-in controls off and a bundled sidebar injected (the dashboard's query /
  colour-by / class-filter + legend / table UI, or the report's stats panel), wired through the
  public `window.rs*` API. Returns a `WebMap` (`.save("dashboard.html")`). The sidebar templates now
  **ship inside the package** (`roadstyle/templates/`), so `pip install roadstyle` builds these pages
  with no repo checkout; `sidebar_html("dashboard" | "report")` returns the fragment to copy and
  reshape.

### Changed
- `ui/dashboard/build.py`, `ui/report/build.py` and the studio Dashboard / Report pages now wrap the
  packaged `render_dashboard` / `render_report` — one source of truth for the sidebars.

## [0.2.2] — 2026-07-24

### Changed
- **In-map controls restyled** (web backend, `web_template.html`) — the road-class filter,
  colour-by dropdown, legend, base-map menu and overlay control now share one look: muted
  uppercase headers, an accent for the active/hover state, soft shadows and hairline borders. The
  colour-by dropdown and filter are grouped into a single anchored top-left stack, fixing a stray
  top gap and an overlap with the native zoom controls.
- **Popup and hover tooltip are now translucent**, with a backdrop blur that keeps text legible
  over busy maps.

### Added
- Studio (repo tooling, not on PyPI): the **Map** page gains a multi-column colour-by with an
  in-map dropdown + legend, and a shared `colour_by_section` across Map / Dashboard / Report offers
  numeric **and** low-cardinality categorical columns (`bridge`, `oneway`, `layer`, …), drops
  id/key columns, and picks a discrete `min(5, n)` categorical scale or a continuous p2–p98 ramp
  per column (unmapped edges stay neutral). The **dashboard sidebar** is restyled to match the
  report and gains a road-class legend; Dashboard and Report gain a *Decorations* (labels / arrows)
  section.

## [0.2.1] — 2026-07-23

### Added
- **Report sidebar UI template** (`ui/report/`) — a stats-forward panel over any web map: KPI
  cards (edges / classes / named roads / length), the active colour-by legend, a checkbox filter
  for overlay layers and road types, search, and a selected-road read-out. Wired entirely through
  the public `window.rs*` API; a matching **Report** page joins the studio.
- **`RS_CLASS_COL` / `RS_CLASS_COLORS` JS globals** (web backend) — the column `RS_CLASSES` came
  from, and each class's baked fill colour, so a custom UI can build a by-class legend or filter.
- Studio **Dashboard** and **Report** pages gain a *Hover tooltip* section (`tooltip=`).

### Changed
- **Panel legend and road-class filter collapse by default** in panel mode (`popup_mode="panel"`),
  reclaiming the space above the record read-out; floating maps are unchanged.

### Fixed
- **Panel search matches column names too.** Bridges are `bridge=yes` (no *value* contains the
  string "bridge"), so a value-only search found nothing; the built-in `_sideSearch` and the report
  sidebar now also match the query against the column name when that field is set, so `bridge`,
  `tunnel`, `oneway`, … resolve.

## [0.2.0] — 2026-07-22

First PyPI release.

### Changed
- **`compress` is now on by default** for web maps (3–4× smaller files; sources under 256 KB
  stay inline). `compress=False` / `--no-compress` writes plain JSON. Gzip blobs are stamped
  with `mtime=0`, so the same map now renders byte-identical across runs.
- Version is single-sourced from `pyproject.toml` (`roadstyle.__version__` reads the install
  metadata).

### Added (vector tiles)
- **`tiles=True` (web backend)**: pack the roads — and the street-name/arrow annotation slots —
  as a **PMTiles vector tileset embedded in the single HTML file**, served to MapLibre from
  memory via an in-page `pmtiles://` protocol (vendored pmtiles.js). MapLibre parses only the
  tiles in view: ~10⁵-edge maps boot in a couple of seconds and stay responsive, still offline,
  still one file. Low zooms carry simplified geometry and only the classes the settings
  `minzoom` table shows there. The full JS API, popups and hover/select work unchanged — full
  per-edge attributes travel in a gzipped sidecar table sharing the same index-id space.
  New extra `roadstyle[tiles]` (mapbox-vector-tile + pmtiles), CLI `--tiles`, settings knobs
  under `config.tiles` (zoom range / extent / clip buffer). Class thinning in the tiles
  follows the `minzoom` parameter exactly like the inline version — off by default
  (residential visible at the opening zoom), opt-in with `minzoom=True`. The dashboard builder
  (`ui/dashboard/build.py --tiles`) and both studio pages (a *Vector tiles* toggle) expose it,
  and notebook/studio previews of tiled maps keep the vendored MapLibre v4 (the CDN v3 preview
  predates promise-style `addProtocol`).

### Fixed (grade separation on walking/cycling networks)
- **Solid roads vanished from maps with dashed classes**: `__rs_dash` is baked as null on
  non-dashed edges and MapLibre's `["has"]` counts a present-null as true — the not-dashed
  exclusion filter silently dropped every solid-class road from the fill/casing layers, so
  walking/cycling maps showed the *basemap's* streets instead of roadstyle's (and stacking
  around bridges looked wrong). The filter is now null-safe (`to-boolean`).
- **Stacked structures order by OSM `layer`**: `lvl` now carries the layer value (bridge ≥ +1,
  tunnel ≤ −1), so a layer=3 viaduct draws above a layer=1 footbridge instead of falling back
  to class importance.
- **Dashed-class bridges get a real deck**: the black bridge casing now includes footway /
  cycleway / path bridges, with a solid underlay (the class's light casing colour) beneath the
  dashes — the osm-carto footbridge look. Previously a path bridge drew as bare floating
  dashes, letting whatever passed underneath show through the gaps.
- **Draw-priority review for walking/cycling classes** (aligned with osm-carto's z_order):
  `service` moved BELOW `pedestrian`/`living_street` (was above — a parking alley could cover
  a plaza), `track` slots just above `footway`, `steps` just below (ties used to break
  arbitrarily), and `platform` gets an explicit bottom-of-stack entry (unknown classes default
  to residential priority — railway platforms were drawing at street level). Dashed classes
  (footway/cycleway/path) now honour the table too: their layers draw UNDER the solid
  casing+fill of the same grade, so a street covers a footpath crossing it (osm-carto order —
  they used to ride above everything as a side effect of the sibling-layer construction).
  Bridge-bucket dashes keep their deck sandwich on top: a footbridge is a structure, not a
  surface marking.
- **Overlay click precedence follows the visual stacking**: an `"over"` overlay (POIs) wins
  the click, then the roads, then `"under"` overlays (zone fills) — previously ANY clickable
  overlay ate the click, so a road inside a clickable zone could never be selected and
  dashboards got no `rs:select` for it. A selected road now also reports the interactive
  overlays under the click — the popup/panel appends a section per overlay, `rs:select`
  carries `detail.overlays` (`[{label, fields, properties}]`), and the dashboard sidebar
  renders road + zone together.
- **Overlay hover tooltips** (`Overlay(tooltip=[...])`): overlays get the same split the road
  layer has — `popup` fields on click, `tooltip` fields following the mouse. Direct clicks on
  ANY interactive overlay (sensors/POIs included, not just zones under a road) now dispatch
  `rs:select` (`detail.overlay` = its label), so dashboard sidebars show overlay info without
  extra wiring.
- Studio: every sidebar section is a collapsible expander (Data and Look start open); each
  overlay gets "Click popup columns" and "Hover tooltip columns" pickers.
- Studio: tiled maps preview correctly and show an "embedded vector tiles" badge. Vendored
  MapLibre v4 stalls ANY roads source (GeoJSON or vector) inside sandboxed iframes, so tiled
  previews go through the same CDN v3 slim variant as inline ones — pmtiles.js's Protocol is
  v3-compatible. Verified in a live Streamlit session.

### Added (release engineering)
- CI: lint + tests on Python 3.10–3.13, plus a headless-Chromium smoke test that boots a saved
  map and asserts the data reached MapLibre (`tests/test_web_smoke.py`).
- Tag-triggered PyPI release workflow (trusted publishing).
- The web page template now lives in `static/web_template.html` (was an inline Python string) —
  same output byte-for-byte.
- Docs: kepler.gl comparison + an explicit practical size ceiling for inlined maps.

### Added (2026-07 wave)
- **One settings file** for every styling default (`data/defaults.json`) with the override
  ladder: `~/.config/roadstyle/roadstyle.json` → `./roadstyle.json` → `$ROADSTYLE_CONFIG` →
  `rs.use_settings(...)` → per-call `render_edges(..., settings=...)`. The theme system was
  removed (single light-grey casing; black on bridges; primary base map is a setting).
- **JavaScript API**: `window.rsSetBasemap/rsSetClasses/rsSetColorField/rsSetOverlay/
  rsSetView3D/rsSelect/rsDeselect` — every in-map control scriptable and event-emitting
  (`rs:*` CustomEvents) — plus **id-set queries**: `rsQuery(predicate[, layer])` returns ids;
  `rsFilter/rsColor/rsHighlight/rsGetProps/rsFocus` act on the set, on roads or any overlay.
- **UI templates** (`ui/`): the sidebar dashboard (query box with SQL-style syntax, verb
  buttons, clickable results table → select + fly-to, detail panel, base-map/colour-by selects).
- **3D bridges**: ramped extruded decks with whole-structure hover/select, black side-strip
  casing (`bridge_decks.casing_px`), width trimmed by `bridge_decks.width_scale`, and a 2D LOD —
  flat cased lines below `bridge_decks.flat_below` (default 16) so bridges stay road-width and
  visible at overview zooms.
- **Tile-less base maps** `blank` / `blank_dark` (plain background colour; saved maps make zero
  network requests); `from_duckosm()`; `rs.snapshot()` (headless-browser PNGs); annotation
  slots (alternating names/arrows); `minzoom` class hiding; scale bar + zoom read-out;
  `road_popup="panel"`; overlay styling defaults in settings; compress; the docs gallery.

Goal: generalize roadstyle from an OSM-only tool into a reusable, data-driven road-map
styling library that can also be embedded in a website. The existing OSM styling stays
byte-for-byte unchanged; everything new is additive.

### Added
- **Curated default road popup**: `road_popup=True` (default) now shows a concise field set
  (`DEFAULT_ROAD_POPUP` = name, edge_id, edge_ref, highway, lanes, bridge, tunnel) instead of every
  column — `name` as the bold title (no label), `bridge`/`tunnel` only when the road actually is one,
  and blank / `nan` values dropped. Pass `road_popup=[fields]` for a custom set or `road_popup="all"`
  for every column; `road_popup=False` still disables it.
- **Per-edge colour table**: `render_edges(edges, color_table={edge_id: colour})` paints each edge
  from your own map (dict / `Series` / DataFrame with `color_key`+`color_col`) instead of by road
  class — for clusters, routes, metrics, etc. Edges not in the table get a **gray** fallback; class
  widths + casing are kept so the network still reads as roads. `colors="self"` does the same from
  a colour column already on the data. New `ColorTableStyler`; works on every backend.
- **MapLibre `web` backend is now the default** (`render_edges` `backend="web"`); the CLI's `-f web`
  emits it too and is the default format. The old `-f web` roadstyle.js page moved to **`-f rsjs`**
  (resolving the name clash). Folium-specific features (legends, filter panel) stay on
  `backend="folium"` / `-f folium`.
- **Web-backend UI toggles**: `arrows`, `labels`, `filter_control` (a new collapsible **road-class
  filter panel** — a checkbox per class present, hides that class across every road layer), and
  `basemap_switcher` (the in-map base-layer dropdown). All default `True`; CLI flags `--no-arrows`,
  `--no-labels`, `--no-filter`, `--no-basemap-switcher`.
- **Web-backend boundary overlay**: `render_edges(edges, backend="web", boundary=…)` draws a dashed
  outline on top of the roads (e.g. the area the network was clipped to). Accepts a shapely
  geometry, a `GeoSeries`/`GeoDataFrame` (reprojected to EPSG:4326), or a GeoJSON mapping; `None`
  (default) draws nothing. Rendered as its own `boundary` layer, so it is excluded from the
  road-class filter and from hover/click picking.
- **MapLibre `web` backend** (`render_edges(backend="web")` → a `WebMap` with `.save()`): a
  self-contained, **zoom-correct** vector map matching openstreetmap-carto. Per-zoom road widths
  (osm-carto width-by-zoom curve) instead of fixed pixels; **two-way directional lanes** via a
  pixel-proportional `line-offset` (`offset_frac`/`width_frac`/`offset_zoom`); direction **arrows**
  and curved **street names** (native symbol layers); **hover/select** via `feature-state`; an
  in-map **base-layer switcher**; class-based **draw order**; and **tunnel/bridge grade
  separation** — one baked `lvl` (from optional `tunnel`/`bridge`/`layer` columns) orders tunnels
  underneath (dashed + faded) and bridges on top (heavier, square-capped casing). The saved HTML
  **bundles MapLibre inline and inlines the data**, so it opens offline from disk with no server.
  Distinct from `save`/`-f rsjs` (the roadstyle.js spec page). See `docs/web-backend.md`.
- Command-line interface: a `roadstyle` console script (`roadstyle.cli`) renders any road file
  from the shell — `roadstyle edges.gpkg -o map.html --theme dark`, with `--include/--exclude`
  filtering, data-driven `--color-by/--cmap/--width-by`, and `-f folium|web|spec|geojson` output.
  Every flag mirrors a `render_edges` keyword. No Python required to make a styled map.
- Interactive selection that **returns the result**: clicking a road in `roadstyle.js` fires
  `onSelect(feature, layer)` (and `onDeselect`) with the edge's GeoJSON feature — geometry +
  properties incl. `__rs_class` — plus a `getSelection()` query method, so a custom page UI can
  react (single-select; click again / the map background to deselect). See `docs/embedding.md`.
- Canonical browser renderer: `static/roadstyle.js` (+ `roadstyle.css`) — one drop-in
  `RoadStyleMap` class (headless core: `load`/`setFilter`/`highlightRoad`/`getRoadClasses`, geometry
  sandwich, hover/selection; plus opt-in legend & road-type filter widgets). `to_html` now **inlines
  this same file** instead of a hand-written copy, so the embedded and standalone renderers can't
  drift (enforced by a test). Shipped as package data.
- Packaging/quality: MIT `LICENSE`, `py.typed` marker, richer `pyproject.toml` metadata
  (classifiers, keywords, URLs), optional extras (`numeric`, `basemaps`), and `ruff`/`mypy` config.
- Data-driven styling: color/size roads by any **categorical** (`color_by`+`colors`) or
  **numeric** (`color_by`+`cmap`+`width_by`) column, with auto legends; both folium & lonboard.
- Stack-agnostic JSON output: `to_spec` (canonical data + baked-in style + legend), `to_geojson`,
  `to_html(full=…)`, `to_iframe`, `save`, `save_spec`/`load_spec` — embed maps in any website
  (Leaflet / MapLibre / iframe; see `docs/embedding.md`).
- Canonical input layer: `RoadEdges` + `normalize_edges`/`load_edges` (normalize-at-boundary).
- Input validation with clear error messages; configurable `StyleConfig`; registries for custom
  palettes/themes/basemaps; palette JSON I/O (`save_palette`/`load_palette`).
- Docs: parameter reference, embedding guide, frontend-integration guide (baked HTML / JSON API /
  JS port), comparison vs `.explore()`/prettymaps, and a runnable example notebook.

### Verified by adoption
- `sweden-road-data` (`nvdb_acquirer.viz.aadt_map`): renders NVDB vehicle edges coloured by AADT
  traffic volume via `render_edges(color_by="aadt", cmap="YlOrRd", width_by=…)` — confirmed on
  927 real Nacka edges (AADT 1–37,828), both folium & lonboard.

### Fixed
- **Internal `lvl` is hidden from web popups/tooltips.** The web backend injects `lvl` (grade-
  separation elevation, -1/0/+1) for draw ordering; like `twoway` it's now skipped in the default
  popup/tooltip (still present in the feature data for z-ordering). Data columns such as `lanes`
  and `edge_ref` keep showing.
- **Large integer ids no longer round in web popups/tooltips.** Property integers past
  `Number.MAX_SAFE_INTEGER` (2^53) — e.g. a content-hash `edge_id` — were inlined as JSON numbers
  and silently rounded by the browser's `JSON.parse` (last digits changed). They're now emitted as
  JSON **strings**, so they display exactly. Display-only: feature ids are MapLibre-generated
  (`generateId`), so styling / filtering / feature-state / `color_options` are unaffected.
- **`tooltip=` now works on the `web` backend.** The shared `tooltip=` argument (and CLI
  `--tooltip`) was silently swallowed by the web backend, which only read its own `road_tooltip` —
  so the default backend produced no hover tooltip. `tooltip=` is now accepted as an alias that
  fills `road_tooltip` when unset, so the same call works across `web` / `folium` / CLI.
- `roadstyle.js` edge selection now works: clicking a road visibly highlights it (the
  glow is sized to cover the edge, so the colour changes even on wide roads), clicking it again
  or clicking the map background deselects it, and a filtered-out edge drops its selection. The
  highlight overlay is non-interactive so repeat clicks reach the road underneath.

### Changed
- Repositioned as an opinionated OSM road-cartography layer that **reuses** mature libraries —
  `branca` (colormaps + legends), `mapclassify` (numeric classification), `xyzservices` (basemaps) —
  instead of reinventing them.

## [0.1.0]

### Added
- Initial release: OSM-theme road/edge styling for folium & lonboard.
- Two palettes (`highsat`, `carto`); three themes (`light`, `dark`, `satellite`).
- Geometry-sandwich rendering; interactive folium layer (dynamic casing, hover highlight,
  road-type filter panel); thumbnail base-layer switcher; neon-violet selection overlay.
