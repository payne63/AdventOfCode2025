use std::{io::Error, num::ParseIntError, str::FromStr, string::ParseError};

use crate::base::{ResolveDay, get_lines_from_file};

pub struct Day5 {}

#[derive(Debug, Clone, Copy)]
struct Range {
    from: usize,
    to: usize,
}
impl Range {
    fn is_inside(&self, val: usize) -> bool {
        val >= self.from && val <= self.to
    }
    fn get_vec(&self) -> Vec<usize> {
        (self.from..=self.to).collect()
    }
    fn overlap(&self, range: Range) -> Option<Range> {
        if self.is_inside(range.from) {
            if !self.is_inside(range.to) {
                return Some(Range {
                    from: self.from,
                    to: range.to,
                });
            }
        } else if self.is_inside(range.to) {
            if !self.is_inside(range.from) {
                return Some(Range {
                    from: range.from,
                    to: self.from,
                });
            }
        }
        None
    }
}

impl FromStr for Range {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split: Vec<&str> = s.split("-").collect();
        Ok(Range {
            from: split[0].parse()?,
            to: split[1].parse()?,
        })
    }
}

impl ResolveDay for Day5 {
    fn resolve_part1(&self, file_name: &String) -> Result<String, std::io::Error> {
        let lines = get_lines_from_file(file_name)?;
        let mut read_range = true;
        let mut ranges: Vec<Range> = Vec::new();
        let mut ingredient_ids: Vec<usize> = Vec::new();
        for line in lines {
            if line == "" {
                read_range = false;
                continue;
            }
            if read_range {
                match line.parse() {
                    Ok(range) => ranges.push(range),
                    Err(e) => panic!("impossible de parser {} avec erreur {}", line, e),
                }
            } else {
                ingredient_ids.push(line.parse().unwrap());
            }
        }
        let mut sum_of_fresh = 0usize;
        for ingredient in ingredient_ids {
            for range in ranges.iter() {
                if range.is_inside(ingredient) {
                    sum_of_fresh += 1;
                    break;
                }
            }
        }
        Ok(sum_of_fresh.to_string())
    }

    fn resolve_part2(&self, file_name: &String) -> Result<String, std::io::Error> {
        let lines = get_lines_from_file(file_name)?;
        let mut ranges: Vec<Range> = Vec::new();
        let mut new_ranges: Vec<Range> = Vec::new();
        for line in lines {
            if line == "" {
                break;
            }
            match line.parse::<Range>() {
                Ok(range) => {
                    if ranges.is_empty() {
                        ranges.push(range);
                        continue;
                    }

                    for r in ranges.drain(..) {
                        match r.overlap(range) {
                            Some(range) => new_ranges.push(range),
                            None => {
                                new_ranges.push(r);
                                new_ranges.push(range);
                            }
                        }
                    }
                    ranges.append(&mut new_ranges);
                }
                Err(e) => panic!("impossible de parser {} avec erreur {}", line, e),
            }
        }
        println!("{:#?}", ranges);

        Ok(ranges.len().to_string())
    }
}
