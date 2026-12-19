//! The GPUI user interface.

mod agent_panel;
mod customizer;
mod git_panel;
mod openscad_setup;
mod path_prompt;
mod picker;
mod preview;
mod report;
mod settings_panel;
mod snapshot_viewer;
mod updates;
mod workspace;

use std::path::PathBuf;

use gpui_kit::component::highlighter::{LanguageConfig, LanguageRegistry};
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::{GlobalState, Theme, ThemeMode, TitleBar};
use gpui_kit::*;

pub use workspace::Workspace;

actions!(
    osc,
    [
        Quit,
        OpenFolder,
        CommandPalette,
        OpenSettings,
        FindFile,
        RecentProjects,
        NewFile,
        Save,
        CloseTab,
        NextTab,
        PrevTab,
        Reload,
        PreviewDesign,
        RenderDesign,
        ExportStl,
        ExportAs,
        Checkpoint,
        NewThread,
        StopAgent,
        ToggleProjectPanel,
        ToggleConsole,
        ToggleAgentPanel,
        FocusGit,
        ToggleTheme,
        ViewTop,
        ViewBottom,
        ViewLeft,
        ViewRight,
        ViewFront,
        ViewBack,
        ViewDiagonal,
        ResetView,
        ReportBug,
        RequestFeature,
        OpenIssues,
        ShowCrashReports,
        CheckForUpdates,
        DownloadOpenScad,
        LocateOpenScad,
        AutoOpenScad,
    ]
);

/// Set one of the agent's settings (mode, model, effort…) from the agent
/// panel's pickers.
#[derive(Clone, PartialEq, Action)]
#[action(namespace = osc, no_json)]
pub struct SetAgentOption {
    pub option: String,
    pub value: String,
}

/// Open one of the recent projects (index into the recent list).
#[derive(Clone, PartialEq, Action)]
#[action(namespace = osc, no_json)]
pub struct OpenRecent {
    pub ix: usize,
}

pub fn run(path: Option<PathBuf>) -> anyhow::Result<()> {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            register_openscad_language();
            bind_keys(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            report::register(cx);
            updates::register(cx);
            updates::start_polling(cx);
            cx.on_action(|_: &ToggleTheme, cx| {
                let mode = if cx.theme_is_dark() {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                };
                Theme::change(mode, None, cx);
            });
            cx.set_menus(menus());
            GlobalState::global_mut(cx)
                .set_app_menus(menus().into_iter().map(|m| m.owned()).collect());

            let bounds = Bounds::centered(None, size(px(1480.), px(920.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(900.), px(560.))),
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("opensupercad".into()),
                ..TitleBar::window_options()
            };
            let path = path.clone();
            let opened = gpui_kit::open_window(options, cx, move |window, cx| {
                let menu_bar = AppMenuBar::new(cx);
                cx.new(|cx| Workspace::new(path, menu_bar, window, cx))
            });
            // Windows open asynchronously; without one there's nothing to show.
            cx.spawn(async move |cx| {
                if let Err(e) = opened.await {
                    eprintln!("OpenSuperCAD could not open its window: {e:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
    Ok(())
}

trait ThemeIsDark {
    fn theme_is_dark(&self) -> bool;
}

impl ThemeIsDark for App {
    fn theme_is_dark(&self) -> bool {
        use gpui_kit::component::ActiveTheme;
        self.theme().is_dark()
    }
}

/// Register the OpenSCAD grammar (maintained by the OpenSCAD project) with
/// the editor's highlighter.
fn register_openscad_language() {
    // The grammar converts into gpui-component's own tree-sitter `Language`,
    // so the tree-sitter version always follows gpui-kit.
    LanguageRegistry::singleton().register(
        "openscad",
        &LanguageConfig::new(
            "openscad",
            tree_sitter_openscad::LANGUAGE.into(),
            vec![],
            tree_sitter_openscad::HIGHLIGHTS_QUERY,
            "",
            "",
        ),
    );
}

/// A shortcut with the platform's main modifier: Cmd on macOS, Ctrl
/// elsewhere. GPUI only resolves its own `secondary-` alias when bindings are
/// loaded with the host OS, so `KeyBinding::new` needs the key spelled out.
#[cfg(target_os = "macos")]
macro_rules! secondary {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! secondary {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}

fn bind_keys(cx: &mut App) {
    cx.bind_keys(key_bindings());
}

/// Every shortcut. `KeyBinding::new` panics on a keystroke GPUI can't
/// parse, so building the list is tested on its own.
fn key_bindings() -> Vec<KeyBinding> {
    let ws = Some("Workspace");
    vec![
        KeyBinding::new(secondary!("q"), Quit, None),
        KeyBinding::new(secondary!("o"), OpenFolder, ws),
        KeyBinding::new(secondary!("shift-p"), CommandPalette, ws),
        KeyBinding::new(secondary!(","), OpenSettings, ws),
        KeyBinding::new(secondary!("p"), FindFile, ws),
        KeyBinding::new(secondary!("alt-o"), RecentProjects, ws),
        KeyBinding::new(secondary!("n"), NewFile, ws),
        KeyBinding::new(secondary!("s"), Save, ws),
        KeyBinding::new(secondary!("w"), CloseTab, ws),
        KeyBinding::new("ctrl-tab", NextTab, ws),
        KeyBinding::new("ctrl-shift-tab", PrevTab, ws),
        KeyBinding::new(secondary!("r"), Reload, ws),
        KeyBinding::new("f5", PreviewDesign, ws),
        KeyBinding::new("f6", RenderDesign, ws),
        KeyBinding::new("f7", ExportStl, ws),
        KeyBinding::new(secondary!("shift-e"), ExportAs, ws),
        KeyBinding::new(secondary!("alt-s"), Checkpoint, ws),
        KeyBinding::new(secondary!("shift-n"), NewThread, ws),
        KeyBinding::new("escape", StopAgent, Some("AgentPanel")),
        KeyBinding::new(secondary!("b"), ToggleProjectPanel, ws),
        KeyBinding::new(secondary!("j"), ToggleConsole, ws),
        KeyBinding::new(secondary!("?"), ToggleAgentPanel, ws),
        KeyBinding::new(secondary!("shift-/"), ToggleAgentPanel, ws),
        KeyBinding::new(secondary!("shift-g"), FocusGit, ws),
        KeyBinding::new(secondary!("4"), ViewTop, ws),
        KeyBinding::new(secondary!("5"), ViewBottom, ws),
        KeyBinding::new(secondary!("6"), ViewLeft, ws),
        KeyBinding::new(secondary!("7"), ViewRight, ws),
        KeyBinding::new(secondary!("8"), ViewFront, ws),
        KeyBinding::new(secondary!("9"), ViewBack, ws),
        KeyBinding::new(secondary!("0"), ViewDiagonal, ws),
        KeyBinding::new(secondary!("shift-0"), ResetView, ws),
    ]
}

fn menus() -> Vec<Menu> {
    vec![
        Menu::new("OpenSuperCAD").items([
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::action("Toggle Light/Dark Theme", ToggleTheme),
            MenuItem::separator(),
            MenuItem::action("Quit", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::action("Recent Projects…", RecentProjects),
            MenuItem::action("Find File…", FindFile),
            MenuItem::action("New File…", NewFile),
            MenuItem::separator(),
            MenuItem::action("Save", Save),
            MenuItem::action("Close Tab", CloseTab),
            MenuItem::action("Reload from Disk", Reload),
            MenuItem::separator(),
            MenuItem::action("Export as STL", ExportStl),
            MenuItem::action("Export…", ExportAs),
            MenuItem::separator(),
            MenuItem::action("Settings…", OpenSettings),
        ]),
        Menu::new("Design").items([
            MenuItem::action("Preview (OpenSCAD)", PreviewDesign),
            MenuItem::action("Render", RenderDesign),
            MenuItem::separator(),
            MenuItem::action("Take Checkpoint", Checkpoint),
        ]),
        Menu::new("View").items([
            MenuItem::action("Command Palette…", CommandPalette),
            MenuItem::separator(),
            MenuItem::action("Top", ViewTop),
            MenuItem::action("Bottom", ViewBottom),
            MenuItem::action("Left", ViewLeft),
            MenuItem::action("Right", ViewRight),
            MenuItem::action("Front", ViewFront),
            MenuItem::action("Back", ViewBack),
            MenuItem::action("Diagonal", ViewDiagonal),
            MenuItem::action("Reset View", ResetView),
            MenuItem::separator(),
            MenuItem::action("Toggle Project Panel", ToggleProjectPanel),
            MenuItem::action("Toggle Console", ToggleConsole),
            MenuItem::action("Toggle Agent Panel", ToggleAgentPanel),
        ]),
        Menu::new("Agent").items([
            MenuItem::action("New Thread", NewThread),
            MenuItem::action("Stop", StopAgent),
        ]),
        Menu::new("Help").items([
            MenuItem::action("Report a Bug…", ReportBug),
            MenuItem::action("Request a Feature…", RequestFeature),
            MenuItem::action("Open Issues Page", OpenIssues),
            MenuItem::separator(),
            MenuItem::action("Check for Updates…", CheckForUpdates),
            MenuItem::action("Download OpenSCAD…", DownloadOpenScad),
            MenuItem::action("Locate OpenSCAD…", LocateOpenScad),
            MenuItem::action("Show Crash Reports", ShowCrashReports),
        ]),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_shortcut_parses() {
        // Panics (like the app did at start) on a keystroke GPUI rejects.
        assert!(super::key_bindings().len() > 20);
    }
}
