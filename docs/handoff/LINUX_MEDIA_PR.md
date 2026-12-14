# Linux media startup PR handoff

**Submitted by the owner and verified:** [upstream PR23](https://github.com/chrisl8/trip-viewer/pull/23),
open and not merged. Target/source,3files/+122/-0, complete body and original
Git authorship match this handoff. Do not use the historical creation link below
to open a duplicate.

The owner authorized the separate Linux PR. Source is
`287b915ad8b8d9075977cac56046000ef5cc3f41`, branch `contrib/linux-media-env`,
base `chrisl8/trip-viewer:main` at01e20d6a. Exactly3files/+122/-0:
`src-tauri/src/main.rs`, `src-tauri/src/lib.rs`,
`src-tauri/src/linux_media_env.rs`. No source changes were added to the existing
cherry-pick. Original Git author is @gubiq; Claude co-author credit is retained.

The automatic createPullRequest call was rejected with
`Resource not accessible by integration (createPullRequest)`. This is a GitHub
integration capability failure, not a maintainer decision or automatic approval
review rejection. At that attempt no upstream PR was opened; the owner subsequently submitted
PR23 as recorded above. Do not retry with another
identity/token or insert release/tooling files into the contribution.

[Open the fully prefilled upstream PR form](https://github.com/chrisl8/trip-viewer/compare/main...Marcus-P:contrib/linux-media-env?expand=1&quick_pull=1&title=Linux+AppImage%3A+use+host+libva+and+avoid+WebKit+DMABuf+video+sink&body=A+bundled+libva+can+fail+to+load+a+newer+host+VA+driver+and+force+software+decoding.+Apply+the+existing+Linux+startup+fix+before+WebKit%2FGStreamer+initialize%3A%0A%0A-+In+AppImages%2C+preload+available+host+libva+and+re-exec+once.+%60TRIPVIEWER_SYSTEM_LIBVA%3D0%60+opts+out.%0A-+Default+the+WebKit+DMABuf+sink+workaround%2C+respecting+an+existing+%60WEBKIT_GST_DMABUF_SINK_DISABLED%60+value.%0A%0AThis+is+the+Linux+slice+requested+in+%5BPR+%2321%5D%28https%3A%2F%2Fgithub.com%2Fchrisl8%2Ftrip-viewer%2Fpull%2F21%23issuecomment-7682980367%29%3A+%2A%2A3+files%2C+%2B122%2F-0%2A%2A%2C+based+on+upstream+main.+The+module+is+byte-identical+to+%5Bgubiq%27s+original+implementation%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Fcommit%2F8f83b2dbecc68754f4e953ecd25839c8be7b63ae%29.+Git+authorship+and+the+Claude+co-author+trailer+are+preserved%3B+Codex+assisted+extraction+and+validation.%0A%0AValidation%3A%0A-+Three+focused+native+unit+tests+pass+on+the+unchanged+contribution+SHA.%0A-+%5BUbuntu+AppImage+build+and+bundled+H.264%2FH.265%2FGL+checks+pass%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Factions%2Fruns%2F49350884616%29.%0A-+The+%5Bexact+downloaded+image%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Freleases%2Ftag%2Flinux-media-287b915-ubuntu%29+passes+three+native+startup+cases%3A+defaults%2C+preload+opt-out%2C+and+an+explicit+WebKit+value+with+preloading+enabled.+Host-libva+mappings%2C+existing+%60LD_PRELOAD%60+preservation+and+isolated+settings+are+verified.%0A-+%5BUpstream+freshness+passes%5D%28https%3A%2F%2Fgithub.com%2FMarcus-P%2Ftrip-viewer%2Factions%2Fruns%2F49351077103%29+for+%60origin%2Fcontrib%2Flinux-media-env%60+at+%60287b915%60.%0A%0AAcceptance+packaging+uses+a+separate+identity+and+test-only+GStreamer+bundling+outside+this+source+diff.+The+checks+cover+startup+and+software+codecs%2C+not+physical+GPU+performance+or+the+separately+reported+audio+echo.%0A)

If the form is not prefilled, use the complete Markdown below. Confirm base
`chrisl8/trip-viewer:main`, compare `Marcus-P:contrib/linux-media-env`, title
**Linux AppImage: use host libva and avoid WebKit DMABuf video sink**, exactly3files and122additions/0deletions. Review the rendered
body, then choose **Create pull request**. Do not merge or modify PR21.

```markdown
A bundled libva can fail to load a newer host VA driver and force software decoding. Apply the existing Linux startup fix before WebKit/GStreamer initialize:

- In AppImages, preload available host libva and re-exec once. `TRIPVIEWER_SYSTEM_LIBVA=0` opts out.
- Default the WebKit DMABuf sink workaround, respecting an existing `WEBKIT_GST_DMABUF_SINK_DISABLED` value.

This is the Linux slice requested in [PR #21](https://github.com/chrisl8/trip-viewer/pull/21#issuecomment-7682980367): **3 files, +122/-0**, based on upstream main. The module is byte-identical to [gubiq's original implementation](https://github.com/Marcus-P/trip-viewer/commit/8f83b2dbecc68754f4e953ecd25839c8be7b63ae). Git authorship and the Claude co-author trailer are preserved; Codex assisted extraction and validation.

Validation:
- Three focused native unit tests pass on the unchanged contribution SHA.
- [Ubuntu AppImage build and bundled H.264/H.265/GL checks pass](https://github.com/Marcus-P/trip-viewer/actions/runs/49350884616).
- The [exact downloaded image](https://github.com/Marcus-P/trip-viewer/releases/tag/linux-media-287b915-ubuntu) passes three native startup cases: defaults, preload opt-out, and an explicit WebKit value with preloading enabled. Host-libva mappings, existing `LD_PRELOAD` preservation and isolated settings are verified.
- [Upstream freshness passes](https://github.com/Marcus-P/trip-viewer/actions/runs/49351077103) for `origin/contrib/linux-media-env` at `287b915`.

Acceptance packaging uses a separate identity and test-only GStreamer bundling outside this source diff. The checks cover startup and software codecs, not physical GPU performance or the separately reported audio echo.
```

## Verified package

- [Durable Ubuntu24.04 x86_64 download](https://github.com/Marcus-P/trip-viewer/releases/tag/linux-media-287b915-ubuntu)
- Source/tag287b915; version0.3.4-rc.49350884616; carrier7216287.
- Tar168535728bytes; SHA256
  `05764ea1d8b0cd279c2e4b81b0624553e28c9e964cc54c275248d5c0ad7c82f8`.
- Anonymous tar URL returns200; public/local checksums match. Latest remains
  v0.14.1; disabled updater endpoints and separate test identity.
- Exact AppImage executed under Xvfb on Ubuntu24.04 in3native cases. Default
  re-exec marker, actual host-libva mappings, existing preload preservation,
  explicit opt-out/sink value and isolated data directories passed. Original
  recordings/archives were not opened.756extracted files passed configured
  private-address checks. No physical GPU performance certification.
- This main-based package has no VIOFO camera branch; it is not a replacement
  for the accepted camera test. GStreamer/test packaging is outside the PR diff.
