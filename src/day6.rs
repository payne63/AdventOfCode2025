use std::{io::{Error, ErrorKind}, usize};

use crate::base::{ResolveDay, get_lines_from_file};

pub struct Day6 {}

impl ResolveDay for Day6 {
    fn resolve_part1(&self, file_name: &String) -> Result<String, std::io::Error> {
        let lines = get_lines_from_file(file_name)?;
        let row_number = lines.len();
        let column_number = lines[0].split_whitespace().collect::<Vec<&str>>().len();
        let mut tab: Vec<Vec<String>> = Vec::new();
        for line in lines {
            let vals: Vec<String> = line.split_whitespace().map(|x| x.to_string()).collect();
            tab.push(vals);
        }

        let mut final_result: usize = 0;
        for c in 0..column_number {
            let result_column = match tab[row_number - 1][c].as_str() {
                "*" => {
                    let mut mult: usize = 1;
                    for r in 0..row_number - 1 {
                        mult *= tab[r][c].parse::<usize>().unwrap();
                    }
                    Ok(mult)
                }
                "+" => {
                    let mut somme: usize = 0;
                    for r in 0..row_number - 1 {
                        somme += tab[r][c].parse::<usize>().unwrap();
                    }
                    Ok(somme)
                }

                autre => Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("valeur c {c} autre {autre}"),
                )),
            };
            final_result += result_column?;
        }

        Ok(final_result.to_string())
    }

    fn resolve_part2(&self, file_name: &String) -> Result<String, std::io::Error> {
        let mut lines = get_lines_from_file(file_name)?;
        let row_number = lines.len() - 1;
        let column_number = lines[0].chars().collect::<Vec<char>>().len();
        let last_ligne = lines.pop().unwrap();
        let sign_row: Vec<&str> = last_ligne.split_whitespace().collect();
        let mut tab: Vec<Vec<char>> = Vec::new();
        for line in lines {
            let split: Vec<char> = line.chars().collect();
            tab.push(split);
        }
        let mut result: usize = 0;
        let mut colonne: usize = 0;
        let mut values_in_colonne: Vec<usize> = Vec::new();
        for c in 0..column_number {
            let mut chars: Vec<char> = Vec::new();
            for r in 0..row_number {
                chars.push(tab[r][c]);
            }
            let number = chars
                .into_iter()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .parse::<usize>();
            match number {
                Ok(n) => {
                    values_in_colonne.push(n);
                    println!("{n}");
                }
                Err(_) => {
                    compile_result(&sign_row, colonne, &mut values_in_colonne, &mut result);
                    colonne += 1;
                }
            }
            
        }
            if !values_in_colonne.is_empty(){
                compile_result(&sign_row, colonne, &mut values_in_colonne, &mut result);
            }

        Ok(result.to_string())
    }

}
    fn compile_result (sign_row: &Vec<&str>, colonne : usize, values_in_colonne :&mut Vec<usize>, result : &mut usize ) {
        match sign_row[colonne] {
            "+" => {
                let somme =values_in_colonne.iter().fold(0, |a, b| a + b);
                println!("somme {somme}");
                *result += somme;
                values_in_colonne.clear();
            }
            "*" => {
                let multip = values_in_colonne.iter().fold(1, |a, b| a * b);
                println!("multiply {multip}");
                *result += multip;
                values_in_colonne.clear();
            }
            _ => panic!("signe incorect"),
        }
    }
