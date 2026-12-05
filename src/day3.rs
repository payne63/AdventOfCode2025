use std::{default, io::{Error, ErrorKind}, path::Display};
use crate::base::{ ResolveDay, get_lines_from_file};
pub struct Day3 {}

#[derive(default::Default, Debug)]
struct Best{
    val : usize,
    index : usize
}

// struct Bests{
//     val : Vec<usize>,
//     index : Vec<usize>
// }

impl ResolveDay for Day3 {
    fn resolve_part1(&self, file_name: &String) -> Result<String, Error> {
        let lines = get_lines_from_file(file_name)?;
        let mut best_batterys : Vec<usize> = Vec::new();
        for line in lines{
            let slice: Vec<char> = line.chars().take(line.len()-1).collect();
            let mut i:usize = 0;
            let mut best = Best::default();
            while i < slice.len(){
                let next = slice[i].to_digit(10).expect("conversion impossible") as usize;
                if next > best.val {
                    best.val = next ;
                    best.index = i;
                }
                i+=1;       
            }
            let slice : Vec<char> = line.chars().skip(best.index+1).collect();
            let mut i:usize = 0;
            let mut best2 = Best::default();
            while i < slice.len(){
                let next = slice[i].to_digit(10).expect("conversion impossible") as usize;
                if next > best2.val {
                    best2.val = next ;
                    best2.index = i;
                }
                i+=1;       
            }
            best_batterys.push(best.val*10 + best2.val);
        }
        let result = best_batterys.iter().fold(0, |x,y| {x+y});
        
        println!("best batterys : {:#?}",best_batterys);
        Ok(result.to_string())
    }

    fn resolve_part2(&self, file_name: &String) -> Result<String, Error> {
        let lines = get_lines_from_file(file_name)?;
        let mut best_batterys : Vec<usize> = Vec::new();
        for line in lines{
            let max_digit = 12;
            let mut actual_digit :usize = 1;
            let mut actual_pos : usize =0;
            let mut bests : Vec<Best> = Vec::new();
            while actual_digit <= max_digit{
                let slice: Vec<char> = line.chars().skip(actual_pos).take(line.len()-actual_pos-max_digit+actual_digit-1).collect();
                println!("slice {:?} with skip {} take {} actual_pos {} actual digit {}",
                    slice, actual_pos,line.len()-actual_pos-max_digit+actual_digit-1, actual_pos,actual_digit);
                let s :&str = &line[actual_pos..line.len()];
                let mut best = Best::default();
                let mut i:usize = 0;
                while i < slice.len(){
                    let next = slice[i].to_digit(10).expect("conversion impossible") as usize;
                    if next > best.val {
                        best.val = next ;
                        best.index = i+actual_pos;
                    }
                    i+=1;       
                }
                actual_pos = best.index+1;
                actual_digit +=1;
                println!("best : {:?}", best);
                bests.push(best);
            }
            let val = bests.iter()
                .enumerate()
                .fold(0, |mut acc, (index, value)|{
                    acc += 10usize.pow((max_digit -index-1) as u32) *value.val;
                    acc
                    });
            println!("fold version is :{:?}",val);
            best_batterys.push(val);
        }
        let result = best_batterys.iter().fold(0, |x,y| {x+y});
        
        println!("best batterys : {:#?}",best_batterys);
        Ok(result.to_string())
    }
}
