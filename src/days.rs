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
}

impl DayOne {
    pub fn new(top10: [(u32, u32); 10], top3_mult: u32) -> DayOne {
        DayOne {
            top10: top10,
            top3_mult: top3_mult,
        }
    }
}
