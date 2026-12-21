//! Local Knobs preview: the new settings layout, to tune live.
//! Compiled only for local `live-knobs` inspector builds, not shipping builds
//! or the regular fixture scenes.

use super::*;

/// `mac-settings-rows` as fixture data: no user settings or permissions are
/// read or written, and every runtime gate still runs.
pub(super) fn scene(ui: &mut Ui) {
    super::lab_fixtures::settings_window(ui);
}
