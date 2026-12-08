//! The desktop entry point. The game lives in the library (src/lib.rs) so the
//! same code can be built as an Android cdylib.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> anyhow::Result<()> {
    fablegame::run()
}
