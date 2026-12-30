Put platform ffmpeg/ffprobe builds here for desktop bundles, named with the Rust target triple
(Tauri sidecar convention), e.g. `ffmpeg-x86_64-pc-windows-msvc.exe`, `ffprobe-aarch64-apple-darwin`,
`ffmpeg-x86_64-unknown-linux-gnu`. Then build with
`--config src-tauri/tauri.ffmpeg-sidecar.conf.json`. Use an LGPL build (no `--enable-gpl`/nonfree)
unless the licence review in reports/THIRD_PARTY says otherwise. Binaries are not committed.
