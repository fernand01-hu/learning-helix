use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::{prelude::*, widgets::*};
use std::io::{stdout, Result};

mod github;
mod engine;
use engine::{GameState, Mode};

#[tokio::main]
async fn main() -> Result<()> {
    // Setup Terminal
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // Load initial code
    let snippet = github::fetch_random_snippet().await;
    let mut state = GameState::new(snippet.code, true);

    loop {
        terminal.draw(|f| ui(f, &state))?;

        if let Event::Key(key) = event::read()? {
            match state.mode {
                Mode::Normal => match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char(c) => state.handle_helix_nav(c),
                    _ => {}
                },
                Mode::Insert => match key.code {
                    KeyCode::Esc => state.mode = Mode::Normal,
                    KeyCode::Backspace => { state.user_input.pop(); }
                    KeyCode::Char(c) => {
                        state.user_input.push(c);
                        if state.user_input == state.target_code {
                            // Win condition! 
                            break; 
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // Cleanup
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

fn ui(f: &mut Frame, state: &GameState) {
    let area = f.size();
    let chunks = Layout::default()
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    // Status Bar
    let mode_str = match state.mode {
        Mode::Normal => " NORMAL (h/l to move, i to insert) ",
        Mode::Insert => " INSERT (Esc to exit) ",
    };
    let header = Paragraph::new(mode_str)
        .block(Block::default().borders(Borders::ALL).title(" HELIX TYPER v1.0 "))
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(header, chunks[0]);

    // Typing Area
    let mut display = Vec::new();
    let target_chars: Vec<char> = state.target_code.chars().collect();
    let input_chars: Vec<char> = state.user_input.chars().collect();

    for (i, &c) in target_chars.iter().enumerate() {
        let style = if i < input_chars.len() {
            if input_chars[i] == c { Style::default().fg(Color::Green) }
            else { Style::default().fg(Color::Red).bg(Color::Black) }
        } else if i == state.cursor_pos && matches!(state.mode, Mode::Normal) {
            Style::default().bg(Color::White).fg(Color::Black) // Helix Cursor
        } else {
            Style::default().fg(Color::DarkGray)
        };
        display.push(Span::styled(c.to_string(), style));
    }

    f.render_widget(
        Paragraph::new(Line::from(display)).block(Block::default().borders(Borders::ALL)),
        chunks[1]
    );
}
