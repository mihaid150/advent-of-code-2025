use regex::Regex;
use common::{read_input_file, InputKind};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Rotation {
    direction: char,
    distance: i32
}

#[derive(Debug)]
struct Document {
    rotations: Vec<Rotation>,
}

impl Document {
    fn new(lines: &[&str]) -> Self {
        let mut rotations: Vec<Rotation> = Vec::with_capacity(lines.len());
        
        let rotation_regex = Regex::new(r"^([LR])(\d+)$").unwrap();
        
        for &line in lines{
            if let Some(capture) = rotation_regex.captures(line) {
                let direction = capture.get(1).unwrap().as_str().parse::<char>().unwrap();
                let distance = capture.get(2).unwrap().as_str().parse::<i32>().unwrap();
                rotations.push(Rotation{direction, distance});
            } else {
                panic!("Invalid line: {}", line);
            }
        }
        
        Document { rotations }
    }
    
    fn turn_dial(direction: char, distance: i32, dial_position: i32) -> (i32, bool) {
        if direction == 'L' {
            if dial_position >= distance {
                (dial_position - distance, false)
            } else {
                let delta = distance - dial_position;
                (100 - delta, if dial_position == 0 { false } else { true })
            }
        } else {
            let delta = 100 - dial_position;
            if distance >= delta {
                (0 + (distance - delta), if dial_position == 0 { false } else { true })
            } else {
                (dial_position + distance, false)
            }
        }
    }
    
    fn count_frequency_dial_pointing_zero(&self) -> (i32, i32) {
        let mut first_frequency = 0;
        let mut second_frequency = 0;
        let mut dial_position = 50;
        let mut normalized_distance: i32;
        let mut flag:bool;
        
        for rotation in &self.rotations {
            //println!();
            
            //println!("rotation: {:?}", rotation);
            //println!("dial position before: {}", dial_position);
            
            normalized_distance = rotation.distance % 100;
            
            if rotation.distance > 99 {
                second_frequency += rotation.distance / 100;
            }
            
            //println!("second_frequency after normalization: {}", second_frequency);

            (dial_position, flag) = Document::turn_dial(rotation.direction, normalized_distance, 
                                                        dial_position);
            //println!("dial position after: {}", dial_position);
            if dial_position == 0{
                first_frequency += 1;
                
                if !flag {
                    second_frequency += 1;
                }
            }
            
            if flag {
                second_frequency += 1;
            }
            
            // print!("fist_frequency after turn: {}, second_frequency after turn: {}", 
            //          first_frequency, second_frequency);
        }

        (first_frequency, second_frequency)
    }
}

fn main() {
    for &(day, part, kind) in &[
        (1, 1, "Sample"),
        (1, 1, "Real"),
    ] {
        let input = read_input_file(day, part, match kind {
            "Sample" => InputKind::Sample,
            _ => InputKind::Real,
        });
        
        let document = Document::new(&input.split_whitespace().collect::<Vec<_>>());
        let frequency = document.count_frequency_dial_pointing_zero();
        println!("Number of times dial is pointing zero in {:?}: first case {:?}, second case {:?}", 
                 kind, frequency.0, frequency.1);
    }
}
