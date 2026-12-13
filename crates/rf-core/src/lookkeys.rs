//! Which window Ctrl+W closes while a DirectLook preview is open over the file manager (issue 2292).

/// What Ctrl+W closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closes {
    /// The DirectLook preview on the screen; the tab stays.
    Preview,
    /// The file manager's active tab.
    Tab,
}

/// Ctrl+W closes what the user is looking at: the DirectLook preview when one is open over the
/// window, else the tab. The preview opens without the keyboard focus, so the key arrives at the
/// file manager while the preview is the thing on the screen; a second Ctrl+W (the preview gone)
/// closes the tab as before.
pub fn ctrl_w_closes(preview_open: bool) -> Closes {
    if preview_open { Closes::Preview } else { Closes::Tab }
}

#[cfg(test)]
mod tests {
    use super::{Closes, ctrl_w_closes};

    #[test]
    fn ctrl_w_closes_the_preview_before_the_tab() {
        // the preview is on the screen: Ctrl+W closes it, and the tab stays open
        assert_eq!(ctrl_w_closes(true), Closes::Preview);
        // no preview: Ctrl+W closes the tab, as it always did
        assert_eq!(ctrl_w_closes(false), Closes::Tab);
    }
}
