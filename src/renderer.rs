use ratatui::{
    Frame,
    layout::{Layout, Margin, Rect},
    macros::{horizontal, vertical},
    style::Stylize,
    text::{Line, Span},
    widgets::{Bar, BarChart, Block, Paragraph},
};

pub struct Renderer {
    top10: [(u32, u32); 10],
    top3_mult: u32,
}

impl Renderer {
    pub fn empty() -> Renderer {
        Renderer {
            top10: [(0, 0); 10],
            top3_mult: 0,
        }
    }

    pub fn new(top10: [(u32, u32); 10], top3_mult: u32) -> Renderer {
        Renderer {
            top10: top10,
            top3_mult: top3_mult,
        }
    }

    /// main render function that renders all widgets
    // TODO: reactability(?) for smaller terminals
    pub fn render(&self, frame: &mut Frame) {
        let vertical: Layout = vertical![==10, *=1, ==3, ==10];
        let horizontal: Layout = horizontal![==40, *=1, ==40];
        let [left, center, right] = frame.area().layout(&horizontal);
        let [top, main_content, result_strip, bottom] = center.layout(&vertical);

        // Main block creation
        let content_block = self.create_main_block();

        // content_area contains everything, put everything in it
        let content_area: Rect = content_block.inner(main_content);

        frame.render_widget(content_block, main_content);
        self.render_graph(frame, content_area);
        self.render_result_strip(frame, result_strip);
    }

    fn create_main_block(&self) -> Block {
        let title: Line = Line::from_iter([Span::from(" AOC26 - Day 1 ")]).centered();
        Block::bordered().title(title)
    }

    fn render_graph(&self, frame: &mut Frame, content_area: Rect) {
        let padded_content: Rect = content_area.inner(Margin::new(10, 5));

        let bar_list: [Bar; 10] = self
            .top10
            .map(|(value, amount)| -> Bar { Bar::with_label(value.to_string(), amount.into()) });

        frame.render_widget(BarChart::new(bar_list), padded_content);
    }

    /// Renders the little "status bar" at the bottom that shows the result
    fn render_result_strip(&self, frame: &mut Frame, result_strip: Rect) {
        let result_label: Line = Line::from_iter([
            Span::from(" Top 3 multiplied : "),
            Span::from(self.top3_mult.to_string()).bold(),
        ]);

        let result_block: Block = Block::bordered();
        let result_block_area: Rect = result_block.inner(result_strip);

        frame.render_widget(result_block, result_strip);
        frame.render_widget(result_label, result_block_area);
    }
}
