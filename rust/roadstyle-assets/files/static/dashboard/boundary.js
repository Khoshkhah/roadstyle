// The area boundary (docs/design/dashboard_templates.md, 3.3): what the dashboard does with the map option `boundary`. The outline is the style's own
// (the source and the dashed line "boundary", with the look of the config files). This shades the outside, and limits the camera to the boundary's
// bounds. The fields of O.dashboard.boundary turn each part on. A page with no `boundary` has neither.
import {map, O, RS_LOADED, _src} from "./core.js";

const _bdWorld = [[-180, -85], [180, -85], [180, 85], [-180, 85], [-180, -85]];
// the outer rings of the polygons of the style's boundary source, and every coordinate of it. A tiled page has the boundary in its tiles, with no
// GeoJSON: the page gives the shape (O.boundary_shape)
function _bdShape(){
  const role = _src("boundary"), src = role && map.getSource(role.source), fc = (src && src.type === "geojson" && src.serialize().data) || O.boundary_shape;
  if(!fc || !fc.features) return null;
  const rings = [], all = [];
  const walk = c => Array.isArray(c[0]) ? c.forEach(walk) : all.push(c);
  for(const f of fc.features){
    const g = f.geometry; if(!g) continue;
    walk(g.coordinates);
    if(g.type === "Polygon") rings.push(g.coordinates[0]);
    else if(g.type === "MultiPolygon") g.coordinates.forEach(p => rings.push(p[0]));
  }
  return all.length ? {rings, all} : null;
}
const _bdBox = all => all.reduce(([w, s, e, n], [x, y]) => [Math.min(w, x), Math.min(s, y), Math.max(e, x), Math.max(n, y)], [180, 90, -180, -90]);
// The boundary of the style of the moment: at the start, and again for a new style (rs.setStyle). The shade and the limits of the old style go, and
// the new style's own come if it has a boundary source. The handlers are made once and read the limits of the moment.
let _bdBound = false, _bdLim = null, _bdZoom = null;
export function initBoundary(){
  const rules = O.dashboard && O.dashboard.boundary;
  if(!rules || !(rules.dim || rules.limit)) return;
  const dark = () => document.documentElement.dataset.rsTheme === "dark";
  const dimOpacity = () => dark() ? rules.dim_dark : rules.dim_light;
  if(!_bdBound){
    _bdBound = true;
    // The move back into the limits starts after the moveend, not in it: a zoom or a drag that stops the move back makes MapLibre fire moveend from
    // stop(), and an easeTo there broke the render loop ("this._onEaseFrame is not a function" at each frame: a blank map that did not move again).
    // The center at the edge can be a rounding (2e-10 degrees) outside the limits: a difference under 1e-7 degrees is no move (else it eased for ever).
    map.on("moveend", () => {
      if(!_bdLim) return;
      setTimeout(() => {
        if(!_bdLim || map.isMoving()) return;
        const c = map.getCenter(), x = Math.min(_bdLim.hi[0], Math.max(_bdLim.lo[0], c.lng)), y = Math.min(_bdLim.hi[1], Math.max(_bdLim.lo[1], c.lat));
        if(Math.abs(x - c.lng) > 1e-7 || Math.abs(y - c.lat) > 1e-7) map.easeTo({center: [x, y], duration: 250});
      }, 0);
    });
    map.on("resize", () => { if(_bdZoom) _bdZoom(); });
    document.addEventListener("rs:themechange", () => { if(map.getLayer("rs-boundary-dim")) map.setPaintProperty("rs-boundary-dim", "fill-opacity", dimOpacity()); });
  }
  const start = () => {
    if(map.getLayer("rs-boundary-dim")) map.removeLayer("rs-boundary-dim");
    if(map.getSource("rs-boundary-dim")) map.removeSource("rs-boundary-dim");
    if(_bdLim){ _bdLim = null; _bdZoom = null; map.setMinZoom(null); }
    const shape = _bdShape();
    // the box of the limit's area: the page writer gives it (boundary_limit: true takes boundary's, else the area that the page gives). A JavaScript
    // host page whose style comes later (rs.setStyle) has no page writer: the box is the one of the style's own boundary
    const area = rules.bounds || (shape && _bdBox(shape.all));
    if(rules.limit && area){
      const [w, s, e, n] = area;
      // the center stays inside the bounds and their margin; the lowest zoom is `zoom_out` levels under the zoom that fits the boundary
      const px = (e - w) * rules.limit_pad, py = (n - s) * rules.limit_pad;
      _bdLim = {lo: [w - px, s - py], hi: [e + px, n + py]};
      _bdZoom = () => { const c = map.cameraForBounds([[w, s], [e, n]], {padding: 0}); if(c) map.setMinZoom(Math.max(0, c.zoom - rules.zoom_out)); };
      _bdZoom();
    }
    if(rules.dim && shape && shape.rings.length){
      map.addSource("rs-boundary-dim", {type: "geojson", data: {type: "Feature", properties: {}, geometry: {type: "Polygon", coordinates: [_bdWorld, ...shape.rings]}}});
      // under the roads and under the outline: before the first layer of the page that is not the backdrop, the base map or a layer of the base-map box
      const first = map.getStyle().layers.find(l => l.id !== "bg" && l.id !== "basemap" && !l.id.startsWith("vbm-") && !l.id.startsWith("rs-top-") && l.id !== "rs-boundary-dim");
      map.addLayer({id: "rs-boundary-dim", type: "fill", source: "rs-boundary-dim", paint: {"fill-color": "#000000", "fill-opacity": dimOpacity()}}, first && first.id);
    }
  };
  RS_LOADED ? start() : map.once("load", start);
}
