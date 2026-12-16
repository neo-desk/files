//! Project tasks for Files: `cargo xtask install`, `install --from stable`,
//! `uninstall`, `icons`, `package` and `manifest`. See `neo_xtask`.

use std::process::ExitCode;

use neo_theme::{Color, icons};
use neo_xtask::{AppInfo, Project};

const APPS: &[AppInfo] = &[
    AppInfo { bin: "neo-files", id: "org.neo.Files", name: "Files", former: "Neo Files", glyph: icons::FOLDER, top: Color::hex(0x6E88EC), bottom: Color::hex(0x3F5BC4), ink: Color::WHITE, background: false },
];

fn main() -> ExitCode {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lives in the workspace").to_path_buf();
    neo_xtask::main(Project { root, apps: APPS, repository: env!("CARGO_PKG_REPOSITORY") })
}
