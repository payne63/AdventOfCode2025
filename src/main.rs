use crate::base::{ResolveDay, get_file_path};
// use crate::day1::Day1;
// use crate::day2::Day2;
// use crate::day3::Day3;
// use crate::day4::Day4;
// use crate::day5::Day5;
use crate::day6::Day6;
use crate::day7::Day7;
use std::io::Error;
// use std::result;

mod base;
// mod day1;
// mod day2;
// mod day3;
// mod day4;
// mod day5;
mod day6;
mod day7;

fn main() {
    match resolve_day(){
        Ok(_) => println!("success"),
        Err(error) => println!("erreur -> {}",error),
    }
}

fn resolve_day() -> Result<(), Error> {
    // let day = Day1{};
    // match day.resolve_part1(&get_file_path("Day1", None)?) {
    //     Ok(result) => println!("le resultat Day1 part1 est {result}"),
    //     Err(error) => println!("erreur -> {}",error),
    // }
    // match day.resolve_part2(&get_file_path("Day1",None)?) {
    //     Ok(result) => println!("le resultat Day1 part2 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    // let day2 = Day2{};
    // match day2.resolve_part1(&get_file_path("Day2", None)?) {
    //     Ok(result) => println!("le resultat Day2 part1 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    // match day2.resolve_part2(&get_file_path("Day2", Some(true))?) {
    //     Ok(result) => println!("le resultat Day2 part2 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    // let day3 = Day3{};
    // match day3.resolve_part1(&get_file_path("Day3", None)?) {
    //     Ok(result) => println!("le resultat Day3 part1 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // match day3.resolve_part2(&get_file_path("Day3", Some(true))?) {
    //     Ok(result) => println!("le resultat Day3 part2 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }

    // let day4 = Day4{};
    // match day4.resolve_part1(&get_file_path("Day4", None)?) {
    //     Ok(result) => println!("le resultat Day4 part1 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    // 
    // match day4.resolve_part2(&get_file_path("Day4", None)?) {
    //     Ok(result) => println!("le resultat Day3 part2 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    // let day5 = Day5{};
    // match day5.resolve_part1(&get_file_path("Day5", None)?) {
    //     Ok(result) => println!("le resultat Day5 part1 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    
    // match day5.resolve_part2(&get_file_path("Day5", Some(true))?) {
    //     Ok(result) => println!("le resultat Day5 part2 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }

    // let day6 = Day6{};
    // match day6.resolve_part1(&get_file_path("Day6", None)?) {
    //     Ok(result) => println!("le resultat Day6 part1 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    
    // match day6.resolve_part2(&get_file_path("Day6", None)?) {
    //     Ok(result) => println!("le resultat Day6 part2 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    let day7 = Day7{};
    match day7.resolve_part1(&get_file_path("Day7", Some(true))?) {
        Ok(result) => println!("le resultat Day7 part1 est {result}"),
        Err(error) => println!("erreur -> {error}"),
    }
    
    // match day7.resolve_part2(&get_file_path("Day7", None)?) {
    //     Ok(result) => println!("le resultat Day7 part2 est {result}"),
    //     Err(error) => println!("erreur -> {error}"),
    // }
    Ok(())
}
