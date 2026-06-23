pub enum UIState {
    Onboarding, Landing, Chat,
}
pub struct UIModel {
    pub state: UIState,
    pub width: u16,
    pub height: u16,
}
impl UIModel {
    pub fn new() -> Self {
        Self { state: UIState::Landing, width: 0, height: 0 }
    }
}
