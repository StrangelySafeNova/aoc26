use crate::days::{
    Day::{self, One},
    DayOne,
};
use ratatui::{
    Frame,
    layout::{Layout, Margin, Rect},
    macros::{horizontal, vertical},
    style::Stylize,
    text::{Line, Span},
    widgets::{Bar, BarChart, Block},
};

pub struct Renderer {
    day: Day,
}

impl Renderer {
    pub fn new(day: Day) -> Renderer {
        Renderer { day: day }
    }

    /// main render function that renders the app, depending on the day selected
    // TODO: reactability(?) for smaller terminals
    pub fn render(&self, frame: &mut Frame) {
        match &self.day {
            One(data) => self.render_day_one(frame, &data),
            _ => (),
        };
    }

    /// Renders the day 1 challenge
    fn render_day_one(&self, frame: &mut Frame, data: &DayOne) {
        let vertical: Layout = vertical![==10, *=1, ==3, ==10];
        let horizontal: Layout = horizontal![==40, *=1, ==40];
        let [_left, center, _right] = frame.area().layout(&horizontal);
        let [_top, main_content, result_strip, _bottom] = center.layout(&vertical);

        // Main block creation
        let content_block = self.create_main_block();

        // content_area contains everything, put everything in it
        let content_area: Rect = content_block.inner(main_content);

        frame.render_widget(content_block, main_content);
        self.render_graph(frame, content_area, data);
        self.render_result_strip(frame, result_strip, data);
    }

    fn create_main_block(&self) -> Block<'_> {
        let title: Line = Line::from_iter([Span::from(" AOC26 - Day 1 ")]).centered();
        Block::bordered().title(title)
    }

    /// Renders the main graph
    ///
    /// DayOne instead of an array to not accidentally use the function in
    ///     another context
    fn render_graph(&self, frame: &mut Frame, content_area: Rect, data: &DayOne) {
        let padded_content: Rect = content_area.inner(Margin::new(10, 5));

        let bar_list: [Bar; 10] = data
            .top10
            .map(|(value, amount)| -> Bar { Bar::with_label(value.to_string(), amount.into()) });

        frame.render_widget(BarChart::new(bar_list), padded_content);
    }

    /// Renders the little "status bar" at the bottom that shows the result
    ///
    /// DayOne instead of String or u32 to not accidentally use the function in
    ///     another context
    fn render_result_strip(&self, frame: &mut Frame, result_strip: Rect, data: &DayOne) {
        let result_label: Line = Line::from_iter([
            Span::from(" Top 3 multiplied : "),
            Span::from(data.top3_mult.to_string()).bold(),
        ]);

        let result_block: Block = Block::bordered();
        let result_block_area: Rect = result_block.inner(result_strip);

        frame.render_widget(result_block, result_strip);
        frame.render_widget(result_label, result_block_area);
    }
}
