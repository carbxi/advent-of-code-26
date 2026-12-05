#[derive(Clone, Debug)]
pub enum DataPoint {
    Illegible,
    Character(char),
}

impl DataPoint {
    pub fn is_illegible(&self) -> bool {
        matches!(self, DataPoint::Illegible)
    }
}

impl PartialEq for DataPoint {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (DataPoint::Character(a), DataPoint::Character(b)) => a == b,
            _ => true,
        }
    }
}

pub struct Barcode(Vec<DataPoint>);

impl Barcode {
    pub fn from_string(str: &str) -> Self {
        Barcode(
            str.chars()
                .map(|c| {
                    if c == '?' {
                        DataPoint::Illegible
                    } else {
                        DataPoint::Character(c)
                    }
                })
                .collect(),
        )
    }

    //The cloning here sucks
    pub fn check(&self, prefix: &[DataPoint]) -> bool {
        let mut copy = prefix.to_owned();
        for (i, x) in self.0.iter().enumerate() {
            let index = i % copy.len();
            if !copy[index].eq(x) {
                return false;
            }
            if copy[index].is_illegible() {
                copy[index] = x.clone();
            }
        }
        true
    }

    //The cloning here sucks
    //I think knuth had an algorithm that could make this O(n)
    pub fn find_shortest_prefix_length(&self) -> i32 {
        let mut prefix: Vec<DataPoint> = vec![];
        for i in 0..self.0.len() {
            prefix.push(self.0[i].clone());
            if self.check(&prefix) {
                return prefix.len() as i32;
            }
        }
        self.0.len() as i32 //Covered by the for loop already
    }
}
