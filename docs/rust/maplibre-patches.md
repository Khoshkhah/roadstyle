# The patches in roadstyle's copy of MapLibre

roadstyle puts its own copy of MapLibre GL JS 5.24.0 in each page
(`rust/roadstyle-assets/files/vendor/maplibre-gl.js`). This copy has 3 small
patches. Each patch has the comment `roadstyle patch N of 3`.
`tests/test_maplibre_patches.py` fails if a patch is missing. After you update
MapLibre, apply the patches again or remove them, and update this page.

A page that loads MapLibre from a CDN (see [Use it in the browser](browser.md))
does not have the patches.

## Why

A coloured page gives each road its colour as a feature state (`rs_c`). On the
Vancouver model page, that is 138,696 states. When MapLibre shows a new tile,
it puts the states into that tile (`SourceFeatureState.initializeTileState`).
Unpatched, for each tile and each layer that reads a state, it does this:

1. It counts all the states of the source, only to see that there is one
   (`Object.keys`).
2. It walks through all the states of the source and finds each one in the
   tile (`ProgramConfiguration.updatePaintArrays`).

A tile has about 20,000 roads. So most of this work is for roads that are not
in the tile, and it runs on the main thread. The map froze while you zoomed.

## The patches

| Patch | Where | Change |
|---|---|---|
| 1 | `SourceFeatureState.initializeTileState` | Sets `globalThis.__rsFullState` while it gives a tile all the states. |
| 2 | `Tile.setFeatureState` | With the flag set, it does not count the states. |
| 3 | `ProgramConfiguration.updatePaintArrays` | With the flag set, it walks the tile's own feature ids and reads the state of each one. If no id has a state (for example, ids that are not numbers), it walks all the states, as before. |

Without the flag (a change of some states: hover, select, a new colour), the
code is the same as in MapLibre.

## The result

In Chrome, on the Vancouver model page, with the same 14 zoom steps:

| | Before the patches | With the patches |
|---|---|---|
| Main thread blocked | 6.6–6.9 s | 1.85 s |
| Worst frozen frame | 0.45–0.55 s | 0.2 s |

The map draws the same pixels: 0 different pixels at 3 zoomed views.
