# Files

Browse folders with places, breadcrumbs, back and forward, search, sortable columns and hidden files. Three views: list, compact list, and a grid with picture thumbnails. Each file and folder shows the system's own icon, as Explorer, Finder and the Linux file managers do: a program's or app's own, and the icon for each kind of file from Windows, macOS or the icon theme, read in the background and kept, so a folder of one kind costs one look-up. In the grid, documents such as PDFs show the system's picture of their first page, and names wrap onto two lines. A setting hides file extensions, as Explorer and Finder do; they are hidden by default on Windows and macOS. Double-click or Enter opens with the default app. New folder, rename and Move to Trash (freedesktop.org Trash on Linux), also from a right-click menu. Cut, copy and paste work between folders and with other apps' files. Shift and Command/Ctrl clicks select several entries. Drag entries onto a folder to move them, drop files from other apps to copy them in, and on macOS drag entries out to other apps. Pictures open in Photos and videos in Videos. Folders show how much they hold, added up in the background, and sort by it. The right-click menu also opens a file or folder in NeoCode, shows what is using a folder's space in NeoDisk, copies its path, duplicates it, compresses what is selected (ZIP, 7z, or tar with gzip, xz or Zstandard), extracts an archive, and shows its Properties: kind, exact size and room on disk, what a folder contains, a picture's dimensions, when it was created, changed and last opened, and who owns it and may do what. Folders can be bookmarked in the sidebar from their right-click menu or by dropping them on the Bookmarks heading. In the grid, videos show a frame of themselves as pictures show a small copy: made by the system's own thumbnailer on macOS for the kinds it reads and by `ffmpeg` for the rest, and kept so each is made once. Each folder is shown the way it was last set, list, compact or grid, and a folder with no view of its own follows the one it is in; that is kept between runs.

Part of [Neo](https://github.com/neo-desk/toolkit), whose toolkit and shared parts it takes at the revision named in `Cargo.toml`.

```sh
cargo run                         # run it from here
cargo xtask install               # build it and add it to this computer's app launcher, following stable
cargo xtask install --from stable # or install the newest release (or --from nightly)
cargo xtask uninstall
cargo test
```

## Releases and updates

A tag `vX.Y.Z` matching the version in `Cargo.toml` releases that version on the **stable** channel; `main` is released every night it changes on the **nightly** channel, as the pre-release tagged `nightly` (`.github/workflows/release.yml`). An installed Files looks at its channel when it starts, and installs anything newer to run from the next time it opens; while it runs, a notification says when something new is out. Its settings (⌘, or Ctrl+,) choose the channel, or Settings ▸ Updates does for every Neo app.
