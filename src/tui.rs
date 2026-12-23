use std::io::{self, Write};
use std::panic;
use std::sync::Once;
#[cfg(feature = "watch")]
use std::time::Duration;

#[cfg(feature = "watch")]
use std::sync::mpsc;

use crossterm::{
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
        MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use crate::app::{App, DragState, InputMode};
#[cfg(feature = "watch")]
use crate::storage;
use crate::ui;
#[cfg(feature = "watch")]
use crate::watcher::{self, WatcherEvent};

#[cfg(feature = "watch")]
const IDLE_POLL_MS: u64 = 250;

/// パニックフックが既にインストールされたかどうかを追跡
static PANIC_HOOK_INSTALLED: Once = Once::new();

/// パニック時にターミナル状態を復元するフックを設定する
fn install_panic_hook() {
    PANIC_HOOK_INSTALLED.call_once(|| {
        let original_hook = panic::take_hook();
        panic::set_hook(Box::new(move |panic_info| {
            // ターミナル状態を復元
            let _ = disable_raw_mode();
            let _ = execute!(
                io::stdout(),
                DisableBracketedPaste,
                DisableMouseCapture,
                LeaveAlternateScreen
            );
            let _ = io::stdout().flush();

            // 元のパニックハンドラを呼び出してスタックトレースを表示
            original_hook(panic_info);
        }));
    });
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            DisableMouseCapture,
            LeaveAlternateScreen
        );
        let _ = io::stdout().flush();
    }
}

pub fn run() -> anyhow::Result<()> {
    install_panic_hook();
    enable_raw_mode()?;
    let _guard = TerminalGuard;
    let mut stdout = io::stdout();
    execute!(
        stdout,
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableBracketedPaste
    )?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    run_app(&mut terminal)
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> anyhow::Result<()> {
    let mut app = App::new();

    #[cfg(feature = "watch")]
    let (_watcher, rx) = {
        let (tx, rx) = mpsc::sync_channel(1);
        let storage_path = storage::get_storage_path()?;
        let watcher = watcher::start_watcher(&storage_path, tx)?;
        (watcher, rx)
    };

    #[cfg(feature = "watch")]
    let mut reload_pending = false;

    loop {
        if app.needs_redraw {
            terminal.draw(|f| ui::draw(f, &mut app))?;
            app.needs_redraw = false;
        }

        #[cfg(feature = "watch")]
        let ready = event::poll(Duration::from_millis(IDLE_POLL_MS))?;
        #[cfg(not(feature = "watch"))]
        let ready = true;

        if ready {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    handle_key(&mut app, &key);
                }
                Event::Mouse(mouse) => {
                    handle_mouse(&mut app, &mouse);
                }
                Event::Paste(text) if app.input_mode != InputMode::Normal => {
                    for ch in text.chars() {
                        app.input_char(ch);
                    }
                }
                Event::Resize(_, _) => {
                    app.needs_redraw = true;
                }
                _ => {}
            }
        }

        #[cfg(feature = "watch")]
        {
            if matches!(rx.try_recv(), Ok(WatcherEvent::FileChanged)) {
                reload_pending = true;
            }
            if reload_pending && app.reload_if_safe() {
                reload_pending = false;
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

fn handle_key(app: &mut App, key: &KeyEvent) {
    // Ctrl+C で正常終了（どのモードでも有効）
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        app.quit();
        return;
    }

    if key
        .modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
    {
        return;
    }

    let code = key.code;
    if app.status_message.take().is_some() {
        app.needs_redraw = true;
    }

    // 競合ダイアログが表示されている場合は専用の入力処理
    if app.conflict_detected {
        match code {
            KeyCode::Char('l') => app.resolve_conflict_keep_local(),
            KeyCode::Char('r') => app.resolve_conflict_reload(),
            KeyCode::Esc => app.resolve_conflict_reload(),
            KeyCode::Char('q') => app.quit(),
            _ => {}
        }
        return;
    }

    if app.show_help {
        match code {
            KeyCode::Char('?') | KeyCode::Esc | KeyCode::Char('q') => app.show_help = false,
            KeyCode::Char('j') | KeyCode::Down => {
                app.help_scroll = app.help_scroll.saturating_add(1)
            }
            KeyCode::Char('k') | KeyCode::Up => app.help_scroll = app.help_scroll.saturating_sub(1),
            _ => return,
        }
        app.needs_redraw = true;
        return;
    }

    // 詳細表示中はタスク操作を止め、スクロールと終了だけを受け付ける
    if app.show_detail {
        match code {
            KeyCode::Esc | KeyCode::Char('v') | KeyCode::Char('q') => app.show_detail = false,
            KeyCode::Char('j') | KeyCode::Down => {
                app.detail_scroll = app.detail_scroll.saturating_add(1)
            }
            KeyCode::Char('k') | KeyCode::Up => {
                app.detail_scroll = app.detail_scroll.saturating_sub(1)
            }
            KeyCode::Home => app.detail_scroll = 0,
            KeyCode::End => app.detail_scroll = u16::MAX,
            _ => return,
        }
        app.needs_redraw = true;
        return;
    }

    match app.input_mode {
        InputMode::Normal => match code {
            KeyCode::Tab => app.toggle_filter(),
            KeyCode::Char('q') => app.quit(),
            KeyCode::Char('J') => app.move_task_down(),
            KeyCode::Char('K') => app.move_task_up(),
            KeyCode::Char('j') | KeyCode::Down => app.move_down(),
            KeyCode::Char('k') | KeyCode::Up => app.move_up(),
            KeyCode::Char('?') => {
                app.show_help = true;
                app.help_scroll = 0;
                app.drag = None;
                app.needs_redraw = true;
            }
            KeyCode::Char('a') => app.start_adding(),
            KeyCode::Char('e') => app.start_editing(),
            KeyCode::Char('d') => app.delete_selected(),
            KeyCode::Char('u') => app.undo_delete(),
            KeyCode::Char('!') => app.toggle_selected_important(),
            KeyCode::Char('v') => app.toggle_detail(),
            KeyCode::Enter => app.toggle_selected(),
            _ => {}
        },
        InputMode::Adding => match code {
            KeyCode::Enter => app.confirm_adding(),
            KeyCode::Esc => app.cancel_adding(),
            KeyCode::Backspace => app.input_backspace(),
            KeyCode::Delete => app.input_delete(),
            KeyCode::Left => app.input_left(),
            KeyCode::Right => app.input_right(),
            KeyCode::Home => app.input_home(),
            KeyCode::End => app.input_end(),
            KeyCode::Char(c) => app.input_char(c),
            _ => {}
        },
        InputMode::Editing => match code {
            KeyCode::Enter => app.confirm_editing(),
            KeyCode::Esc => app.cancel_editing(),
            KeyCode::Backspace => app.input_backspace(),
            KeyCode::Delete => app.input_delete(),
            KeyCode::Left => app.input_left(),
            KeyCode::Right => app.input_right(),
            KeyCode::Home => app.input_home(),
            KeyCode::End => app.input_end(),
            KeyCode::Char(c) => app.input_char(c),
            _ => {}
        },
    }
}

fn handle_mouse(app: &mut App, mouse: &MouseEvent) {
    // Adding/Editing モード、conflict/detail表示中は無視
    if !matches!(app.input_mode, InputMode::Normal)
        || app.conflict_detected
        || app.show_detail
        || app.show_help
    {
        return;
    }

    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            if mouse.column <= app.list_area.x
                || mouse.column >= app.list_area.right().saturating_sub(1)
            {
                return;
            }
            if let Some(index) = app.hit_test(mouse.row) {
                app.selected = index;
                app.normalize_selection();
                app.drag = Some(DragState {
                    origin: index,
                    current: index,
                });
                app.needs_redraw = true;
            }
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            if app.drag.is_some() {
                let content_start = app.list_area.y + 1;
                let last_index = app.visible_indices().next_back().unwrap_or(0);
                let clamped = app
                    .hit_test(mouse.row)
                    .unwrap_or(if mouse.row < content_start {
                        app.visible_indices().next().unwrap_or(0)
                    } else {
                        last_index
                    });
                if let Some(ref mut drag) = app.drag {
                    if drag.current != clamped {
                        drag.current = clamped;
                        app.needs_redraw = true;
                    }
                }
            }
        }
        MouseEventKind::Up(MouseButton::Left) => {
            if let Some(drag) = app.drag.take() {
                if drag.origin != drag.current {
                    app.move_task_to(drag.origin, drag.current);
                }
                app.needs_redraw = true;
            }
        }
        MouseEventKind::ScrollDown => {
            app.move_down();
        }
        MouseEventKind::ScrollUp => {
            app.move_up();
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;
    use ratatui::widgets::ListState;

    use crate::todo::Todo;

    fn make_app(todos: Vec<Todo>, mode: InputMode) -> App {
        make_app_with_selection(todos, mode, 0)
    }

    fn make_app_with_selection(todos: Vec<Todo>, mode: InputMode, selected: usize) -> App {
        crate::app::isolate_test_storage();
        let mut list_state = ListState::default();
        let selected = if todos.is_empty() {
            list_state.select(None);
            0
        } else {
            let bounded = selected.min(todos.len() - 1);
            list_state.select(Some(bounded));
            bounded
        };

        App {
            todos,
            selected,
            pending_only: false,
            list_state,
            input_mode: mode,
            input_buffer: String::new(),
            input_cursor: 0,
            should_quit: false,
            last_modified: None,
            conflict_detected: false,
            show_detail: false,
            detail_scroll: 0,
            show_help: false,
            help_scroll: 0,
            save_error: None,
            load_failed: false,
            deleted_todo: None,
            status_message: None,
            needs_redraw: false,
            drag: None,
            list_area: Rect::default(),
        }
    }

    #[test]
    fn opening_input_or_detail_cancels_drag() {
        for key in ['a', 'e', 'v'] {
            let mut app = make_app(vec![Todo::test("a"), Todo::test("b")], InputMode::Normal);
            app.drag = Some(DragState {
                origin: 0,
                current: 1,
            });
            handle_key(
                &mut app,
                &KeyEvent::new(KeyCode::Char(key), KeyModifiers::NONE),
            );
            assert!(app.drag.is_none());
            handle_mouse(
                &mut app,
                &MouseEvent {
                    kind: MouseEventKind::Up(MouseButton::Left),
                    column: 5,
                    row: 2,
                    modifiers: KeyModifiers::NONE,
                },
            );
            handle_key(&mut app, &KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
            assert!(app.drag.is_none());
            assert_eq!(app.todos[0].text, "a");
            assert_eq!(app.input_mode, InputMode::Normal);
            assert!(!app.show_detail);
            #[cfg(feature = "watch")]
            assert!(app.reload_if_safe());
        }
    }

    #[test]
    fn filter_key_and_mouse_use_visible_rows() {
        let mut app = make_app(
            vec![
                Todo::test_full("hidden", true, false),
                Todo::test("a"),
                Todo::test_full("hidden2", true, false),
                Todo::test("b"),
            ],
            InputMode::Normal,
        );
        app.list_area = Rect::new(0, 0, 40, 5);
        let tab = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);
        app.conflict_detected = true;
        handle_key(&mut app, &tab);
        assert!(!app.pending_only);
        app.conflict_detected = false;
        handle_key(&mut app, &tab);
        let mut mouse = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 5,
            row: 2,
            modifiers: KeyModifiers::NONE,
        };
        handle_mouse(&mut app, &mouse);
        assert_eq!((app.selected, app.list_state.selected()), (3, Some(1)));
        mouse.kind = MouseEventKind::Drag(MouseButton::Left);
        mouse.row = 0;
        handle_mouse(&mut app, &mouse);
        assert_eq!(app.drag.unwrap().current, 1);
        mouse.kind = MouseEventKind::Up(MouseButton::Left);
        handle_mouse(&mut app, &mouse);
        assert_eq!(
            app.todos
                .iter()
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>(),
            ["hidden", "b", "hidden2", "a"]
        );
        assert_eq!((app.selected, app.list_state.selected()), (1, Some(0)));
        app.start_adding();
        handle_key(&mut app, &tab);
        assert!(app.pending_only);
    }

    #[test]
    fn help_modal_blocks_task_keys_and_mouse_until_closed() {
        for close in [KeyCode::Char('?'), KeyCode::Esc, KeyCode::Char('q')] {
            let mut app = make_app(
                vec![Todo::test("keep"), Todo::test("other")],
                InputMode::Normal,
            );
            app.list_area = Rect::new(0, 0, 40, 5);
            app.drag = Some(DragState {
                origin: 0,
                current: 1,
            });
            handle_key(
                &mut app,
                &KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE),
            );
            assert!(app.show_help);
            assert!(app.drag.is_none());
            for code in [
                KeyCode::Char('d'),
                KeyCode::Char('a'),
                KeyCode::Char('e'),
                KeyCode::Enter,
                KeyCode::Char('!'),
                KeyCode::Char('J'),
            ] {
                handle_key(&mut app, &KeyEvent::new(code, KeyModifiers::NONE));
            }
            handle_mouse(
                &mut app,
                &MouseEvent {
                    kind: MouseEventKind::ScrollDown,
                    column: 5,
                    row: 2,
                    modifiers: KeyModifiers::NONE,
                },
            );
            handle_mouse(
                &mut app,
                &MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column: 5,
                    row: 2,
                    modifiers: KeyModifiers::NONE,
                },
            );
            assert_eq!(app.todos.len(), 2);
            assert_eq!(app.todos[0].text, "keep");
            assert!(!app.todos[0].completed);
            assert!(!app.todos[0].important);
            assert_eq!(app.selected, 0);
            assert_eq!(app.input_mode, InputMode::Normal);
            assert!(app.drag.is_none());
            handle_key(&mut app, &KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
            assert_eq!(app.help_scroll, 1);
            assert_eq!(app.selected, 0);
            handle_key(&mut app, &KeyEvent::new(close, KeyModifiers::NONE));
            assert!(!app.show_help);
            assert!(!app.should_quit);
        }
    }

    #[test]
    fn detail_scroll_keys_preserve_tasks_and_reopening_resets_position() {
        for close in [KeyCode::Esc, KeyCode::Char('v'), KeyCode::Char('q')] {
            let mut app = make_app(
                vec![Todo::test("keep"), Todo::test("next")],
                InputMode::Normal,
            );
            let key = |app: &mut App, code| {
                handle_key(app, &KeyEvent::new(code, KeyModifiers::NONE));
            };
            key(&mut app, KeyCode::Char('v'));
            assert!(app.show_detail);
            for (code, expected) in [
                (KeyCode::Up, 0),
                (KeyCode::Down, 1),
                (KeyCode::Char('j'), 2),
                (KeyCode::Char('k'), 1),
                (KeyCode::End, u16::MAX),
                (KeyCode::Down, u16::MAX),
                (KeyCode::Home, 0),
            ] {
                app.needs_redraw = false;
                key(&mut app, code);
                assert_eq!(app.detail_scroll, expected);
                assert!(app.needs_redraw);
            }
            for code in [
                KeyCode::Char('d'),
                KeyCode::Char('a'),
                KeyCode::Char('e'),
                KeyCode::Enter,
                KeyCode::Char('!'),
                KeyCode::Char('J'),
                KeyCode::Tab,
            ] {
                key(&mut app, code);
            }
            assert_eq!(app.todos.len(), 2);
            assert_eq!(app.todos[0].text, "keep");
            assert!(!app.todos[0].completed);
            assert!(!app.todos[0].important);
            assert!(!app.pending_only);
            assert_eq!(app.selected, 0);
            assert_eq!(app.input_mode, InputMode::Normal);
            key(&mut app, KeyCode::End);
            key(&mut app, close);
            assert!(!app.show_detail);
            assert!(!app.should_quit);
            key(&mut app, KeyCode::Char('v'));
            assert!(app.show_detail);
            assert_eq!(app.detail_scroll, 0);
        }
    }

    #[test]
    fn question_mark_is_text_in_input_modes() {
        for mode in [InputMode::Adding, InputMode::Editing] {
            let mut app = make_app(vec![], mode);
            handle_key(
                &mut app,
                &KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE),
            );
            assert_eq!(app.input_buffer, "?");
            assert!(!app.show_help);
        }
    }

    #[test]
    fn undo_key_restores_deleted_task_only_in_normal_mode() {
        let mut app = make_app(vec![Todo::test("task")], InputMode::Normal);
        handle_key(
            &mut app,
            &KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
        );
        handle_key(
            &mut app,
            &KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE),
        );
        assert_eq!(app.todos.len(), 1);
        app.delete_selected();
        app.start_adding();
        handle_key(
            &mut app,
            &KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE),
        );
        assert!(app.todos.is_empty());
        assert_eq!(app.input_buffer, "u");
    }

    #[test]
    fn conflict_dialog_accepts_q_to_quit() {
        let mut app = make_app(vec![], InputMode::Normal);
        app.conflict_detected = true;

        let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        handle_key(&mut app, &key);

        assert!(app.should_quit);
    }

    #[test]
    fn conflict_dialog_accepts_esc_to_reload() {
        let mut app = make_app(vec![], InputMode::Normal);
        app.conflict_detected = true;

        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        handle_key(&mut app, &key);

        assert!(!app.conflict_detected);
    }

    #[test]
    fn conflict_dialog_accepts_r_to_reload() {
        let mut app = make_app(vec![], InputMode::Normal);
        app.conflict_detected = true;

        let key = KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE);
        handle_key(&mut app, &key);

        assert!(!app.conflict_detected);
    }

    #[test]
    fn ctrl_c_quits_from_adding_mode() {
        let mut app = make_app(vec![], InputMode::Adding);
        let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        handle_key(&mut app, &key);
        assert!(app.should_quit);
    }

    #[test]
    fn normal_mode_a_starts_adding() {
        let mut app = make_app(vec![], InputMode::Normal);
        let key = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.input_mode, InputMode::Adding);
    }

    #[test]
    fn adding_mode_char_updates_input_buffer() {
        let mut app = make_app(vec![], InputMode::Adding);
        let key = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.input_buffer, "x");
    }

    #[test]
    fn normal_mode_bang_with_empty_list_does_not_crash() {
        let mut app = make_app(vec![], InputMode::Normal);
        let key = KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert!(app.todos.is_empty());
        assert_eq!(app.input_mode, InputMode::Normal);
    }

    #[test]
    fn normal_mode_j_moves_down_with_tasks() {
        let mut app = make_app(
            vec![Todo::test("a"), Todo::test("b"), Todo::test("c")],
            InputMode::Normal,
        );
        let key = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn normal_mode_k_moves_up_with_tasks() {
        let mut app = make_app_with_selection(
            vec![Todo::test("a"), Todo::test("b"), Todo::test("c")],
            InputMode::Normal,
            2,
        );
        let key = KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn normal_mode_enter_on_empty_list_is_noop() {
        let mut app = make_app(vec![], InputMode::Normal);
        let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert!(app.todos.is_empty());
    }

    #[test]
    fn normal_mode_d_on_empty_list_is_noop() {
        let mut app = make_app(vec![], InputMode::Normal);
        let key = KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert!(app.todos.is_empty());
    }

    #[test]
    fn normal_mode_e_starts_editing() {
        let mut app = make_app(vec![Todo::test("task")], InputMode::Normal);
        let key = KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.input_mode, InputMode::Editing);
        assert_eq!(app.input_buffer, "task");
    }

    #[test]
    fn both_input_modes_support_cursor_editing_keys() {
        for mode in [InputMode::Adding, InputMode::Editing] {
            let mut app = make_app(vec![], mode);
            for code in [
                KeyCode::Char('日'),
                KeyCode::Char('本'),
                KeyCode::Char('語'),
                KeyCode::Home,
                KeyCode::Right,
                KeyCode::Delete,
                KeyCode::Char('英'),
                KeyCode::End,
                KeyCode::Left,
                KeyCode::Backspace,
            ] {
                handle_key(&mut app, &KeyEvent::new(code, KeyModifiers::NONE));
            }
            assert_eq!(app.input_buffer, "日語");
            assert_eq!(app.input_cursor, 3);
        }
    }

    #[test]
    fn editing_mode_char_updates_input_buffer() {
        let mut app = make_app(vec![Todo::test("task")], InputMode::Editing);
        app.input_buffer = "tas".to_string();
        app.input_end();
        let key = KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.input_buffer, "task");
    }

    #[test]
    fn editing_mode_backspace_removes_last_char() {
        let mut app = make_app(vec![Todo::test("task")], InputMode::Editing);
        app.input_buffer = "task".to_string();
        app.input_end();
        let key = KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.input_buffer, "tas");
    }

    #[test]
    fn editing_mode_esc_cancels() {
        let mut app = make_app(vec![Todo::test("task")], InputMode::Editing);
        app.input_buffer = "changed".to_string();
        let key = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.todos[0].text, "task");
    }

    #[test]
    fn editing_mode_enter_confirms() {
        let mut app = make_app(vec![Todo::test("old")], InputMode::Editing);
        app.input_buffer = "new".to_string();
        let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.todos[0].text, "new");
    }

    #[test]
    fn adding_mode_enter_with_blank_input_does_not_add_task() {
        let mut app = make_app(vec![], InputMode::Adding);
        app.input_buffer = "   ".to_string();
        let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        handle_key(&mut app, &key);
        assert!(app.todos.is_empty());
        assert_eq!(app.input_mode, InputMode::Normal);
    }

    #[test]
    fn shift_j_moves_task_down() {
        let mut app = make_app(
            vec![Todo::test("a"), Todo::test("b"), Todo::test("c")],
            InputMode::Normal,
        );
        let key = KeyEvent::new(KeyCode::Char('J'), KeyModifiers::SHIFT);
        handle_key(&mut app, &key);
        assert_eq!(app.todos[0].text, "b");
        assert_eq!(app.todos[1].text, "a");
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn shift_k_moves_task_up() {
        let mut app = make_app_with_selection(
            vec![Todo::test("a"), Todo::test("b"), Todo::test("c")],
            InputMode::Normal,
            2,
        );
        let key = KeyEvent::new(KeyCode::Char('K'), KeyModifiers::SHIFT);
        handle_key(&mut app, &key);
        assert_eq!(app.todos[1].text, "c");
        assert_eq!(app.todos[2].text, "b");
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn handle_mouse_scroll_down_moves_selection() {
        let mut app = make_app(vec![Todo::test("a"), Todo::test("b")], InputMode::Normal);
        let mouse = MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::NONE,
        };
        handle_mouse(&mut app, &mouse);
        assert_eq!(app.selected, 1);
    }

    #[test]
    fn handle_mouse_scroll_up_moves_selection() {
        let mut app =
            make_app_with_selection(vec![Todo::test("a"), Todo::test("b")], InputMode::Normal, 1);
        let mouse = MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::NONE,
        };
        handle_mouse(&mut app, &mouse);
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn handle_mouse_click_selects_task() {
        let mut app = make_app(
            vec![Todo::test("a"), Todo::test("b"), Todo::test("c")],
            InputMode::Normal,
        );
        app.list_area = Rect::new(0, 0, 40, 5);
        let mouse = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 5,
            row: 2, // content_start=1, so row 2 = index 1
            modifiers: KeyModifiers::NONE,
        };
        handle_mouse(&mut app, &mouse);
        assert_eq!(app.selected, 1);
        assert!(app.drag.is_some());
    }

    #[test]
    fn handle_mouse_ignored_in_adding_mode() {
        let mut app = make_app(vec![Todo::test("a"), Todo::test("b")], InputMode::Adding);
        app.list_area = Rect::new(0, 0, 40, 5);
        let mouse = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 5,
            row: 1,
            modifiers: KeyModifiers::NONE,
        };
        handle_mouse(&mut app, &mouse);
        assert_eq!(app.selected, 0);
        assert!(app.drag.is_none());
    }
    #[test]
    fn control_shortcuts_do_not_insert_or_delete_tasks() {
        let mut app = make_app(vec![Todo::test("keep")], InputMode::Normal);
        handle_key(
            &mut app,
            &KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL),
        );
        assert_eq!(app.todos.len(), 1);
        app.start_adding();
        handle_key(
            &mut app,
            &KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
        );
        assert!(app.input_buffer.is_empty());
    }
}
