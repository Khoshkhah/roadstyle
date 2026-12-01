"""Live data for a new day (docs/guides/dashboard-manual/javascript.md, "Live data: a new day"): a day picker in the panel, added with `dashboard={"panel": {"sections": ...}}` and `page_script=`, loads the
file of a day and gives it to `rs.setData`; the next day replaces the values of the day before. The files are routes of a fake address, so the page can fetch them.
Skipped without playwright."""
import json

import pytest

pw = pytest.importorskip("playwright.sync_api")

import roadstyle as rs  # noqa: E402

_URL = "http://rs.test/flow.html"
_DAYS = ["2026-10-27", "2026-10-28"]
_ROWS = {"2026-10-27": [100, 400, 900, 200, 600, 50], "2026-10-28": [800, 100, 300, 950, 20, 500]}
_SCRIPT = """
  function start() {
    const pick = document.getElementById("day");
    const show = day => rs.setData(`flow-${day}.json`, {colorBy: "flow", legend: {title: "Flow, " + day}});
    pick.onchange = () => show(pick.value);
    show(pick.value);
  }
  window.rsReady ? start() : document.addEventListener("rs:ready", start, {once: true});
"""


def _edges(n=6):
    import geopandas as gpd
    from shapely.geometry import LineString
    return gpd.GeoDataFrame({"highway": ["primary"] * n, "name": [f"Street {i}" for i in range(n)], "edge_id": list(range(1, n + 1))},
                            geometry=[LineString([(18.0 + i * 1e-3, 59.30), (18.0 + i * 1e-3, 59.31)]) for i in range(n)], crs=4326)


def _page():
    picker = "<select id='day'>" + "".join(f"<option>{d}</option>" for d in _DAYS) + "</select>"
    return rs.render_dashboard(_edges(), basemap="blank", live_data=True, name="Flow by day",
                               dashboard={"panel": {"sections": [{"id": "day", "label": "Day", "html": picker}]}},
                               page_script=_SCRIPT).html


def test_page_script_and_page_style_are_the_last_things_of_the_body():
    h = rs.render_edges(_edges(), backend="web", page_script="window.X = 1; // </script> inside", page_style="body{--x:1}").html
    assert "<style>body{--x:1}</style><script>window.X = 1;" in h and h.index("window.X = 1;") > h.index("rsDashboard")
    assert "// </script> inside" not in h and "<\\/script> inside" in h and h.count("</body>") == 1
    assert h.rstrip().endswith("</script></body></html>")


def test_a_day_picker_gives_each_day_its_numbers_and_the_next_day_replaces_them(tmp_path):
    html, errors, legends = _page(), [], []
    with pw.sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.route(_URL, lambda r: r.fulfill(content_type="text/html", body=html))
        for day in _DAYS:
            page.route(f"http://rs.test/flow-{day}.json", lambda route, request, d=day: route.fulfill(content_type="application/json", body=json.dumps(
                [{"edge_id": str(i + 1), "flow": v} for i, v in enumerate(_ROWS[d])])))
        page.goto(_URL)
        page.wait_for_function("window.map && window.map.loaded && window.map.loaded()", timeout=60_000)
        legend = """() => { rs.tools.open('legend'); const t = document.querySelector('.rs-cb-lg').textContent.replace(/\\\\s+/g, ' ').trim(); rs.tools.close('legend'); return t; }"""
        page.wait_for_function("document.querySelector('#day') && rs.legend", timeout=30_000)
        page.wait_for_timeout(800)
        legends.append(page.evaluate(legend))
        page.evaluate("const s = document.getElementById('day'); s.value = '2026-10-28'; s.dispatchEvent(new Event('change', {bubbles: true}))")
        page.wait_for_timeout(800)
        legends.append(page.evaluate(legend))
        sections = page.evaluate("rs.sections.list()")
        browser.close()
    assert not errors
    assert "Flow, 2026-10-27" in legends[0] and "50" in legends[0] and "900" in legends[0]
    assert "Flow, 2026-10-28" in legends[1] and "20" in legends[1] and "950" in legends[1]
    assert sections == ["day"]                                     # the panel starts empty: the page's picker is its one section
    assert "day" in sections


def test_the_picker_select_is_the_themed_list_and_ids_must_be_text(tmp_path):
    """A select that a page adds to the panel gets the dashboard's own list, not the system's; a 64-bit edge id matches only as text."""
    import geopandas as gpd
    edges = _edges()
    edges["edge_id"] = [2 ** 60 + i for i in range(6)]
    picker = "<select id='day'><option>a</option><option>b</option></select>"
    html = rs.render_dashboard(edges, basemap="blank", live_data=True, dashboard={"panel": {"sections": [{"id": "day", "label": "Day", "html": picker}]}}).html
    assert isinstance(edges, gpd.GeoDataFrame)
    rows_text = json.dumps([{"edge_id": str(2 ** 60 + i), "flow": 10 * (i + 1)} for i in range(6)])
    rows_number = json.dumps([{"edge_id": 2 ** 60 + i, "flow": 10 * (i + 1)} for i in range(6)])
    with pw.sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.route(_URL, lambda route, request: route.fulfill(content_type="text/html", body=html))
        page.goto(_URL)
        page.wait_for_function("window.map && window.map.loaded && window.map.loaded()", timeout=60_000)
        page.wait_for_function("window.rsReady === true", timeout=30_000)
        themed = page.evaluate("!!document.querySelector('#day').closest('.rs-sel') || !!document.querySelector('[data-rs-section=day] .rs-sel-btn')")
        text = page.evaluate("rows => rs.setData(JSON.parse(rows), {colorBy: 'flow'}).then(r => r.matched)", rows_text)
        number = page.evaluate("rows => rs.setData(JSON.parse(rows), {colorBy: 'flow'}).then(r => r.matched)", rows_number)
        browser.close()
    assert themed and text == 6 and number < 6


def test_a_number_goes_in_one_of_n_sets_by_natural_breaks_and_the_legend_counts_the_members(tmp_path):
    rows = [{"edge_id": str(i + 1), "flow": v} for i, v in enumerate([100, 120, 130, 400, 420, 5000])]
    html, errors = rs.render_dashboard(_edges(), basemap="blank", live_data=True).html, []
    with pw.sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.route(_URL, lambda r: r.fulfill(content_type="text/html", body=html))
        page.goto(_URL)
        page.wait_for_function("window.map && window.map.loaded && window.map.loaded() && !!(window.rs && rs.setData)", timeout=60_000)
        legend = """async (o) => { await rs.setData(ROWS, Object.assign({colorBy: "flow"}, o)); rs.tools.open('legend');
          const t = [...document.querySelectorAll('.rs-cb-lg .lg-row')].map(r => (r.querySelector('.lg-t') || r).textContent + (r.querySelector('.lg-n') ? ' (' + r.querySelector('.lg-n').textContent + ')' : '')).join(' | ') + ' | ' + document.querySelector('.rs-cb-lg').textContent;
          rs.tools.close('legend'); return t; }""".replace("ROWS", json.dumps(rows))
        three = page.evaluate(legend, {"classes": 3})
        assert "100 – 130 (3)" in three and "400 – 420 (2)" in three and "5,000 (1)" in three
        fixed = page.evaluate(legend, {"breaks": [200]})
        assert "100 – 130 (3)" in fixed and "400 – 5,000 (3)" in fixed and "5,000 (1)" not in fixed
        assert " (" not in page.evaluate(legend, {"classes": 0}).split(" | ")[0] and errors == []
        assert page.evaluate("rs.naturalBreaks([1, 2, 3, 100, 110, 120], 2)") == [100] and page.evaluate("rs.naturalBreaks([5, 5, 5], 4)") == []
        browser.close()


def test_the_page_gives_the_legend_box_its_own_colour_modes():
    html, errors = rs.render_dashboard(_edges(), basemap="blank", live_data=True).html, []
    with pw.sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.route(_URL, lambda r: r.fulfill(content_type="text/html", body=html))
        page.goto(_URL)
        page.wait_for_function("window.map && window.map.loaded && window.map.loaded() && !!(window.rs && rs.colorModes)", timeout=60_000)
        got = page.evaluate("""() => { window.picked = []; document.addEventListener("rs:colormode", e => picked.push("event:" + e.detail.name));
            rs.colorModes.set(["Traffic", "Counted?", "How sure?"], {onChange: (n, i) => picked.push(n + "@" + i)});
            rs.tools.open("legend"); const box = document.querySelector("#rs-color-box"), opts = [...box.querySelectorAll(".rs-cb-opt")].map(b => b.textContent);
            box.querySelectorAll(".rs-cb-opt")[1].click();
            const on = [...document.querySelectorAll("#rs-color-box .rs-cb-opt.on")].map(b => b.textContent);
            rs.colorModes.select("How sure?"); let bad = null; try { rs.colorModes.select("x"); } catch (e) { bad = String(e.message); }
            const out = {opts, on, picked, active: rs.colorModes.active, bad, title: rs.tools.list().find(t => t.id === "legend").title};
            rs.colorModes.clear(); out.after = rs.colorModes.active; return out; }""")
        browser.close()
    assert not errors, errors
    assert got["opts"] == ["Traffic", "Counted?", "How sure?"] and got["on"] == ["Counted?"]
    assert got["picked"] == ["event:Counted?", "Counted?@1", "event:How sure?", "How sure?@2"] and got["active"] == "How sure?" and got["after"] is None
    assert "no mode" in got["bad"] and got["title"] == "Colour by and legend"


def test_fields_chooses_the_columns_that_the_popup_shows_from_the_rows():
    html, errors, texts = rs.render_dashboard(_edges(), basemap="blank", live_data=True, road_popup=["name"]).html, [], []
    rows = [{"edge_id": str(i + 1), "flow": 100 * (i + 1), "hidden": "x"} for i in range(6)]
    with pw.sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        for options in ({}, {"fields": ["flow"]}):
            page = browser.new_page(viewport={"width": 1280, "height": 800})        # a page for each call: the popup of the first would stay in the second
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.route(_URL, lambda r: r.fulfill(content_type="text/html", body=html))
            page.goto(_URL)
            page.wait_for_function("window.map && window.map.loaded && window.map.loaded() && !!(window.rs && rs.setData)", timeout=60_000)
            texts.append(page.evaluate("""async (o) => { await rs.setData(ROWS, Object.assign({colorBy: "flow"}, o)); rs.select(1);
              await new Promise(r => setTimeout(r, 500)); return (document.querySelector('.maplibregl-popup-content') || {}).innerText; }""".replace("ROWS", json.dumps(rows)), options))
            page.close()
        browser.close()
    assert not errors, errors
    every, only = texts
    assert "flow: 100" in every and "hidden: x" in every
    assert "flow: 100" in only and "hidden: x" not in only


def test_page_colour_modes_take_the_road_classes_out_of_the_legend_box():
    """A page with `rs.colorModes` paints the roads itself, so the legend box shows the page's rows and not the road classes of the style."""
    html, errors = rs.render_dashboard(_edges(), basemap="blank", live_data=True).html, []
    with pw.sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.route(_URL, lambda r: r.fulfill(content_type="text/html", body=html))
        page.goto(_URL)
        page.wait_for_function("window.map && window.map.loaded && window.map.loaded() && !!(window.rs && rs.colorModes)", timeout=60_000)
        rows = "() => { rs.tools.open('legend'); const t = [...document.querySelectorAll('.rs-cb-lg:not(.rs-cb-layers) .lg-row')].map(r => r.textContent.trim()); rs.tools.close('legend'); return t; }"
        classes = page.evaluate(rows)                              # no page colour modes: the class list, as before
        page.evaluate("rs.colorModes.set(['Traffic', 'Counted']); rs.legend.add({id: 'counted', color: '#f00', label: 'Counted street'})")
        modes = page.evaluate(rows)
        page.evaluate("rs.colorModes.clear()")
        cleared = page.evaluate(rows)
        browser.close()
    assert not errors, errors
    assert classes and "Counted street" not in classes
    assert modes == ["Counted street"]
    assert cleared == classes + ["Counted street"]


def test_page_colour_modes_also_take_the_legend_of_a_style_colour_option_out():
    """The page's modes take the place of the style's colour options in the box, so the legend of the style's active option is not the map's."""
    html, errors = rs.render_dashboard(_edges(), basemap="blank", color_options={"Road class": {}}).html, []
    with pw.sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-gl=swiftshader", "--enable-unsafe-swiftshader"])
        page = browser.new_page(viewport={"width": 1280, "height": 800})
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.route(_URL, lambda r: r.fulfill(content_type="text/html", body=html))
        page.goto(_URL)
        page.wait_for_function("window.map && window.map.loaded && window.map.loaded() && !!(window.rs && rs.colorModes)", timeout=60_000)
        rows = "() => { rs.tools.open('legend'); const t = [...document.querySelectorAll('.rs-cb-lg:not(.rs-cb-layers) .lg-row')].map(r => r.textContent.trim()); rs.tools.close('legend'); return t; }"
        style = page.evaluate(rows)                                # the legend of the style's option "Road class"
        page.evaluate("rs.colorModes.set(['Flow']); rs.legend.add({id: 'f', color: '#f00', label: 'High flow'})")
        modes = page.evaluate(rows)
        browser.close()
    assert not errors, errors
    assert style and "High flow" not in style
    assert modes == ["High flow"]
