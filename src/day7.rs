use crate::base::{ResolveDay, get_lines_from_file};

pub struct Day7 {}

impl ResolveDay for Day7 {
    fn resolve_part1(&self, file_name: &String) -> Result<String, std::io::Error> {
        let mut lines = get_lines_from_file(file_name)?;
        let mut i: usize = 0;
        
        lines.retain(|_| {
            let keep = i % 2 == 0;
            i += 1;
            keep
        });
        let mut beams_pos: Vec<Vec<(usize, char)>> = Vec::new();
        let start: Vec<(usize, char)> = lines[0].char_indices().filter(|x| x.1 == 'S').collect();
        if start.len() != 1 {
            panic!("plusieurs start")
        }
        for l in 1..lines.len() {
            let filter = lines[l]
                .char_indices()
                .filter(|x| x.1 == '^')
                .collect::<Vec<(usize, char)>>();
            beams_pos.push(filter);
        }
        for b in beams_pos.iter() {
            println!("{:?}", b)
        }
        let moves: Vec<usize> = vec![3];
        for beam_pos in beams_pos.iter() {
            for (pos ,_) in beam_pos{
                for m in moves.iter() {
                    if m == pos{
                        
                    }
                }
            }
        }
        Ok("tot".into())
    }

    fn resolve_part2(&self, file_name: &String) -> Result<String, std::io::Error> {
        todo!()
    }
}
