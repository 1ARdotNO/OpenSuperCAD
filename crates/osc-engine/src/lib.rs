//! The geometry backend of OpenSuperCAD.
//!
//! OpenSuperCAD drives the upstream `openscad` binary for evaluation and
//! export, so every language feature and option OpenSCAD supports keeps
//! working. On top of that this crate provides:
//!
//! * [`Camera`] presets matching OpenSCAD's view menu, used to take
//!   snapshots from several angles (the agent's "eyes"),
//! * structured [`Diagnostic`]s parsed from OpenSCAD's console output,
//! * an STL [`mesh`] loader and a small software [`raster`]iser, so the UI can
//!   orbit a rendered model interactively without re-invoking OpenSCAD.

pub mod bbox;
mod camera;
mod diagnostics;
mod engine;
pub mod managed;
pub mod mesh;
pub mod raster;

pub use bbox::BoundingBox;
pub use camera::{Camera, View};
pub use diagnostics::{Diagnostic, Severity, parse_console};
pub use engine::{
    CancelToken, Engine, EngineError, ExportFormat, Interrupt, ProgressFn, RenderMode,
    RenderOutput, Request, RunControl,
};

/// Start `cmd` without a console window on Windows. OpenSuperCAD is a GUI
/// program there, so every console tool it starts (npx and the agent behind
/// it, OpenSCAD, git, curl) would otherwise get a window of its own that
/// flashes up on each call (#172). Grandchildren inherit the hidden console.
pub(crate) fn no_console_window(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}
