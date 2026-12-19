use crossterm::event::KeyCode;
use eyre::Result;
use ratatui::{
    DefaultTerminal, Frame,
    widgets::{Paragraph, Wrap},
};

pub struct MarkdownScreen {
    markdown: String,
    scroll_offset: u16,
}

impl MarkdownScreen {
    pub fn new(markdown: String) -> Self {
        Self {
            markdown,
            scroll_offset: 0,
        }
    }

    pub fn display(&mut self) -> Result<()> {
        let mut terminal = ratatui::init();
        self.main_loop(&mut terminal)?;
        ratatui::restore();
        Ok(())
    }

    fn main_loop(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        loop {
            terminal.draw(|f| self.draw(f))?;
            #[allow(clippy::collapsible_if)]
            if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                if self.handle_key(key) {
                    break;
                }
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, key: crossterm::event::KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                return true;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.scroll_offset += 1;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.scroll_offset = self.scroll_offset.saturating_sub(1);
            }

            _ => {}
        }
        false
    }

    fn draw(&self, f: &mut Frame<'_>) {
        let text = tui_markdown::from_str(&self.markdown);
        let paragraph = Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .scroll((self.scroll_offset, 0));

        f.render_widget(paragraph, f.area());
    }
}
