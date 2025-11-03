#![feature(unwrap_infallible)]
use std::fmt::format;

use anyhow::Error;
use anyhow::Result;
use ratatui::prelude::*;
use ratatui::widgets::*;
use text::ToLine;
use text::ToText;
mod tui;
fn main() {
    let mut term = tui::init().unwrap();
    let mut app = App::default();
    loop {
        let returned = app.run(&mut term);
        if returned.is_err() {
            app.errorstate = true;
            app.error = returned.err()
        }
    }
}
#[derive(Default)]
struct App {
    tab_index: usize,
    errorstate: bool,
    error: Option<Error>,
}
impl App {
    fn render_selecttab(&self, area: Rect, buf: &mut Buffer) {
        todo!()
    }
    fn render_playtab(&self, area: Rect, buf: &mut Buffer) {
        let horiz = Layout::horizontal([Constraint::Percentage(100), Constraint::Length(1)]);
        let [playing, line] = horiz.areas(area);
        Block::new().render(playing, buf);
        LineGauge::default()
            .ratio(0.75)
            .label(format!("2:32/1:10"))
            .render(line, buf);
    }
    fn render_listtab(&self, area: Rect, buf: &mut Buffer) {
        Widget::render(List::new(vec!["1212", "213134", "32345234"]), area, buf)
    }
    fn render_volumetab(&self, area: Rect, buf: &mut Buffer) {
        BarChart::default().data(&[("vol", 7)]).render(area, buf);
    }
    fn render_error(&self, area: Rect, buf: &mut Buffer) {
        let popup_area = tui::centered_rect(90, 90, area);
        Clear.render(popup_area, buf);
        Text::from(self.error.as_ref().unwrap().to_text()).render(popup_area, buf);
    }
}
impl Widget for &App {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // let vertical = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]);
        // let [tab, inner] = vertical.areas(area);
        // self.render_tab(tab, buf);
        self.render_selecttab(area, buf)
    }
}
impl App {
    fn run(&mut self, terminal: &mut Terminal<impl Backend>) -> Result<()> {
        self.draw(terminal)?;
        self.handle_events()?;
        Ok(())
    }
    fn draw(&self, terminal: &mut Terminal<impl Backend>) -> Result<()> {
        terminal.draw(|frame| frame.render_widget(self, frame.area()))?;
        Ok(())
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
