use std::fs;

fn main() {
    let file = fs::read_to_string("input.txt");
    let mut master_count: usize = 0;

    const LEGEND: &str = "roygbv";

    let input = match file {
        Ok(text) => text,
        Err(error) => {
            println!("{:?}", error);
            return;
        }
    };

    let letters: Vec<char> = input.trim_end_matches(['\r', '\n']).chars().collect();
    let mut current = 'r';

    // for i in 0..letters.len() {
    // let mut current = letters[i];
    // let mut next = letters[i + 1];
    // let next = letters[i];

    // let starting = match i {
    //     0 => true,
    //     _ => false,
    // };

    // let starting = matches!(i, 0);
    //
    // if starting {
    //     next = current;
    //     current = 'r';
    // }

    //     let cal = cal_distance(current, next);
    //     master_count += &cal;
    //     current = next;
    // }

    for next in letters {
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
            current_index += 1
        }

        for letter in LEGEND.chars() {
            if letter == next {
                break;
            }
            next_index += 1
        }

        // println!("{}", current_index);
        // println!("{}", ch);
        // println!("---");
        // println!("{}", next);
        // println!("{}", next_index);
        // println!("---");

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

struct LegendMap {
    r: u8,
    o: u8,
    y: u8,
    g: u8,
    b: u8,
    v: u8,
}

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

    let legend = LegendMap {
        r: 0,
        o: 1,
        y: 2,
        g: 3,
        b: 4,
        v: 5,
    };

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

    let mut letters: Vec<char> = input.trim_end_matches(['\r', '\n']).chars().collect();

    loop {
        let mut swapped = false;

        for i in 0..letters.len().saturating_sub(1) {
            match letters[i] {
                'r' => letter_count.r += 1,
                'o' => letter_count.o += 1,
                'y' => letter_count.y += 1,
                'g' => letter_count.g += 1,
                'b' => letter_count.b += 1,
                'v' => letter_count.v += 1,
                other => panic!("Unexpected letter: {other}"),
            }

            let left_rank = match letters[i] {
                'r' => legend.r,
                'o' => legend.o,
                'y' => legend.y,
                'g' => legend.g,
                'b' => legend.b,
                'v' => legend.v,
                other => panic!("Unexpected letter: {other}"),
            };

            let right_rank = match letters[i + 1] {
                'r' => legend.r,
                'o' => legend.o,
                'y' => legend.y,
                'g' => legend.g,
                'b' => legend.b,
                'v' => legend.v,
                other => panic!("Unexpected letter: {:?}", other),
            };

            if left_rank > right_rank {
                letters.swap(i, i + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }

    println!("{:?}", letters);
    let mut master_count: usize = 0;
    let mut current = 'r';

    const LEGEND: &str = "roygbv";

    for next in letters {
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
            current_index += 1
        }

        for letter in LEGEND.chars() {
            if letter == next {
                break;
            }
            next_index += 1
        }

        // println!("{}", current_index);
        // println!("{}", ch);
        // println!("---");
        // println!("{}", next);
        // println!("{}", next_index);
        // println!("---");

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
    println!("{:?}", letter_count);
}
