use std::{io::Error, num::ParseIntError, str::FromStr, string::ParseError};

use crate::base::{ResolveDay, get_lines_from_file};

pub struct Day5 {}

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
        for line in lines {
            if line == "" {
                break;
            }
            match line.parse() {
                Ok(range) => ranges.push(range),
                Err(e) => panic!("impossible de parser {} avec erreur {}", line, e),
            }
        }
        let mut sum_of_range = Vec::new();
        for range in ranges{
            sum_of_range.extend(range.get_vec());
        }
        panic!("attttttttttttttttt");
        sum_of_range.sort();
        sum_of_range.dedup();
        println!("{:?}",sum_of_range);
        
        Ok(sum_of_range.len().to_string())
    }
}
