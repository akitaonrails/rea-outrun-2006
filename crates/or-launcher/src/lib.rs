//! OutRun 2006 launcher: runs the user's own copy of OutRun 2006: Coast 2
//! Coast on modern Windows and under Proton/Wine. The host-testable logic
//! lives here; the settings window (`window`) draws on any host; the Windows program
//! (`main.rs`, `ui.rs`) gives it the system's dialogs, pad and downloads.

pub mod cli;
pub mod config;
pub mod directx;
pub mod edition;
pub mod form;
pub mod hdpack;
pub mod instance;
pub mod plan;
pub mod runtime;
pub mod soundtrack;
pub mod sources;
pub mod swarm;
pub mod tweaks;
pub mod wheel;
pub mod window;
