# F07: Map Following with Viewport Margin

## Summary

Keep the vehicle marker away from the viewport edge at the current zoom. The
inset on each axis is 20% of its size, bounded to 24–64 CSS pixels and capped
at a quarter of that axis on small maps.

Drag and zoom temporarily take priority over following. When the gesture
finishes, the next position update can bring the marker back into view.
A manual zoom before playback takes priority over the first-play zoom.
Immediate pans avoid competing map animations at higher playback rates.

This works with the existing position supplied by Original and timelapse
playback, including archived trips. GPS interpolation, route-click seeking and
playback are unchanged. This contribution can be reviewed and merged independently.

## Verification

- Frontend build and 212 frontend tests passed.
- Strict Clippy passed. Rust tests passed with 716 passing and 9 ignored.
- Real Leaflet gestures and the Ubuntu Flatpak acceptance are pending.
