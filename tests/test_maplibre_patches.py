"""roadstyle's copy of MapLibre keeps its 3 patches (docs/rust/maplibre-patches.md): a MapLibre update must not drop them unseen."""
from pathlib import Path

VENDOR = Path(__file__).resolve().parents[1] / "rust/roadstyle-assets/files/vendor/maplibre-gl.js"


def test_the_maplibre_copy_has_its_patches():
    js = VENDOR.read_text(encoding="utf-8")
    for n in (1, 2, 3):
        assert js.count(f"roadstyle patch {n} of 3") == 1, f"patch {n} of docs/rust/maplibre-patches.md is missing"
    # the flag is set only while a tile gets all the states, and always cleared
    assert "globalThis.__rsFullState=1;try{e.setFeatureState(this.state,t);}finally{globalThis.__rsFullState=0;}" in js
