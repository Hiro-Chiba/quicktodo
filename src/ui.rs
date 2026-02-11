use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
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

    if app.conflict_detected {
        draw_conflict_dialog(frame);
    }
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

fn draw_conflict_dialog(frame: &mut Frame) {
    let area = frame.area();

    // ダイアログのサイズと位置を計算
    let dialog_width = 50.min(area.width.saturating_sub(4));
    let dialog_height = 7;
    let x = (area.width.saturating_sub(dialog_width)) / 2;
    let y = (area.height.saturating_sub(dialog_height)) / 2;

    let dialog_area = Rect::new(x, y, dialog_width, dialog_height);

    // 背景をクリア
    frame.render_widget(Clear, dialog_area);

    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "  File modified externally!",
            Style::default().fg(Color::Yellow),
        )),
        Line::from(""),
        Line::from("  [l] Keep local changes"),
        Line::from("  [r] Reload from file"),
    ];

    let dialog = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red))
            .title(" Conflict "),
    );

    frame.render_widget(dialog, dialog_area);
}
