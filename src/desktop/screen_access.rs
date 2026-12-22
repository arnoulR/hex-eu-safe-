//! Screen & System Audio Recording as this running Hex can use it, for the
//! permission rows and guide. Meetings need it for remote audio.
//!
//! `CGPreflightScreenCaptureAccess` keeps its first answer for the life of
//! the process, so a grant made while Hex runs shows after a restart.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ScreenAccess {
    #[default]
    Off,
    Allowed,
}

/// Whether this process may record the screen and system audio.
pub(crate) fn screen_access() -> ScreenAccess {
    if crate::meeting::screen_recording_permitted() {
        ScreenAccess::Allowed
    } else {
        ScreenAccess::Off
    }
}
