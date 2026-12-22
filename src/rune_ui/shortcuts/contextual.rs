//! Fixed and contextual shortcuts: keys whose meaning depends on where they
//! are pressed, rather than on a saved shortcut binding.

use super::{Entry, Ui};

mod in_hex;
mod keys;
mod lists;
mod meetings;

pub(super) fn append(ui: &Ui, rows: &mut Vec<Entry>) {
    // Rows within each group keep this append order; `GROUPS` orders the
    // groups themselves.
    meetings::append(ui, rows);
    in_hex::append(ui, rows);
    lists::append(ui, rows);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mac() -> Ui {
        let mut ui = crate::rune_ui::mac_fixture();
        ui.settings.meetings.enabled = true;
        ui.settings.paste_last_hotkey =
            Some(crate::app_settings::HotkeyBinding::paste_last_default());
        ui
    }

    fn catalogue(ui: &Ui) -> Vec<Entry> {
        let mut rows = Vec::new();
        append(ui, &mut rows);
        rows
    }

    fn actions_in(rows: &[Entry], group: &str) -> Vec<&'static str> {
        rows.iter()
            .filter(|entry| entry.group == group)
            .map(|entry| entry.action)
            .collect()
    }

    fn entry<'a>(rows: &'a [Entry], action: &str) -> &'a Entry {
        rows.iter()
            .find(|entry| entry.action == action)
            .unwrap_or_else(|| {
                panic!(
                    "missing action {action:?} in {:?}",
                    rows.iter().map(|entry| entry.action).collect::<Vec<_>>()
                )
            })
    }

    #[test]
    fn every_contextual_row_has_a_unique_prefixed_id_and_copy() {
        let ui = mac();
        let rows = catalogue(&ui);
        assert!(!rows.is_empty());
        let mut ids = std::collections::HashSet::new();
        for entry in &rows {
            assert!(entry.id.starts_with("shortcuts-"), "{}", entry.id);
            assert!(ids.insert(entry.id), "duplicate id {}", entry.id);
            assert!(!entry.group.is_empty());
            assert!(!entry.action.is_empty());
        }
    }

    #[test]
    fn preview_groups_keep_their_actions_and_order() {
        let ui = mac();
        let rows = catalogue(&ui);
        assert_eq!(
            actions_in(&rows, "Meetings"),
            vec!["Save a meeting name or tag", "Cancel editing"]
        );
        assert_eq!(
            actions_in(&rows, "In Hex"),
            vec![
                "Find a setting",
                "Focus search",
                "Open a pane by position",
                "Open Settings",
                "Close the window",
                "Minimize",
                "Hide Hex",
                "Quit Hex",
            ]
        );
        let lists = actions_in(&rows, "Lists and dialogs");
        assert_eq!(
            lists[..5].to_vec(),
            vec![
                "Move selection",
                "Activate selection",
                "Move focus forward",
                "Move focus back",
                "Dismiss a dialog or menu",
            ]
        );
    }

    #[test]
    fn every_platform_uses_its_own_primary_key_and_hides_absent_window_keys() {
        let mut ui = mac();
        let rows = catalogue(&ui);
        assert_eq!(
            entry(&rows, "Find a setting").keys,
            keys::parts(&["⌘", "K"])
        );
        assert_eq!(entry(&rows, "Focus search").keys, keys::parts(&["⌘", "F"]));
        assert_eq!(
            entry(&rows, "Open a pane by position").keys,
            keys::parts(&["⌘", "1–9"])
        );
        assert_eq!(entry(&rows, "Open Settings").keys, keys::parts(&["⌘", ","]));
        assert_eq!(
            entry(&rows, "Close the window").keys,
            keys::parts(&["⌘", "W"])
        );
        assert_eq!(entry(&rows, "Minimize").keys, keys::parts(&["⌘", "M"]));
        assert_eq!(entry(&rows, "Hide Hex").keys, keys::parts(&["⌘", "H"]));
        assert_eq!(entry(&rows, "Quit Hex").keys, keys::parts(&["⌘", "Q"]));

        ui.platform.caps = crate::rune_ui::platform::Capabilities::LINUX;
        let rows = catalogue(&ui);
        assert_eq!(
            entry(&rows, "Find a setting").keys,
            keys::parts(&["Ctrl", "K"])
        );
        assert_eq!(entry(&rows, "Quit Hex").keys, keys::parts(&["Ctrl", "Q"]));
        for hidden in ["Open Settings", "Close the window", "Minimize", "Hide Hex"] {
            assert!(
                rows.iter().all(|entry| entry.action != hidden),
                "{hidden} should be hidden on Linux"
            );
        }

        ui.platform.caps = crate::rune_ui::platform::Capabilities::WINDOWS;
        let rows = catalogue(&ui);
        assert_eq!(
            entry(&rows, "Find a setting").keys,
            keys::parts(&["Ctrl", "K"])
        );
        for hidden in [
            "Open Settings",
            "Close the window",
            "Minimize",
            "Hide Hex",
            "Quit Hex",
        ] {
            assert!(
                rows.iter().all(|entry| entry.action != hidden),
                "{hidden} should be hidden on Windows"
            );
        }
    }

    #[test]
    fn meeting_contexts_hide_when_meetings_are_off() {
        let mut ui = mac();
        let rows = catalogue(&ui);
        assert_eq!(
            entry(&rows, "Save a meeting name or tag").keys,
            keys::parts(&["Return"])
        );
        assert_eq!(entry(&rows, "Cancel editing").keys, keys::parts(&["Esc"]));
        assert_eq!(
            actions_in(&rows, "Meeting capsule"),
            vec![
                "Move focus to the meeting capsule controls",
                "Activate the focused meeting capsule control",
                "Cancel a meeting capsule drag",
            ]
        );

        ui.settings.meetings.enabled = false;
        let rows = catalogue(&ui);
        assert!(actions_in(&rows, "Meetings").is_empty());
        assert!(actions_in(&rows, "Meeting capsule").is_empty());
    }

    #[test]
    fn page_groups_follow_the_catalogue_order_without_unknown_tails() {
        let mut ui = mac();
        ui.settings.labs.new_settings_window = true;
        ui.settings.labs.keyboard_shortcuts = true;
        let rows = super::super::entries(&ui);
        let mut groups: Vec<&str> = Vec::new();
        for entry in &rows {
            if groups.last() != Some(&entry.group) {
                groups.push(entry.group);
            }
        }
        assert_eq!(
            groups,
            vec![
                "Dictation",
                "Paste and recover text",
                "Meetings",
                "Meeting capsule",
                "In Hex",
                "Lists and dialogs",
                "Recording a shortcut",
            ]
        );
    }
}
