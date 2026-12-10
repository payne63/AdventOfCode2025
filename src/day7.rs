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

        let mut beams = vec![start[0].0];
        let mut counter = 0;
        for beam_pos in beams_pos.iter_mut() {
            for b in beams.iter() {
                match beam_pos.iter().any(|x| x.0 == *b) {
                    true => {
                        beam_pos.push((*b -1,'|'));
                        beam_pos.push((*b +1,'|'));
                        counter +=1;
                    }
                    false => beam_pos.push((*b,'|')),
                }
            }
            beams.clear();
            for bp in beam_pos.iter(){
                if bp.1 =='|' {beams.push(bp.0);}
            }
        }
        for b in beams_pos.iter_mut() {
            b.sort_by_key(|x| x.0);
            b.dedup_by_key(|x| x.0);
            for _ in 0..b[0].0{
                print!(" ");
            }
            for d in b{
                print!("{}", d.1)
            }
            println!("");
        }
        Ok(counter.to_string())
    }

    fn resolve_part2(&self, file_name: &String) -> Result<String, std::io::Error> {
        todo!()
    }
}
