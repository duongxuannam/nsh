pub mod atoms;
pub mod design;
pub mod mini_chat;
pub mod sidebar;
pub mod thread_list;
pub mod thread_row;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct UiSelectionState {
    pub selected_mailbox: String,
    pub selected_message_id: Option<String>,
    pub focused_index: usize,
}

impl UiSelectionState {
    pub fn new(mailbox: &str) -> Self {
        Self {
            selected_mailbox: mailbox.to_string(),
            selected_message_id: None,
            focused_index: 0,
        }
    }

    pub fn select_message(&mut self, msg_id: &str, row_index: usize) {
        self.selected_message_id = Some(msg_id.to_string());
        self.focused_index = row_index;
    }

    pub fn switch_mailbox(&mut self, mailbox: &str) {
        self.selected_mailbox = mailbox.to_string();
        self.selected_message_id = None;
        self.focused_index = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_switch_mailbox_clears_selection_and_focus() {
        let mut ui = UiSelectionState::new("Inbox");
        ui.select_message("msg-001", 3);
        assert_eq!(ui.selected_message_id.as_deref(), Some("msg-001"));

        ui.switch_mailbox("Archive");
        assert_eq!(ui.selected_mailbox, "Archive");
        assert_eq!(ui.selected_message_id, None);
        assert_eq!(ui.focused_index, 0);
    }
}
