use std::{
    env::args,
    fs,
    io::{self, Read, Write},
};

const LEN_MEMORY: usize = u8::MAX as usize;

fn main() {
    let mut pointer = 0 as usize;
    let mut memory = vec![0u8; LEN_MEMORY];

    let mut index = 0 as usize;
    let mut index_loop: Option<usize> = None;
    let mut invalid_carac = vec![];

    let Some(path) = args().last() else {
        println!("Invalid path");
        std::process::exit(1);
    };

    let Ok(text) = fs::read_to_string(path) else {
        println!("Invalid file");
        std::process::exit(1);
    };

    let chars = text
        .chars()
        .filter(|c| vec!['>', '<', '+', '-', '.', ',', '[', ']'].contains(c))
        .collect::<Vec<char>>();

    while index < chars.len() {
        match chars[index] {
            '>' => {
                if pointer < LEN_MEMORY - 1 {
                    pointer += 1
                }
            }
            '<' => pointer = pointer.saturating_sub(1),
            '+' => memory[pointer] = memory[pointer].wrapping_add(1),
            '-' => memory[pointer] = memory[pointer].wrapping_sub(1),
            '.' => {
                if memory[pointer] < 128 {
                    print!("{}", String::from_utf8(vec![memory[pointer]]).unwrap());
                } else if memory[pointer] < 192 {
                    print!(
                        "{}",
                        String::from_utf8([invalid_carac.clone(), vec![memory[pointer]]].concat())
                            .unwrap()
                    );
                    invalid_carac.clear();
                } else {
                    invalid_carac.push(memory[pointer]);
                }
            }
            ',' => {
                let mut buf = [0] as [u8; 1];

                io::stdout().flush().unwrap();

                io::stdin()
                    .read(&mut buf)
                    .map_err(|_| std::process::exit(1))
                    .unwrap();

                memory[pointer] = buf[0];
            }
            '[' => {
                if memory[pointer] > 0 {
                    index_loop = Some(index)
                } else {
                    while chars[index] != ']' {
                        index += 1;
                    }
                }
            }
            ']' => {
                if index_loop.is_some() {
                    index = index_loop.unwrap() - 1;
                    index_loop = None;
                }
            }
            _ => {}
        }

        index += 1;
    }
}
