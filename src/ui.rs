use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
    Frame,
};
use unicode_width::UnicodeWidthChar;
use unicode_width::UnicodeWidthStr;

use crate::app::{App, InputMode};
use crate::todo::Todo;

const HIGHLIGHT_SYMBOL: &str = "> ";
const ELLIPSIS_WIDTH: usize = 3;
const COMPLETED_IMPORTANT_COLOR: Color = Color::Rgb(130, 40, 40);
const DETAIL_POPUP_MAX_WIDTH: u16 = 60;

// コンフリクトダイアログ閾値
const CONFLICT_DIALOG_MIN_WIDTH: u16 = 14;
const CONFLICT_DIALOG_MIN_HEIGHT: u16 = 4;
const CONFLICT_DIALOG_FULL_WIDTH: u16 = 48;
const CONFLICT_DIALOG_FULL_HEIGHT: u16 = 9;
const CONFLICT_DIALOG_COMPACT_WIDTH: u16 = 30;
const CONFLICT_DIALOG_COMPACT_HEIGHT: u16 = 6;

// 詳細ポップアップ閾値
const DETAIL_POPUP_MIN_WIDTH: u16 = 10;
const DETAIL_POPUP_MIN_HEIGHT: u16 = 5;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(frame.area());

    app.list_area = chunks[0];
    draw_todo_list(frame, app, chunks[0]);
    draw_input(frame, app, chunks[1]);
    draw_help(frame, app, chunks[2]);

    if app.conflict_detected {
        draw_conflict_dialog(frame);
    }

    if app.show_detail {
        draw_detail_popup(frame, app);
    }
}

fn draw_todo_list(frame: &mut Frame, app: &mut App, area: Rect) {
    let total = app.todos.len();
    let completed = app.todos.iter().filter(|t| t.completed).count();
    let visible_count = if app.pending_only {
        total - completed
    } else {
        total
    };
    let inner_width = area.width.saturating_sub(2); // left/right borders
    let row_width = inner_width.saturating_sub(2); // highlight symbol width ("> ")

    // Rows are one line high. Keep the global offset for mouse hit testing, but
    // allocate and format only the rows that fit inside the borders.
    let visible_rows = area.height.saturating_sub(2) as usize;
    if inner_width > 0 && visible_rows > 0 {
        let last = visible_count.saturating_sub(1);
        let mut offset = app.list_state.offset().min(last);
        if let Some(selected) = app.list_state.selected() {
            let selected = selected.min(last);
            app.list_state.select(Some(selected));
            offset = offset
                .min(selected)
                .max(selected.saturating_sub(visible_rows - 1));
        }
        *app.list_state.offset_mut() = offset;
    }
    let offset = app.list_state.offset();
    let mut visible_state = ListState::default().with_selected(
        app.list_state
            .selected()
            .map(|selected| selected.saturating_sub(offset)),
    );

    let items: Vec<ListItem> = if visible_count == 0 {
        let hint = if app.pending_only {
            "No pending tasks. a to add, Tab for all."
        } else {
            "No tasks yet. Press 'a' to add one."
        };
        let empty_hint = truncate_middle(hint, row_width);
        vec![ListItem::new(Line::from(Span::styled(
            empty_hint,
            Style::default().fg(Color::Gray),
        )))]
    } else {
        let mut items = Vec::with_capacity(visible_rows.min(visible_count));
        for i in app.visible_indices().skip(offset).take(visible_rows) {
            let todo = &app.todos[i];
            let mut style = todo_style(todo);
            if let Some(ref drag) = app.drag {
                if i == drag.origin {
                    style = style.fg(Color::DarkGray);
                } else if i == drag.current && drag.origin != drag.current {
                    style = style.bg(Color::DarkGray);
                }
            }
            items.push(ListItem::new(Line::from(Span::styled(
                format_todo_row(todo, row_width),
                style,
            ))));
        }
        items
    };

    let mut title = String::with_capacity(20);
    use std::fmt::Write;
    if app.pending_only {
        let _ = write!(title, "Pending [{}]", visible_count);
    } else {
        let _ = write!(title, "All [{}/{}]", completed, total);
    }

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(selected_todo_style())
        .highlight_symbol(HIGHLIGHT_SYMBOL);

    frame.render_stateful_widget(list, area, &mut visible_state);
}

fn draw_input(frame: &mut Frame, app: &App, area: Rect) {
    let (title, text): (&str, &str) = match app.input_mode {
        InputMode::Normal => ("Input", ""),
        InputMode::Adding => (
            "New Task (Enter to confirm, Esc to cancel)",
            &app.input_buffer,
        ),
        InputMode::Editing => (
            "Edit Task (Enter to confirm, Esc to cancel)",
            &app.input_buffer,
        ),
    };

    let style = match app.input_mode {
        InputMode::Normal => Style::default(),
        InputMode::Adding | InputMode::Editing => Style::default().fg(Color::Yellow),
    };

    let (visible, cursor_width) = input_view(
        text,
        app.input_cursor,
        area.width.saturating_sub(3) as usize,
    );
    let input = Paragraph::new(visible)
        .style(style)
        .block(Block::default().borders(Borders::ALL).title(title));

    frame.render_widget(input, area);

    if matches!(app.input_mode, InputMode::Adding | InputMode::Editing)
        && area.width > 2
        && area.height > 2
    {
        let left = area.x.saturating_add(1);
        let right = area.x.saturating_add(area.width.saturating_sub(2));
        let desired = left.saturating_add(cursor_width as u16);
        let cursor_x = desired.min(right);
        let cursor_y = area.y.saturating_add(1);
        frame.set_cursor_position((cursor_x, cursor_y));
    }
}

fn input_view(text: &str, cursor: usize, max_width: usize) -> (&str, usize) {
    let mut width = 0;
    let mut start = cursor;
    for (index, ch) in text[..cursor].char_indices().rev() {
        let next = ch.width().unwrap_or(0);
        if width + next > max_width {
            break;
        }
        width += next;
        start = index;
    }
    (&text[start..], text[start..cursor].width())
}

fn draw_help(frame: &mut Frame, app: &App, area: Rect) {
    if let Some(ref err) = app.save_error {
        let msg = format!(" Error: {} ", err);
        let truncated = truncate_middle(&msg, area.width);
        let line = Line::from(Span::styled(truncated, Style::default().fg(Color::Red)));
        frame.render_widget(Paragraph::new(line), area);
        return;
    }

    let help_line = build_help_line(app.input_mode, app.conflict_detected, area.width);
    let help = Paragraph::new(help_line);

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

    if max_width <= ELLIPSIS_WIDTH {
        return ".".repeat(max_width);
    }

    let keep = max_width - ELLIPSIS_WIDTH;
    let left_w = keep / 2;
    let right_w = keep - left_w;

    let mut buf = String::with_capacity(max_width);
    push_prefix_by_width(&mut buf, text, left_w);
    buf.push_str("...");
    push_suffix_by_width(&mut buf, text, right_w);
    buf
}

fn push_prefix_by_width(buf: &mut String, text: &str, max_width: usize) {
    let mut width = 0usize;
    for ch in text.chars() {
        let ch_w = ch.width().unwrap_or(0);
        if width + ch_w > max_width {
            break;
        }
        buf.push(ch);
        width += ch_w;
    }
}

fn push_suffix_by_width(buf: &mut String, text: &str, max_width: usize) {
    let mut width = 0usize;
    let mut start = text.len();
    for ch in text.chars().rev() {
        let ch_w = ch.width().unwrap_or(0);
        if width + ch_w > max_width {
            break;
        }
        width += ch_w;
        start -= ch.len_utf8();
    }
    buf.push_str(&text[start..]);
}

fn todo_style(todo: &Todo) -> Style {
    if todo.completed {
        if todo.important {
            Style::default().fg(COMPLETED_IMPORTANT_COLOR)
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
    let checkbox = if todo.completed { "[x] " } else { "[ ] " };
    let important = if todo.important { "[!] " } else { "" };
    let prefix_width = (checkbox.len() + important.len()) as u16;
    let text_width = row_width.saturating_sub(prefix_width);
    let text = truncate_middle(&todo.text, text_width);
    let mut buf = String::with_capacity(prefix_width as usize + text.len());
    buf.push_str(checkbox);
    buf.push_str(important);
    buf.push_str(&text);
    buf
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum HelpContext {
    Normal,
    Adding,
    Editing,
    Conflict,
}

#[derive(Clone, Copy)]
struct HelpChip {
    key: &'static str,
    label: &'static str,
}

fn help_context(mode: InputMode, conflict: bool) -> HelpContext {
    if conflict {
        HelpContext::Conflict
    } else {
        match mode {
            InputMode::Normal => HelpContext::Normal,
            InputMode::Adding => HelpContext::Adding,
            InputMode::Editing => HelpContext::Editing,
        }
    }
}

const NORMAL_CHIPS: &[HelpChip] = &[
    HelpChip {
        key: "a",
        label: "Add",
    },
    HelpChip {
        key: "e",
        label: "Edit",
    },
    HelpChip {
        key: "d",
        label: "Del",
    },
    HelpChip {
        key: "Enter",
        label: "Toggle",
    },
    HelpChip {
        key: "v",
        label: "View",
    },
    HelpChip {
        key: "J/K",
        label: "Move",
    },
    HelpChip {
        key: "q",
        label: "Quit",
    },
    HelpChip {
        key: "!",
        label: "Mark",
    },
];

const ADDING_CHIPS: &[HelpChip] = &[
    HelpChip {
        key: "Enter",
        label: "Confirm",
    },
    HelpChip {
        key: "Esc",
        label: "Cancel",
    },
];

const EDITING_CHIPS: &[HelpChip] = &[
    HelpChip {
        key: "Enter",
        label: "Confirm",
    },
    HelpChip {
        key: "Esc",
        label: "Cancel",
    },
];

const CONFLICT_CHIPS: &[HelpChip] = &[
    HelpChip {
        key: "l",
        label: "Keep",
    },
    HelpChip {
        key: "r",
        label: "Reload",
    },
    HelpChip {
        key: "Esc",
        label: "Reload",
    },
    HelpChip {
        key: "q",
        label: "Quit",
    },
];

fn base_help_chips(context: HelpContext) -> &'static [HelpChip] {
    match context {
        HelpContext::Normal => NORMAL_CHIPS,
        HelpContext::Adding => ADDING_CHIPS,
        HelpContext::Editing => EDITING_CHIPS,
        HelpContext::Conflict => CONFLICT_CHIPS,
    }
}

fn fallback_help_text(context: HelpContext) -> &'static str {
    match context {
        HelpContext::Normal => "[NORMAL] a d Enter v q",
        HelpContext::Adding => "[ADDING] Enter Esc",
        HelpContext::Editing => "[EDITING] Enter Esc",
        HelpContext::Conflict => "[CONFLICT] l r Esc q",
    }
}

fn context_badge(context: HelpContext) -> (&'static str, Color) {
    match context {
        HelpContext::Normal => ("NORMAL", Color::Gray),
        HelpContext::Adding => ("ADDING", Color::Yellow),
        HelpContext::Editing => ("EDITING", Color::Yellow),
        HelpContext::Conflict => ("CONFLICT", Color::Yellow),
    }
}

fn build_help_line(mode: InputMode, conflict: bool, width: u16) -> Line<'static> {
    if width == 0 {
        return Line::default();
    }

    let context = help_context(mode, conflict);
    let (badge, badge_color) = context_badge(context);
    let chips = base_help_chips(context);

    // フルラベル付き
    let line = render_help_line(badge, badge_color, chips, true);
    if line_width(&line) <= width as usize {
        return line;
    }

    // Normal: "!" を除外（最後の要素）して再試行
    let chips = if context == HelpContext::Normal {
        let trimmed = &chips[..chips.len() - 1];
        let line = render_help_line(badge, badge_color, trimmed, true);
        if line_width(&line) <= width as usize {
            return line;
        }
        trimmed
    } else {
        chips
    };

    // ラベルなし
    let line = render_help_line(badge, badge_color, chips, false);
    if line_width(&line) <= width as usize {
        return line;
    }

    // 末尾から1つずつ削って試行
    for end in (1..chips.len()).rev() {
        let line = render_help_line(badge, badge_color, &chips[..end], false);
        if line_width(&line) <= width as usize {
            return line;
        }
    }

    let fallback = truncate_middle(fallback_help_text(context), width);
    Line::from(Span::styled(fallback, Style::default().fg(Color::Gray)))
}

fn render_help_line(
    badge: &'static str,
    badge_color: Color,
    chips: &[HelpChip],
    with_labels: bool,
) -> Line<'static> {
    // badge(3) + chips × (separator(1) + bracket(2) + key(1) + label(2)) の最大容量
    let mut spans = Vec::with_capacity(3 + chips.len() * 6);

    let bracket = Style::default().fg(Color::Gray);
    let badge_style = Style::default().fg(badge_color);

    // badge
    spans.push(Span::styled("[", bracket));
    spans.push(Span::styled(badge, badge_style));
    spans.push(Span::styled("]", bracket));

    let key_style = Style::default().fg(Color::Cyan);
    let label_style = Style::default().fg(Color::Gray);

    for chip in chips {
        spans.push(Span::raw(" "));
        spans.push(Span::styled("[", bracket));
        spans.push(Span::styled(chip.key, key_style));
        if with_labels && !chip.label.is_empty() {
            spans.push(Span::styled(" ", label_style));
            spans.push(Span::styled(chip.label, label_style));
        }
        spans.push(Span::styled("]", bracket));
    }

    Line::from(spans)
}

fn line_width(line: &Line) -> usize {
    line.spans
        .iter()
        .map(|span| span.content.as_ref().width())
        .sum()
}

fn draw_conflict_dialog(frame: &mut Frame) {
    let area = frame.area();

    // 端末が極端に小さい場合は描画しない
    if area.width < CONFLICT_DIALOG_MIN_WIDTH || area.height < CONFLICT_DIALOG_MIN_HEIGHT {
        return;
    }

    // 画面サイズに応じて文言を縮退し、狭幅でも選択肢が見えるようにする
    let (headline, options): (Line, Vec<Line>) =
        if area.width >= CONFLICT_DIALOG_FULL_WIDTH && area.height >= CONFLICT_DIALOG_FULL_HEIGHT {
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
        } else if area.width >= CONFLICT_DIALOG_COMPACT_WIDTH
            && area.height >= CONFLICT_DIALOG_COMPACT_HEIGHT
        {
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

fn draw_detail_popup(frame: &mut Frame, app: &App) {
    let area = frame.area();
    if area.width < DETAIL_POPUP_MIN_WIDTH || area.height < DETAIL_POPUP_MIN_HEIGHT {
        return;
    }

    let todo = match app.todos.get(app.selected) {
        Some(t) => t,
        None => return,
    };

    let checkbox = if todo.completed { "[x]" } else { "[ ]" };
    let prefix = if todo.important {
        format!("{} [!] ", checkbox)
    } else {
        format!("{} ", checkbox)
    };

    // テキストをダイアログ幅に合わせて折り返す
    let max_dialog_width = area.width.saturating_sub(4).min(DETAIL_POPUP_MAX_WIDTH);
    let inner_width = max_dialog_width.saturating_sub(2) as usize; // borders

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    // プレフィックス行
    let prefix_line = format!("  {}", prefix.trim_end());
    lines.push(Line::from(Span::styled(prefix_line, todo_style(todo))));
    lines.push(Line::from(""));

    // タスクテキストを折り返して表示
    let text = &todo.text;
    let mut remaining = text.as_str();
    while !remaining.is_empty() {
        let line_text = take_prefix_by_width(remaining, inner_width.saturating_sub(2));
        if line_text.is_empty() {
            // 1文字も収まらない極端なケース
            break;
        }
        lines.push(Line::from(Span::styled(
            format!("  {}", line_text),
            todo_style(todo),
        )));
        remaining = &remaining[line_text.len()..];
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Press v or Esc to close",
        Style::default().fg(Color::Gray),
    )));

    let dialog_height = (lines.len() as u16)
        .saturating_add(2)
        .min(area.height.saturating_sub(2));
    let dialog_width = max_dialog_width.min(DETAIL_POPUP_MAX_WIDTH);

    let x = (area.width.saturating_sub(dialog_width)) / 2;
    let y = (area.height.saturating_sub(dialog_height)) / 2;

    let dialog_area = Rect::new(x, y, dialog_width, dialog_height);

    frame.render_widget(Clear, dialog_area);

    let dialog = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan))
            .title(" Task Detail "),
    );

    frame.render_widget(dialog, dialog_area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Modifier;

    fn line_text(line: &Line) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect::<String>()
    }

    #[test]
    #[ignore = "manual release-mode rendering benchmark"]
    fn benchmark_large_list_rendering() {
        crate::app::isolate_test_storage();
        let mut app = App::new();
        app.todos = (0..10_000)
            .map(|index| {
                Todo::test(&format!(
                    "Task {index}: 日本語の長いタスク {}",
                    "description ".repeat(12)
                ))
            })
            .collect();
        let backend = ratatui::backend::TestBackend::new(100, 30);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        app.list_state.select(Some(0));
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let started = std::time::Instant::now();
        for index in 0..500 {
            app.selected = (index * 97) % app.todos.len();
            app.list_state.select(Some(app.selected));
            terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            std::hint::black_box(terminal.backend().buffer());
        }
        eprintln!("10,000 tasks, 500 frames: {:?}", started.elapsed());
    }

    #[test]
    fn viewport_matches_full_list_when_scrolling_and_resizing() {
        use ratatui::{buffer::Buffer, widgets::StatefulWidget};

        crate::app::isolate_test_storage();
        let mut app = App::new();
        app.todos = (0..100)
            .map(|index| {
                Todo::test_full(
                    &format!("Task {index} 日本語"),
                    index % 2 == 0,
                    index % 3 == 0,
                )
            })
            .collect();
        let mut reference_state = ListState::default();
        for (width, height, selected) in [
            (40, 8, Some(0)),
            (40, 8, Some(99)),
            (40, 8, Some(96)),
            (20, 4, Some(96)),
            (60, 15, Some(96)),
            (40, 8, Some(40)),
            (40, 8, None),
            (40, 8, Some(usize::MAX)),
            (1, 8, Some(0)),
            (40, 2, Some(0)),
            (40, 8, Some(0)),
        ] {
            app.list_state.select(selected);
            reference_state.select(selected);
            let area = Rect::new(0, 0, width, height);
            let items: Vec<_> = app
                .todos
                .iter()
                .map(|todo| {
                    ListItem::new(Line::from(Span::styled(
                        format_todo_row(todo, width.saturating_sub(4)),
                        todo_style(todo),
                    )))
                })
                .collect();
            let reference = List::new(items)
                .block(Block::default().borders(Borders::ALL).title("All [50/100]"))
                .highlight_style(selected_todo_style())
                .highlight_symbol(HIGHLIGHT_SYMBOL);
            let mut expected = Buffer::empty(area);
            StatefulWidget::render(reference, area, &mut expected, &mut reference_state);
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| draw_todo_list(frame, &mut app, area))
                .unwrap();
            assert_eq!(terminal.backend().buffer(), &expected);
            assert_eq!(app.list_state, reference_state);
        }
    }

    #[test]
    fn pending_viewport_matches_full_list_when_scrolling_and_resizing() {
        use ratatui::{buffer::Buffer, widgets::StatefulWidget};

        crate::app::isolate_test_storage();
        let mut app = App::new();
        app.todos = (0..100)
            .map(|index| {
                Todo::test_full(
                    &format!("Task {index} 日本語"),
                    index % 2 == 0,
                    index % 3 == 0,
                )
            })
            .collect();
        app.pending_only = true;
        let mut reference_state = ListState::default();
        for (width, height, selected) in [
            (40, 8, Some(0)),
            (40, 8, Some(99)),
            (40, 8, Some(96)),
            (20, 4, Some(96)),
            (60, 15, Some(96)),
            (40, 8, Some(40)),
            (40, 8, None),
            (40, 8, Some(usize::MAX)),
            (1, 8, Some(0)),
            (40, 2, Some(0)),
            (40, 8, Some(0)),
        ] {
            app.list_state.select(selected);
            reference_state.select(selected);
            let area = Rect::new(0, 0, width, height);
            let items: Vec<_> = app
                .todos
                .iter()
                .filter(|todo| !todo.completed)
                .map(|todo| {
                    ListItem::new(Line::from(Span::styled(
                        format_todo_row(todo, width.saturating_sub(4)),
                        todo_style(todo),
                    )))
                })
                .collect();
            let reference = List::new(items)
                .block(Block::default().borders(Borders::ALL).title("Pending [50]"))
                .highlight_style(selected_todo_style())
                .highlight_symbol(HIGHLIGHT_SYMBOL);
            let mut expected = Buffer::empty(area);
            StatefulWidget::render(reference, area, &mut expected, &mut reference_state);
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
            terminal
                .draw(|frame| draw_todo_list(frame, &mut app, area))
                .unwrap();
            assert_eq!(terminal.backend().buffer(), &expected);
            assert_eq!(app.list_state, reference_state);
        }
    }

    #[test]
    fn scrolled_rows_preserve_drag_styles_and_mouse_indices() {
        crate::app::isolate_test_storage();
        let mut app = App::new();
        app.todos = (0..100)
            .map(|index| Todo::test(&format!("Task {index}")))
            .collect();
        app.selected = 50;
        app.list_state.select(Some(50));
        app.drag = Some(crate::app::DragState {
            origin: 49,
            current: 50,
        });
        app.list_area = Rect::new(0, 0, 40, 8);
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(40, 8)).unwrap();
        terminal
            .draw(|frame| draw_todo_list(frame, &mut app, Rect::new(0, 0, 40, 8)))
            .unwrap();
        assert_eq!(app.list_state.offset(), 45);
        assert_eq!(app.hit_test(1), Some(45));
        assert_eq!(app.hit_test(6), Some(50));
        assert_eq!(app.hit_test(7), None);
        assert_eq!(terminal.backend().buffer()[(3, 5)].fg, Color::DarkGray);
        assert_eq!(terminal.backend().buffer()[(3, 6)].bg, Color::DarkGray);
        assert_eq!(terminal.backend().buffer()[(1, 6)].symbol(), ">");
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
    fn help_line_compacts_normal_mode_on_small_width() {
        let line = build_help_line(InputMode::Normal, false, 43);
        let text = line_text(&line);
        assert_eq!(text, "[NORMAL] [a] [e] [d] [Enter] [v] [J/K] [q]");
    }

    #[test]
    fn help_line_compacts_conflict_mode_on_small_width() {
        let line = build_help_line(InputMode::Normal, true, 24);
        let text = line_text(&line);
        assert_eq!(text, "[CONFLICT] [l] [r] [Esc]");
    }

    #[test]
    fn help_line_shows_chip_style_on_wide_width() {
        let line = build_help_line(InputMode::Normal, false, 100);
        let text = line_text(&line);
        assert!(text.contains("[NORMAL]"));
        assert!(text.contains("[a Add]"));
        assert!(text.contains("[Enter Toggle]"));
        assert!(text.contains("[q Quit]"));
        assert!(text.contains("[! Mark]"));
        assert!(!text.contains("j/"));
    }

    #[test]
    fn help_line_switches_layout_between_wide_and_narrow_width() {
        let wide = line_text(&build_help_line(InputMode::Normal, false, 80));
        let narrow = line_text(&build_help_line(InputMode::Normal, false, 38));
        assert!(wide.contains("[a Add]"));
        assert!(narrow.contains("[a]"));
    }

    #[test]
    fn format_todo_row_includes_important_marker() {
        let row = format_todo_row(&Todo::test_full("critical bug", false, true), 30);
        assert!(row.starts_with("[ ] [!] "));
        assert!(row.contains("critical bug"));
    }

    #[test]
    fn format_todo_row_uses_completed_checkbox() {
        let row = format_todo_row(&Todo::test_full("done task", true, false), 30);
        assert!(row.starts_with("[x] "));
    }

    #[test]
    fn format_todo_row_truncates_long_text_on_narrow_width() {
        let row = format_todo_row(&Todo::test_full("abcdefghijklmnop", false, false), 12);
        assert!(row.contains("..."), "row was: {}", row);
    }

    #[test]
    fn narrow_rows_keep_tasks_distinguishable() {
        let row_a = format_todo_row(
            &Todo::test_full("implement-login-flow-aaaaaaaa", false, false),
            16,
        );
        let row_b = format_todo_row(
            &Todo::test_full("implement-login-flow-bbbbbbbb", false, false),
            16,
        );
        assert_ne!(row_a, row_b);
    }

    #[test]
    fn important_style_is_red() {
        let style = todo_style(&Todo::test_full("t", false, true));
        assert_eq!(style.fg, Some(Color::Red));
        assert_eq!(style.add_modifier, Modifier::empty());
    }

    #[test]
    fn completed_style_is_dark_gray() {
        let style = todo_style(&Todo::test_full("t", true, false));
        assert_eq!(style.fg, Some(Color::DarkGray));
    }

    #[test]
    fn completed_important_style_is_muted_red() {
        let style = todo_style(&Todo::test_full("t", true, true));
        assert_eq!(style.fg, Some(COMPLETED_IMPORTANT_COLOR));
    }

    #[test]
    fn selected_todo_style_does_not_override_text_colors() {
        let style = selected_todo_style();
        assert_eq!(style.fg, None);
        assert_eq!(style.bg, None);
    }
    #[test]
    fn long_input_keeps_unicode_tail_visible() {
        assert_eq!(input_view("abc日本語", 12, 5), ("本語", 4));
        assert_eq!(input_view("abcdef", 6, 3), ("def", 3));
        assert_eq!(input_view("日本語", 9, 0), ("", 0));
    }
    #[test]
    fn input_view_keeps_text_after_cursor_and_handles_home() {
        assert_eq!(input_view("abc日本語", 6, 5), ("abc日本語", 5));
        assert_eq!(input_view("abc日本語", 9, 5), ("c日本語", 5));
        assert_eq!(input_view("abc日本語", 0, 5), ("abc日本語", 0));
    }

    #[test]
    fn long_japanese_input_scrolls_with_cursor_in_terminal() {
        crate::app::isolate_test_storage();
        let mut app = App::new();
        app.start_adding();
        for ch in "あいうえおかきくけこ".chars() {
            app.input_char(ch);
        }
        let backend = ratatui::backend::TestBackend::new(11, 3);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| draw_input(frame, &app, Rect::new(0, 0, 11, 3)))
            .unwrap();
        assert_eq!(
            terminal.get_cursor_position().unwrap(),
            ratatui::layout::Position::new(9, 1)
        );
        assert_eq!(terminal.backend().buffer()[(1, 1)].symbol(), "き");
        app.input_home();
        terminal
            .draw(|frame| draw_input(frame, &app, Rect::new(0, 0, 11, 3)))
            .unwrap();
        assert_eq!(
            terminal.get_cursor_position().unwrap(),
            ratatui::layout::Position::new(1, 1)
        );
        assert_eq!(terminal.backend().buffer()[(1, 1)].symbol(), "あ");
        app.input_right();
        app.input_right();
        terminal
            .draw(|frame| draw_input(frame, &app, Rect::new(0, 0, 11, 3)))
            .unwrap();
        assert_eq!(
            terminal.get_cursor_position().unwrap(),
            ratatui::layout::Position::new(5, 1)
        );
        assert_eq!(terminal.backend().buffer()[(5, 1)].symbol(), "う");
    }

    #[test]
    fn detail_wraps_at_popup_width_on_wide_terminals() {
        crate::app::isolate_test_storage();
        let mut app = App::new();
        app.todos
            .push(Todo::test(&format!("{} visible-tail", "x".repeat(80))));
        app.show_detail = true;
        let backend = ratatui::backend::TestBackend::new(120, 30);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let buffer = terminal.backend().buffer();
        let popup_rows: String = (8..23)
            .flat_map(|y| (30..90).map(move |x| buffer[(x, y)].symbol()))
            .collect();
        assert!(popup_rows.contains("visible-tail"));
    }

    #[test]
    fn tiny_terminals_render_in_all_modes() {
        crate::app::isolate_test_storage();
        for width in 0..5 {
            for height in 0..8 {
                let backend = ratatui::backend::TestBackend::new(width, height);
                let mut terminal = ratatui::Terminal::new(backend).unwrap();
                let mut app = App::new();
                app.start_adding();
                app.input_char('日');
                terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            }
        }
    }
}
