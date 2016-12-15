use std::str::FromStr;
#[macro_use] extern crate lazy_static;
extern crate regex;

use regex::Regex;

#[derive(Debug,PartialEq,Eq)]
struct Room {
    letters: String,
    sector_id: i32,
    checksum: String,
}

impl FromStr for Room {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        lazy_static! {
            static ref RE: Regex =
                Regex::new("([a-z-]+)([0-9]+)\\[([a-z]{5})\\]").unwrap();
        }
        let caps = RE.captures(s).unwrap();
        let sector_id : i32 = caps.at(2).unwrap().parse().unwrap();
        Ok(Room{
            letters: caps.at(1).unwrap().to_string(), 
            sector_id: sector_id, 
            checksum: caps.at(3).unwrap().to_string()})
    }
}

fn main() {
    println!("Hello, world!");
}

#[test]
fn test_from_str() {
    assert_eq!(Room{letters: "aaaaa-bbb-z-y-x-".to_string(), sector_id: 123, checksum: "abxyz".to_string()},
               "aaaaa-bbb-z-y-x-123[abxyz]".parse().unwrap());
}
