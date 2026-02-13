use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};
use unicode_width::UnicodeWidthStr;

use crate::app::{App, InputMode};

pub fn draw(frame: &mut Frame, app: &mut App) {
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

fn draw_todo_list(frame: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = if app.todos.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "No tasks yet. Press 'a' to add one.",
            Style::default().fg(Color::Gray),
        )))]
    } else {
        app.todos
            .iter()
            .map(|todo| {
                let checkbox = if todo.completed { "[x]" } else { "[ ]" };
                let style = if todo.completed {
                    Style::default().fg(Color::Gray)
                } else {
                    Style::default()
                };

                ListItem::new(Line::from(Span::styled(
                    format!("{} {}", checkbox, todo.text),
                    style,
                )))
            })
            .collect()
    };

    let completed = app.todos.iter().filter(|t| t.completed).count();
    let total = app.todos.len();
    let title = format!("Todos [{}/{}]", completed, total);

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White))
        .highlight_symbol("> ");

    frame.render_stateful_widget(list, area, &mut app.list_state);
}

fn draw_input(frame: &mut Frame, app: &App, area: Rect) {
    let (title, text) = match app.input_mode {
        InputMode::Normal => ("Input", String::new()),
        InputMode::Adding => (
            "New Task (Enter to confirm, Esc to cancel)",
            app.input_buffer.clone(),
        ),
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
        let left = area.x.saturating_add(1);
        let right = area.x.saturating_add(area.width.saturating_sub(2));
        let desired = left.saturating_add(app.input_buffer.width() as u16);
        let cursor_x = desired.min(right);
        let cursor_y = area.y.saturating_add(1);
        frame.set_cursor_position((cursor_x, cursor_y));
    }
}

fn draw_help(frame: &mut Frame, app: &App, area: Rect) {
    let help_text = if app.conflict_detected {
        "[CONFLICT] l: Keep local | r/Esc: Reload | q: Quit"
    } else {
        match app.input_mode {
            InputMode::Normal => {
                "[NORMAL] j/↓: Down | k/↑: Up | a: Add | d: Delete | Enter: Toggle | q: Quit"
            }
            InputMode::Adding => "[ADDING] Enter: Confirm | Esc: Cancel",
        }
    };

    let help = Paragraph::new(help_text).style(Style::default().fg(Color::Gray));

    frame.render_widget(help, area);
}

fn draw_conflict_dialog(frame: &mut Frame) {
    let area = frame.area();

    // 端末が極端に小さい場合は描画しない
    if area.width < 14 || area.height < 4 {
        return;
    }

    // 画面サイズに応じて文言を縮退し、狭幅でも選択肢が見えるようにする
    let (headline, options): (Line, Vec<Line>) = if area.width >= 48 && area.height >= 9 {
        (
            Line::from(Span::styled(
                "  File modified externally!",
                Style::default().fg(Color::Yellow),
            )),
            vec![
                Line::from(""),
                Line::from("  [l] Keep local changes"),
                Line::from("  [r] Reload from file"),
                Line::from("  [Esc] Reload from file"),
                Line::from("  [q] Quit"),
            ],
        )
    } else if area.width >= 30 && area.height >= 6 {
        (
            Line::from(Span::styled(
                "  File changed externally.",
                Style::default().fg(Color::Yellow),
            )),
            vec![Line::from("  [l] keep  [r]/Esc reload  [q] quit")],
        )
    } else {
        (
            Line::from(Span::styled(
                "  File changed.",
                Style::default().fg(Color::Yellow),
            )),
            vec![Line::from("  [l]K [r]/Esc R [q]Q")],
        )
    };

    let mut text = Vec::new();
    text.push(Line::from(""));
    text.push(headline);
    text.extend(options);

    let max_line_width = text
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref().width())
                .sum::<usize>()
        })
        .max()
        .unwrap_or(12) as u16;

    let max_dialog_width = area.width.saturating_sub(2);
    let mut dialog_width = max_line_width.saturating_add(2).min(max_dialog_width);
    if dialog_width < 12 {
        dialog_width = 12;
    }

    let max_dialog_height = area.height.saturating_sub(2);
    let mut dialog_height = (text.len() as u16).saturating_add(2).min(max_dialog_height);
    if dialog_height < 3 {
        dialog_height = 3;
    }

    let x = (area.width.saturating_sub(dialog_width)) / 2;
    let y = (area.height.saturating_sub(dialog_height)) / 2;

    let dialog_area = Rect::new(x, y, dialog_width, dialog_height);

    // 背景をクリア
    frame.render_widget(Clear, dialog_area);

    let dialog = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red))
            .title(" Conflict "),
    );

    frame.render_widget(dialog, dialog_area);
}
