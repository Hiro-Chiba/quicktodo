use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};
use unicode_width::UnicodeWidthStr;

use crate::app::{App, InputMode};

pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(frame.area());

    draw_todo_list(frame, app, chunks[0]);
    draw_input(frame, app, chunks[1]);
    draw_help(frame, app, chunks[2]);
}

fn draw_todo_list(frame: &mut Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app
        .todos
        .iter()
        .enumerate()
        .map(|(i, todo)| {
            let checkbox = if todo.completed { "[x]" } else { "[ ]" };
            let style = if todo.completed {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default()
            };

            let selected_style = if i == app.selected {
                style.add_modifier(Modifier::REVERSED)
            } else {
                style
            };

            ListItem::new(Line::from(Span::styled(
                format!("{} {}", checkbox, todo.text),
                selected_style,
            )))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Todos"));

    frame.render_widget(list, area);
}

fn draw_input(frame: &mut Frame, app: &App, area: Rect) {
    let (title, text) = match app.input_mode {
        InputMode::Normal => ("Input", String::new()),
        InputMode::Adding => ("New Task (Enter to confirm, Esc to cancel)", app.input_buffer.clone()),
    };

    let style = match app.input_mode {
        InputMode::Normal => Style::default(),
        InputMode::Adding => Style::default().fg(Color::Yellow),
    };

    let input = Paragraph::new(text)
        .style(style)
        .block(Block::default().borders(Borders::ALL).title(title));

    frame.render_widget(input, area);

    if app.input_mode == InputMode::Adding {
        frame.set_cursor_position((
            area.x + app.input_buffer.width() as u16 + 1,
            area.y + 1,
        ));
    }
}

fn draw_help(frame: &mut Frame, app: &App, area: Rect) {
    let help_text = match app.input_mode {
        InputMode::Normal => "j/↓: Down | k/↑: Up | a: Add | d: Delete | Enter/Space: Toggle | q: Quit",
        InputMode::Adding => "Enter: Confirm | Esc: Cancel",
    };

    let help = Paragraph::new(help_text).style(Style::default().fg(Color::DarkGray));

    frame.render_widget(help, area);
}
