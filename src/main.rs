use std::rc::Rc;

use color_eyre::Result;
use crossterm::event::{self, Event};
use ratatui::{
    self,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style, Stylize},
    widgets::{Block, Borders, List, ListDirection, ListState, Paragraph},
    DefaultTerminal, Frame,
};

fn render_top_layer(frame: &mut Frame, outer_layout: &Rc<[Rect]>) {
    let top_layer = Layout::default()
        .margin(0)
        .constraints(vec![Constraint::Fill(1)])
        .split(outer_layout[0]);
    frame.render_widget(
        Paragraph::new("Enjoy reading your books in the terminal!").block(
            Block::new()
                .title("Bookreader-rs")
                .bold()
                .fg(Color::Red)
                .borders(Borders::ALL),
        ),
        top_layer[0],
    );
}

fn render_middle_layer(frame: &mut Frame, outer_layout: &Rc<[Rect]>) {
    let middle_layout = Layout::default()
        .direction(Direction::Horizontal)
        .margin(0)
        .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(outer_layout[1]);

    let mut state = ListState::default();
    let items = ["book 1", "book 2", "book 3", "book 4", "book 5"];
    frame.render_stateful_widget(
        List::new(items)
            .block(
                Block::new()
                    .title("Book List")
                    .bold()
                    .fg(Color::Blue)
                    .borders(Borders::ALL),
            )
            .highlight_style(Style::new().reversed())
            .highlight_symbol(">>")
            .repeat_highlight_symbol(true)
            .direction(ListDirection::TopToBottom),
        middle_layout[0],
        &mut state,
    );
    // frame.render_widget(
    //     Paragraph::new("").block(
    //         Block::new()
    //             .title("Book list")
    //             .bold()
    //             .fg(Color::Blue)
    //             .borders(Borders::ALL),
    //     ),
    //     middle_layout[0],
    // );
    frame.render_widget(
        Paragraph::new("").block(
            Block::new()
                .title("Preview")
                .bold()
                .fg(Color::Blue)
                .borders(Borders::ALL),
        ),
        middle_layout[1],
    );
}

fn render_bottom_layer(frame: &mut Frame, outer_layout: &Rc<[Rect]>) {
    let bottom_layer = Layout::default()
        .margin(0)
        .constraints(vec![Constraint::Fill(1)])
        .split(outer_layout[2]);
    frame.render_widget(
        Paragraph::new("(q)uit").block(
            Block::new()
                .title("Key binds")
                .bold()
                .fg(Color::Red)
                .borders(Borders::ALL),
        ),
        bottom_layer[0],
    );
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(render)?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Char(c) => {
                    if c == 'q' {
                        break Ok(());
                    }
                }

                _ => {}
            }
        }
    }
}

fn render(frame: &mut Frame) {
    let outer_layout = Layout::default()
        .direction(Direction::Vertical)
        .margin(0)
        .constraints(vec![
            Constraint::Fill(1),
            Constraint::Percentage(85),
            Constraint::Fill(1),
        ])
        .split(frame.area());

    render_top_layer(frame, &outer_layout);
    render_middle_layer(frame, &outer_layout);
    render_bottom_layer(frame, &outer_layout);
}
