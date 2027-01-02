# Ubuntu acceptance

Save [accept-ubuntu.sh](accept-ubuntu.sh) from this branch and close all Trip
Viewer windows. Run `bash ~/Downloads/accept-ubuntu.sh`. The launcher fetches
the two pinned commits from the fork. To select a
different existing test archive, pass its absolute path as the first argument.
The default is the established USB-HDD test archive.

The launcher requires Node/npm, Rust via rustup, and installed Flatpak GNOME SDK
and Platform 51 for the official upstream build script. It builds the two
pinned revisions in sequence with one Cargo target, reusing cached builds and
the existing playback lab. It uses a private metadata copy and profile per
candidate, with the original archive visible read-only. The launcher stops if
the archive or isolation checks fail. No production installer or new runtime
is installed, and no existing timelapses need to be generated. The sandbox
uses Flatpak build mode as in the F12 lab. This acceptance is about map
behavior rather than desktop portal behavior.

## F07

- Open the established four-segment trip. Before playing, zoom the map
  manually. Start Original and confirm the chosen zoom remains.
- Watch the marker approach an edge. Confirm the map shifts before the
  marker leaves the viewport. Drag and zoom during playback, including rapid
  alternating gestures, and check that following yields until the gesture ends.
- Try a narrower map, resize, a natural GPS gap, a route click across a
  segment boundary, and switches to the existing 8× and 16× renders.
  Check marker alignment and seek behavior. Close the app to test F07a.

## F07a

- Confirm Medium and Never on the first launch. Pan or zoom during playback.
  Check that the viewpoint holds while the marker and playback still update.
  Resume with the lower-left button and confirm the current zoom is kept.
- Try all three margins. Use a sufficiently large viewport for a clear
  comparison since the inset is capped on small maps.
- Test 10, 20 and 30 seconds with a fresh gesture for each. Start another
  gesture mid-countdown and verify it delays resume. Verify that a trip
  change cancels pending resume and that recenter during stale GPS waits
  for a valid fix. Check that the route click still seeks.
- To check persistence, close and reopen using the same F07a private session
  start script printed by the launcher or saved under the candidate's output
  directory. Check both choices and confirm the new trip starts following.

Record the branch/commit, the steps observed, and any issues. The launcher
keeps local application logs alongside the candidate. Keep recordings, GPS
coordinates and unreviewed logs private.
