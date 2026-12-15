# Panoramax arrows from the photo sequence

Status: **implemented** 2026-12-14 (unreleased).

## Problem

The Panoramax photo of a road can show no arrows. The map draws the line of the sequence, so
Panoramax knows that the photos are connected. The viewer does not use this.

Example: edge `8588156353802226567` (Centralbron, a bridge in Norrmalm). Panoramax has photos
there, but the viewer draws no arrow.

## Data

Measured 2026-12-14 with the public Panoramax API (`api.panoramax.xyz`) on that edge.

| Fact | Value |
|---|---|
| Photos in one look-up | 6 to 7 |
| Time between photos | 2 s (one car) |
| Distance between neighbour photos | 28.1 to 34.4 m (10 gaps: 30.6, 29.0, 28.1, 29.2, 30.4, 28.9, 32.3, 32.7, 34.4, 32.9) |
| Arrow limit now | 20 m (`_spAround`, `d > 20` is skipped) |
| Arrow buttons on the page | 0 |
| `prev` and `next` links on a photo | present (`links` with `rel` `prev` and `next`) |
| Uses of `links` in the viewer code | 0 |

The map line comes from Panoramax's own map tiles (`/api/map/{z}/{x}/{y}.mvt`). It is not made
by the viewer code.

### Where the code decides this

- `svproviders.js`, `_spPanPhoto`: reads a photo from the search answer. It keeps the sequence
  id (`seq`) but not the `prev` and `next` links.
- `svproviders.js`, `_spAround(r)`: for four steps (forward, left, back, right) it picks the best
  photo from the loaded list. A candidate must be at most 20 m away, within 45 degrees of the
  step, and look about the same way (within 30 degrees).
- `streetview.js`, `drawNav` and `aimNav`: draw one arrow for each photo that `_spAround` gives.
  An arrow points to the true bearing from the photo to the neighbour, so the direction is
  correct for any camera.

The 20 m limit is the value of Mapillary's viewer. It fits a camera that takes a photo every 4 to
10 m. A car that takes one photo every 2 seconds at 50 to 60 km/h is 28 to 34 m from the next
photo, so no photo passes.

## Approach

Use the sequence links for the forward and back arrows. Keep the distance rule for the left and
right arrows.

1. **Keep the links.** `_spPanPhoto` adds `prev` and `next` to a photo. Each is the last part of
   the `href` of the link with that `rel`, or `null`.
2. **Add the sequence neighbours to the arrows.** After the four steps, `_spAround(r)` adds the
   photos `r.prev` and `r.next` when they are in the loaded list (`_spPan.photos`).
   - A sequence neighbour needs no check of direction or of the way it looks. The sequence says
     that the photos are connected.
   - A sequence neighbour has no distance limit. The link is exact, and the arrow title tells
     the distance (`The photo N m away`). A limit would be a guess, and a wrong guess hides the
     arrow again on a fast road.
   - If the distance rule already gave the same photo, the arrow stays one arrow (the existing
     test on the photo id).
   - The arrow keeps the true bearing and the title `The photo N m away`.
3. **Load a missing neighbour.** A neighbour 30 m or more away can be outside the box that the
   viewer loaded. `_spLoadAround(r)` loads the neighbour with one request,
   `/api/collections/<seq>/items/<id>` (the same request form that `_spOpen` uses), and adds it
   to the list. It does this even when the early `_spCovered` return is taken. `drawNav` runs
   again when the load ends (this already happens for the box load).
4. **Walk the sequence.** A click on an arrow shows that photo and calls `buildNav` for it. The
   new photo has its own `prev` and `next`, so the user can move along the whole sequence.

No change is needed in `aimNav`: it draws any arrow from its bearing.

## Rejected

| Idea | Why not |
|---|---|
| Raise the 20 m limit (for example to 40 m) | More arrows to unrelated photos (the other carriageway, another sequence), which is what the limit and the score prevent. The value is still a guess: at 90 km/h and 2 s the gap is 50 m. The sequence link is exact. |
| A step button for Panoramax in the title bar (`rsStreetViewStep`) | A second control for the same job. Mapillary and Google have the arrows in the picture. |
| The Panoramax web viewer (its own arrows) | Another library from a CDN and another look. roadstyle draws its own arrows like Mapillary's on purpose. |
| Use the sequence for left and right | A sequence has no left or right. Those arrows stay with the distance rule. |

## Impact

- **Files:** `svproviders.js`, and `streetview.js` if the arrow call needs a change. The one true
  copy is in `rust/roadstyle-assets/files/static/dashboard/`. After the edit, run
  `python rust/roadstyle-assets/sync_old_paths.py`. It writes the old paths under
  `src/roadstyle/static/dashboard/`. The Python side reads the built extension, so rebuild it
  (`python rust/roadstyle-py/build.py`) before a page test.
- **Requests:** at most 2 extra requests for one photo (its `prev` and `next`), and only when the
  neighbour is not loaded. No key is needed.
- **Tests:** `tests/test_street_view_providers_browser.py` answers the service in the test (no
  network). Add three cases:
  1. Two neighbour photos 30 m apart with `prev` and `next` links: the arrows are two (forward
     and back).
  2. The same photos with no links: no arrow (the old result).
  3. A linked photo 120 m away: an arrow (no distance limit).
  The test that checks the four-step choice must still pass without change.
- **Docs:** one entry in `CHANGELOG.md` (`docs/whats-new.md` is written at the release). The
  comment above `_SP_STEPS` has the new rule. Run `scripts/check.sh` before the push.
- **Release and pages:** the change reaches a page only in a new roadstyle release and a rebuild
  of the page. The public demo (`khoshkhah.github.io/traffic-model-demo`) needs a rebuild after
  the release.
- **Data and models:** no change.

## Check by hand

After the change, open the demo on edge `8588156353802226567` with Panoramax. The photo must
show a forward arrow and a back arrow. A click on the forward arrow must show the next photo and
its own two arrows.

## Open decision

None. One risk is left: Panoramax can link two photos that are far apart (the camera stopped, or
the sequence has a break). The arrow then goes to a far photo, and its title shows the distance.
We did not see this case. If it appears, add a limit then.
