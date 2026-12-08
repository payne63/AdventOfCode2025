use std::io::{Error, ErrorKind};

use crate::base::{ResolveDay, get_lines_from_file};


pub struct Day6{}

impl ResolveDay for Day6 {
    fn resolve_part1(&self, file_name: &String) -> Result<String, std::io::Error> {
        let lines = get_lines_from_file(file_name)?;
        let row_number = lines.len();
        let column_number =  lines[0].split_whitespace().collect::<Vec<&str>>().len();
        let mut tab : Vec<Vec<String>> = Vec::new(); 
        for line in lines{
            let vals : Vec<String> =  line.split_whitespace().map(|x| x.to_string()).collect();
            tab.push(vals);
        }

        let mut final_result : usize = 0;
        for c in 0..column_number{
            let result_column = match tab[row_number-1][c].as_str()  {
                "*" => {
                    let mut mult : usize = 1;
                    for r in 0..row_number-1{
                        mult *= tab[r][c].parse::<usize>().unwrap();
                    }
                    Ok(mult)
                },
                "+" => {
                    let mut somme : usize = 0;
                    for r in 0..row_number-1{
                        somme += tab[r][c].parse::<usize>().unwrap();
                    }
                    Ok(somme)
                },
                
                autre => {Err(Error::new(ErrorKind::InvalidData, format!( "valeur c {c} autre {autre}")))}
            };
            final_result += result_column?;
        }
        
        Ok(final_result.to_string())
    }

    fn resolve_part2(&self, file_name: &String) -> Result<String, std::io::Error> {
        let mut lines = get_lines_from_file(file_name)?;
        let row_number = lines.len()-1;
        let column_number =  lines[0].chars().collect::<Vec<char>>().len();
        let sign_row :Vec<&str> = lines.pop().unwrap().split_whitespace().collect();
        let mut tab : Vec<Vec<char>> = Vec::new(); 
        for line in lines{
            let split:Vec<char> = line.chars().collect();
            tab.push(split);
        }
        let result : usize = 0;
        for c in 0..column_number{
            let mut chars : Vec<char> = Vec::new();
            for r in 0..row_number{
                chars.push(tab[r][c]);
            }
            let number = chars.into_iter().filter(|c| !c.is_whitespace()).collect::<String>().parse::<usize>();
            match number {
                Ok(n) => println!("{n}"),
                Err(_) => println!("bugggggggggggg"),
            }
        }
        
        Ok("toto".into())
    }
}