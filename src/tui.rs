use std::io;
use std::sync::mpsc;
use std::time::Duration;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use crate::app::{App, InputMode};
use crate::storage;
use crate::ui;
use crate::watcher::{self, WatcherEvent};

pub fn run() -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    result
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> anyhow::Result<()> {
    let mut app = App::new();

    let (tx, rx) = mpsc::channel();
    let storage_path = storage::get_storage_path();

    let _debouncer = watcher::start_watcher(&storage_path, tx)?;

    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(&mut app, key.code);
                }
            }
        }

        while let Ok(WatcherEvent::FileChanged) = rx.try_recv() {
            app.reload();
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode) {
    // 競合ダイアログが表示されている場合は専用の入力処理
    if app.conflict_detected {
        match code {
            KeyCode::Char('l') => app.resolve_conflict_keep_local(),
            KeyCode::Char('r') => app.resolve_conflict_reload(),
            _ => {}
        }
        return;
    }

    match app.input_mode {
        InputMode::Normal => match code {
            KeyCode::Char('q') => app.quit(),
            KeyCode::Char('j') | KeyCode::Down => app.move_down(),
            KeyCode::Char('k') | KeyCode::Up => app.move_up(),
            KeyCode::Char('a') => app.start_adding(),
            KeyCode::Char('d') => app.delete_selected(),
            KeyCode::Enter | KeyCode::Char(' ') => app.toggle_selected(),
            _ => {}
        },
        InputMode::Adding => match code {
            KeyCode::Enter => app.confirm_adding(),
            KeyCode::Esc => app.cancel_adding(),
            KeyCode::Backspace => app.input_backspace(),
            KeyCode::Char(c) => app.input_char(c),
            _ => {}
        },
    }
}
