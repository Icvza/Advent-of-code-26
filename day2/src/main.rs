use std::fs;

#[derive(Debug)]
struct LetterCount {
    r: usize,
    o: usize,
    y: usize,
    g: usize,
    b: usize,
    v: usize,
}

fn main() {
    let file = fs::read_to_string("input.txt");
    let mut current = 'r';

    let mut letter_count = LetterCount {
        r: 0,
        o: 0,
        y: 0,
        g: 0,
        b: 0,
        v: 0,
    };

    let input = match file {
        Ok(text) => text,
        Err(error) => {
            println!("{:?}", error);
            return;
        }
    };

    let letters: Vec<char> = input.trim_end_matches(['\r', '\n']).chars().collect();
    let mut result: Vec<char> = Vec::new();
    let len = letters.len();

    for next in letters {
        match next {
            'r' => letter_count.r += 1,
            'o' => letter_count.o += 1,
            'y' => letter_count.y += 1,
            'g' => letter_count.g += 1,
            'b' => letter_count.b += 1,
            'v' => letter_count.v += 1,
            other => panic!("{}", "Unexpected letter: {other}"),
        }
    }

    for _i in 0..len {
        let current_count = match current {
            'r' => &mut letter_count.r,
            'o' => &mut letter_count.o,
            'y' => &mut letter_count.y,
            'g' => &mut letter_count.g,
            'b' => &mut letter_count.b,
            'v' => &mut letter_count.v,
            _ => unreachable!(),
        };

        if *current_count > 0 {
            result.push(current);
            *current_count -= 1;
        } else {
            loop {
                current = match current {
                    'r' => 'v',
                    'v' => 'b',
                    'b' => 'g',
                    'g' => 'y',
                    'y' => 'o',
                    'o' => 'r',
                    _ => unreachable!(),
                };

                let next_count = match current {
                    'r' => &mut letter_count.r,
                    'o' => &mut letter_count.o,
                    'y' => &mut letter_count.y,
                    'g' => &mut letter_count.g,
                    'b' => &mut letter_count.b,
                    'v' => &mut letter_count.v,
                    _ => unreachable!(),
                };

                if *next_count > 0 {
                    result.push(current);
                    *next_count -= 1;
                    break;
                }
            }
        }
    }

    current = 'r';
    let mut master_count: usize = 0;
    const LEGEND: &str = "roygbv";

    for next in result {
        let cal = cal_distance(current, next);
        master_count += cal;
        current = next;
    }

    fn cal_distance(ch: char, next: char) -> usize {
        let mut current_index = 0;
        let mut next_index = 0;
        let count;

        for letter in LEGEND.chars() {
            if letter == ch {
                break;
            }
            current_index += 1;
        }

        for letter in LEGEND.chars() {
            if letter == next {
                break;
            }
            next_index += 1;
        }

        if current_index > next_index {
            let go_to_end = LEGEND.len() - current_index;
            count = go_to_end + next_index;
        } else if current_index == next_index {
            count = LEGEND.len();
        } else {
            count = next_index - current_index;
        }

        count
    }

    println!("{:?}", master_count);
}
