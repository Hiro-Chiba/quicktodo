use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
    Frame,
};
use unicode_width::UnicodeWidthChar;
use unicode_width::UnicodeWidthStr;

use crate::app::{App, InputMode};
use crate::todo::Todo;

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
    let inner_width = area.width.saturating_sub(2); // left/right borders
    let row_width = inner_width.saturating_sub(2); // highlight symbol width ("> ")

    let items: Vec<ListItem> = if app.todos.is_empty() {
        let empty_hint = truncate_middle("No tasks yet. Press 'a' to add one.", row_width);
        vec![ListItem::new(Line::from(Span::styled(
            empty_hint,
            Style::default().fg(Color::Gray),
        )))]
    } else {
        app.todos
            .iter()
            .map(|todo| {
                ListItem::new(Line::from(Span::styled(
                    format_todo_row(todo, row_width),
                    todo_style(todo),
                )))
            })
            .collect()
    };

    let completed = app.todos.iter().filter(|t| t.completed).count();
    let total = app.todos.len();
    let title = format!("Todos [{}/{}]", completed, total);

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(selected_todo_style())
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
    let help_text = select_help_text(app.input_mode, app.conflict_detected, area.width);

    let help = Paragraph::new(help_text).style(Style::default().fg(Color::Gray));

    frame.render_widget(help, area);
}

fn truncate_middle(text: &str, max_width: u16) -> String {
    let max_width = max_width as usize;
    if max_width == 0 {
        return String::new();
    }

    if text.width() <= max_width {
        return text.to_string();
    }

    if max_width <= 3 {
        return ".".repeat(max_width);
    }

    let keep = max_width - 3;
    let left_w = keep / 2;
    let right_w = keep - left_w;

    let left = take_prefix_by_width(text, left_w);
    let right = take_suffix_by_width(text, right_w);
    format!("{}...{}", left, right)
}

fn todo_style(todo: &Todo) -> Style {
    if todo.completed {
        if todo.important {
            Style::default().fg(Color::Rgb(130, 40, 40))
        } else {
            Style::default().fg(Color::DarkGray)
        }
    } else if todo.important {
        Style::default().fg(Color::Red)
    } else {
        Style::default()
    }
}

fn selected_todo_style() -> Style {
    Style::default()
}

fn format_todo_row(todo: &Todo, row_width: u16) -> String {
    let checkbox = if todo.completed { "[x]" } else { "[ ]" };
    let prefix = if todo.important {
        format!("{} [!] ", checkbox)
    } else {
        format!("{} ", checkbox)
    };
    let prefix_width = prefix.width() as u16;
    let text_width = row_width.saturating_sub(prefix_width);
    let text = truncate_middle(&todo.text, text_width);
    format!("{}{}", prefix, text)
}

fn take_prefix_by_width(text: &str, max_width: usize) -> String {
    let mut result = String::new();
    let mut width = 0usize;
    for ch in text.chars() {
        let ch_w = ch.width().unwrap_or(0);
        if width + ch_w > max_width {
            break;
        }
        result.push(ch);
        width += ch_w;
    }
    result
}

fn take_suffix_by_width(text: &str, max_width: usize) -> String {
    let mut buf: Vec<char> = Vec::new();
    let mut width = 0usize;
    for ch in text.chars().rev() {
        let ch_w = ch.width().unwrap_or(0);
        if width + ch_w > max_width {
            break;
        }
        buf.push(ch);
        width += ch_w;
    }
    buf.into_iter().rev().collect()
}

fn select_help_text(mode: InputMode, conflict: bool, width: u16) -> &'static str {
    if conflict {
        if width >= 52 {
            "[CONFLICT] l: Keep local | r/Esc: Reload | q: Quit"
        } else if width >= 34 {
            "[CONFLICT] l:keep | r/Esc:reload | q:quit"
        } else {
            "[C] l/r q"
        }
    } else {
        match mode {
            InputMode::Normal => {
                if width >= 80 {
                    "[NORMAL] a: Add | d: Delete | !: Mark | Enter: Toggle | q: Quit"
                } else if width >= 54 {
                    "[NORMAL] a: Add | d: Del | !: Mark | Enter: Toggle | q: Quit"
                } else if width >= 34 {
                    "[N] a add | d del | ! mark | Enter | q"
                } else {
                    "[N] a d ! Enter q"
                }
            }
            InputMode::Adding => {
                if width >= 44 {
                    "[ADDING] Enter: Confirm | Esc: Cancel"
                } else if width >= 28 {
                    "[A] Enter: Confirm | Esc: Cancel"
                } else {
                    "[A] Enter/Esc"
                }
            }
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Modifier;

    fn todo(text: &str, completed: bool, important: bool) -> Todo {
        Todo {
            text: text.to_string(),
            completed,
            important,
        }
    }

    #[test]
    fn truncate_middle_keeps_both_ends() {
        let text = truncate_middle("abcdefghijklmnopqrstuvwxyz", 12);
        assert_eq!(text, "abcd...vwxyz");
    }

    #[test]
    fn truncate_middle_does_not_change_short_text() {
        let text = truncate_middle("short", 12);
        assert_eq!(text, "short");
    }

    #[test]
    fn truncate_middle_handles_tiny_width() {
        let text = truncate_middle("long text", 3);
        assert_eq!(text, "...");
    }

    #[test]
    fn help_text_compacts_normal_mode_on_small_width() {
        let text = select_help_text(InputMode::Normal, false, 30);
        assert_eq!(text, "[N] a d ! Enter q");
    }

    #[test]
    fn help_text_shows_conflict_short_form_on_small_width() {
        let text = select_help_text(InputMode::Normal, true, 24);
        assert_eq!(text, "[C] l/r q");
    }

    #[test]
    fn help_text_shows_full_form_on_wide_width() {
        let text = select_help_text(InputMode::Normal, false, 100);
        assert!(text.contains("[NORMAL]"));
        assert!(text.contains("Enter: Toggle"));
        assert!(!text.contains("j/"));
        assert!(!text.contains("k/"));
    }

    #[test]
    fn format_todo_row_includes_important_marker() {
        let row = format_todo_row(&todo("critical bug", false, true), 30);
        assert!(row.starts_with("[ ] [!] "));
        assert!(row.contains("critical bug"));
    }

    #[test]
    fn format_todo_row_uses_completed_checkbox() {
        let row = format_todo_row(&todo("done task", true, false), 30);
        assert!(row.starts_with("[x] "));
    }

    #[test]
    fn format_todo_row_truncates_long_text_on_narrow_width() {
        let row = format_todo_row(&todo("abcdefghijklmnop", false, false), 12);
        assert!(row.contains("..."), "row was: {}", row);
    }

    #[test]
    fn narrow_rows_keep_tasks_distinguishable() {
        let row_a = format_todo_row(&todo("implement-login-flow-aaaaaaaa", false, false), 16);
        let row_b = format_todo_row(&todo("implement-login-flow-bbbbbbbb", false, false), 16);
        assert_ne!(row_a, row_b);
    }

    #[test]
    fn important_style_is_red() {
        let style = todo_style(&todo("t", false, true));
        assert_eq!(style.fg, Some(Color::Red));
        assert_eq!(style.add_modifier, Modifier::empty());
    }

    #[test]
    fn completed_style_is_dark_gray() {
        let style = todo_style(&todo("t", true, false));
        assert_eq!(style.fg, Some(Color::DarkGray));
    }

    #[test]
    fn completed_important_style_is_muted_red() {
        let style = todo_style(&todo("t", true, true));
        assert_eq!(style.fg, Some(Color::Rgb(130, 40, 40)));
    }

    #[test]
    fn selected_todo_style_does_not_override_text_colors() {
        let style = selected_todo_style();
        assert_eq!(style.fg, None);
        assert_eq!(style.bg, None);
    }
}
