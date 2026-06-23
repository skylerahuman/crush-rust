use ratatui::{
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders},
    Frame,
};
use crate::ui::UIModel;
pub fn render(f: &mut Frame, _model: &UIModel) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.area());
    let header = Block::default().borders(Borders::ALL).title(" Crush ");
    f.render_widget(header, chunks[0]);
    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(80),
        ])
        .split(chunks[1]);
    let sidebar = Block::default().borders(Borders::ALL).title(" Sessions ");
    f.render_widget(sidebar, body_chunks[0]);
    let chat = Block::default().borders(Borders::ALL).title(" Chat ");
    f.render_widget(chat, body_chunks[1]);
    let footer = Block::default().borders(Borders::ALL).title(" Editor ");
    f.render_widget(footer, chunks[2]);
}
