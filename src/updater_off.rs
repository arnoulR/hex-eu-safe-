//! HexS builds without the `updater` Cargo feature: no worker, no manifest,
//! no release notes, and no request to the Anomaly release service. Every
//! install reports [`DesktopUpdateStatus::Unavailable`], so the window, tray,
//! and menu bar offer no update control. New versions are built and
//! distributed by hand. `cargo build --features updater` compiles the
//! upstream updater (`src/updater.rs`) instead.

#[path = "updater/presentation.rs"]
mod presentation;

use color_eyre::eyre::Result;

use crate::app_settings::UpdateChannel;
use crate::desktop::host::{DesktopAction, DesktopUpdateStatus, UpdateNotes};
#[cfg(target_os = "macos")]
pub(crate) use presentation::menu_title;
#[cfg_attr(target_os = "macos", allow(unused_imports))]
pub(crate) use presentation::{UpdateOffer, offer, offer_hold};

/// The updater that never runs: the same surface the hosts drive, with
/// every action a no-op.
#[derive(Clone, Debug, Default)]
pub struct Updater;

impl Updater {
    pub fn start() -> Self {
        Self
    }

    #[cfg(all(test, target_os = "linux"))]
    pub fn idle() -> Self {
        Self
    }

    pub fn stop(&self) {}

    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub fn blocked(&self) -> Option<&'static str> {
        None
    }

    pub fn notes(&self) -> Option<UpdateNotes> {
        None
    }

    pub fn status(&self) -> DesktopUpdateStatus {
        DesktopUpdateStatus::Unavailable
    }

    pub fn act(&self, _action: &DesktopAction) -> Result<()> {
        Ok(())
    }

    pub fn take_restart(&self) -> Option<Result<()>> {
        None
    }

    #[cfg(target_os = "macos")]
    pub fn menu_action(&self) -> DesktopAction {
        presentation::menu_action(&self.status())
    }

    #[cfg(target_os = "macos")]
    pub fn install_on_quit(&self) {}
}

/// Nothing was ever staged beside the bundle.
#[cfg(target_os = "macos")]
pub fn finish_on_launch() {}

/// The saved Update channel is ignored; this is what Settings would show.
#[allow(dead_code)]
pub fn build_channel() -> UpdateChannel {
    UpdateChannel::Stable
}

/// No administrator policy applies to an updater that does not exist.
#[cfg(target_os = "macos")]
pub fn managed_by_policy() -> bool {
    false
}

#[cfg(target_os = "macos")]
pub const MANAGED_LABEL: &str = "Updates Managed by Your Organization";

pub(crate) mod notes {
    /// No published notes link: the fork's builds have none upstream.
    pub fn release_notes_url(_running: &str) -> Option<String> {
        None
    }
}

/// HexS never adopts upstream 2.3.1 installs.
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod legacy {
    pub fn take_over() -> bool {
        false
    }

    #[cfg(target_os = "windows")]
    pub fn will_take_over() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_updater_is_off_and_offers_nothing() {
        let updater = Updater::start();
        assert_eq!(updater.status(), DesktopUpdateStatus::Unavailable);
        assert!(updater.notes().is_none());
        assert!(updater.take_restart().is_none());
        assert!(offer(&updater.status()).is_none());
        assert!(notes::release_notes_url("1.0.0").is_none());
    }
}
