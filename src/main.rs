
use std::io;

use ratatui::{
    layout::{Constraint, Layout, Rect}, 
    prelude::Stylize, 
    style::{Color, Style}, 
    symbols::border, 
    text::Line, 
    widgets::{Block, Gauge, Widget},
    DefaultTerminal, 
    Frame
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};

fn main() -> io::Result<()> {
    // initialize the terminal
    // sets terminal into "raw mode"
    let mut terminal = ratatui::init();

    // set up struct that keeps track of the App state
    let mut app = App { 
        exit: false,
        progress_bar_color: Color::Yellow
    };

    let app_result = app.run(&mut terminal);

    // restore ratatui
    ratatui::restore();

    // return app Result
    app_result
}

pub struct App {
    exit: bool,
    progress_bar_color: Color,
}

impl App {
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            // specify key press event
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('c') => 
                if self.progress_bar_color == Color::Green{
                    self.progress_bar_color = Color::Yellow;
                } else {
                    self.progress_bar_color= Color::Green;
                }
            _ => {}
        }
    }

    // helper function that sets exit to true
    fn exit(&mut self){
        self.exit = true;
    }
}    

impl Widget for &App {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
        where Self: Sized {
            // create the layout
            let vertical_layout = Layout::vertical([Constraint::Percentage(20), Constraint::Percentage(20)]);
            let [title_area, gauge_area] = vertical_layout.areas(area);
        
            // Render a title in the top of the layout
            Line::from("Process overview").bold().render(title_area, buf);

            // create instruction display
            let instructions = Line::from(vec![
                " Change color ".into(), 
                "<C>".blue().bold(),
                " Quit ".into(),
                "<Q>".blue().bold()
            ])
            .centered();

            // create a block for the progress bar to occupy
            let block = Block::bordered()
                .title(Line::from(" Background Processes "))
                .title_bottom(instructions)
                .border_set(border::THICK);
            
            // declare the progress bar
            let progress_bar = Gauge::default()
                .gauge_style(Style::default().fg(self.progress_bar_color))
                .block(block)
                .label("Process 1: 50%".to_string())
                .ratio(0.5);

            // actually render the progress bar
            progress_bar.render(
                Rect {
                x: gauge_area.left(),
                y: gauge_area.top(),
                width: gauge_area.width,
                height: 3,}, // 3 lines as in lines in terminal
                buf);     
    }
}
