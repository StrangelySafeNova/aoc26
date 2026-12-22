use crate::{
    Renderer,
    days::{Day, DayOne},
};
use crossterm::event::poll;
use ratatui::DefaultTerminal;
use std::{collections::HashMap, fs, io, time::Duration};

pub struct App {}

impl App {
    pub fn new() -> App {
        App {}
    }

    pub fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut renderer: Renderer = App::mock_data();
        let num_list: Vec<u32> = App::file_to_vec_u32(String::from("inputs/1.txt"));
        let mut done_list: HashMap<u32, u32> = HashMap::new();

        let mut top10: [(u32, u32); 10];
        let mut top3_mult: u32;

        let mut i: usize = 0;
        let mut done: bool = false;

        loop {

            terminal.draw(|frame| renderer.render(frame))?;

            if !done {
                App::add_number(&mut done_list, num_list[i]);
                top10 = App::list_to_top10(&done_list);
                top3_mult = top10[0].0 * top10[1].0 * top10[2].0;

                i += 1;
                if i >= num_list.len() {
                    done = true
                };

                renderer
                    .set_day(Day::One(DayOne::new(top10, top3_mult, i, num_list.len(), done)))
                    .expect("Wrong day chosen, (logic and renderer mismatch?)");

                if poll(Duration::from_micros(1))? {
                    if crossterm::event::read()?.is_key_press() {
                        break Ok(());
                    }
                }
            } else {
                // Once the program is done, we lock it
                if crossterm::event::read()?.is_key_press() {
                    break Ok(());
                }
            }
        }
    }

    fn mock_data() -> Renderer {
        let top10: [(u32, u32); 10] = [(0, 0); 10];
        let top3_mult: u32 = top10[0].0 * top10[1].0 * top10[2].0;

        Renderer::new(Day::One(DayOne::new(top10, top3_mult, 0, 0, false)))
    }

    /// Reads the file from the specified path, parses it, and returns it
    fn file_to_vec_u32(path: String) -> Vec<u32> {
        let read_result: io::Result<String> = fs::read_to_string(path);

        let string_list = match read_result {
            Ok(file_string) => file_string,
            Err(e) => panic!("{}", e), // Don't panic!
        };

        string_list
            .trim()
            .split("\n")
            .map(|string_num| -> u32 {
                string_num
                    .trim()
                    .parse()
                    .unwrap_or_else(|e| panic!("Failed to parse file at num {string_num}: {e}"))
            })
            .collect()
    }

    fn add_number(list: &mut HashMap<u32, u32>, new: u32) {
        match list.get(&new) {
            Some(amount) => list.insert(new, *amount + 1),
            None => list.insert(new, 1),
        };
    }

    fn list_to_top10(list: &HashMap<u32, u32>) -> [(u32, u32); 10] {
        // from https://www.dotnetperls.com/convert-hashmap-vec-rust
        let mut ordered_list: Vec<(u32, u32)> = Vec::from_iter(list.iter().map(|(&a, &b)| (a, b)));

        ordered_list.sort_by_key(|&(_, amount)| amount);
        ordered_list.reverse();

        if ordered_list.len() < 10 {
            for _ in 0..(10 - ordered_list.len()) {
                ordered_list.push((0, 0));
            }
        } else if ordered_list.len() > 10 {
            ordered_list.splice(10.., vec![]);
        }

        ordered_list
            .try_into()
            .expect("Problem converting vector to array (incorrect len?)")
    }
}
