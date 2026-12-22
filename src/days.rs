pub enum Day {
    One(DayOne),
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
}

pub struct DayOne {
    pub top10: [(u32, u32); 10],
    pub top3_mult: u32,
    pub progress: usize,
    pub total: usize,
    pub finished: bool,
}

impl DayOne {
    pub fn new(
        top10: [(u32, u32); 10],
        top3_mult: u32,
        progress: usize,
        total: usize,
        finished: bool,
    ) -> DayOne {
        DayOne {
            top10: top10,
            top3_mult: top3_mult,
            progress: progress,
            total: total,
            finished: finished,
        }
    }

    pub fn default() -> DayOne {
        DayOne {
            top10: [(0, 0); 10],
            top3_mult: 0,
            progress: 0,
            total: 0,
            finished: false,
        }
    }
}
