use crate::base::{ResolveDay, get_lines_from_file};

pub struct Day4 {}

impl ResolveDay for Day4 {
    fn resolve_part1(&self, file_name: &String) -> Result<String, std::io::Error> {
        let lines = get_lines_from_file(file_name)?;
        let size_x = lines[0].len();
        let size_y = lines.iter().count();
        println!("size x:{} size y:{}", size_x, size_y);
        let mut map = vec![vec![0u8; size_x + 2]; size_y + 2];

        let mut x = 1;
        let mut y = 1;
        for line in lines {
            for c in line.chars() {
                map[x][y] = if c == '@' { 1 } else { 0 };
                // println!("x:{} y:{} val:{}", x,y,map[x][y]);
                x += 1;
            }
            x = 1;
            y += 1;
        }

        let mut count_roll_paper = 0i32;
        for sy in 1..size_y + 1 {
            for sx in 1..size_x + 1 {
                if map[sx][sy] == 1 && count_arround(&map, sx, sy) < 4 {
                    count_roll_paper += 1;
                    // println!("count roll {}", count_roll_paper)
                    print!("X");
                    // print!("{}", if map[sx][sy] == 1 {"@"} else{"."});
                } else {
                    print!("{}", if map[sx][sy] == 1 { "@" } else { "." });
                }
            }
            println!();
        }

        Ok(count_roll_paper.to_string())
    }

    fn resolve_part2(&self, file_name: &String) -> Result<String, std::io::Error> {
        let lines = get_lines_from_file(file_name)?;
        let size_x = lines[0].len();
        let size_y = lines.iter().count();
        println!("size x:{} size y:{}", size_x, size_y);
        let mut map = vec![vec![0u8; size_x + 2]; size_y + 2];

        let mut x = 1;
        let mut y = 1;
        for line in lines {
            for c in line.chars() {
                map[x][y] = if c == '@' { 1 } else { 0 };
                // println!("x:{} y:{} val:{}", x,y,map[x][y]);
                x += 1;
            }
            x = 1;
            y += 1;
        }

        let mut total_count = 0i32;
        let mut count_roll_paper = 0i32;
        let mut list_to_remove : Vec<(usize,usize)> = Vec::new();
        loop {
            for sy in 1..size_y + 1 {
                for sx in 1..size_x + 1 {
                    if map[sx][sy] == 1 && count_arround(&map, sx, sy) < 4 {
                        count_roll_paper += 1;
                        // println!("count roll {}", count_roll_paper)
                        print!("X");
                        list_to_remove.push((sx,sy));
                        
                        // print!("{}", if map[sx][sy] == 1 {"@"} else{"."});
                    } else {
                        print!("{}", if map[sx][sy] == 1 { "@" } else { "." });
                    }
                }
                println!();
            }
            if count_roll_paper == 0 {break};
            total_count+= count_roll_paper;
            count_roll_paper=0;
            for removed in list_to_remove.drain(..){
                map[removed.0][removed.1] = 0;
            }
        }

        Ok(total_count.to_string())
    }
}

fn count_arround(map: &[Vec<u8>], sx: usize, sy: usize) -> usize {
    let mut sum = 0;
    let list_decal: Vec<(i32, i32)> = vec![
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];
    for decal in list_decal {
        let pos_x = (sx as i32 + decal.0) as usize;
        let pos_y = (sy as i32 + decal.1) as usize;
        if map[pos_x][pos_y] == 1 {
            sum += 1;
            // println!( "pos_x: {} pos_y: {}", pos_x,pos_y);
        }
    }
    sum
}
