fn main() {
    let mut bf_array: [u8; 30_000] = [0; 30_000];
    let mut pointer = 0;
    let input = "++++++++++[>+++++++>++++++++++>+++>+<<<<-]>++.>+.+++++++..+++.>++.<<+++++++++++++++.>.+++.------.--------.>+.>.".to_string();
    let input_vec = input.chars().collect::<Vec<char>>();
    let mut pc= 0;

    while pc < input_vec.len() {
        let instruction = input_vec[pc];

        match instruction {
            '>' => {
                if pointer <bf_array.len() - 1 {
                    pointer += 1;
                }
            }

            '<' => {
                if pointer > 0 {
                    pointer -= 1;
                }
            }

            '+' => {
                bf_array[pointer] = bf_array[pointer].wrapping_add(1);
            }

            '-' => {
                bf_array[pointer] = bf_array[pointer].wrapping_sub(1);
            }

            '.' => {
                print!("{}", bf_array[pointer] as char);
            }

            '[' => {
                if bf_array[pointer] == 0 {
                    let mut depth = 1;
                    let mut next_pc = pc + 1;
                    while next_pc < input_vec.iter().len() {
                        if input_vec[next_pc] == '[' {
                            depth += 1;
                        } else if input_vec[next_pc] == ']' {
                            depth -= 1;
                        }

                        if depth == 0 {
                            pc = next_pc;
                            break;
                        }

                        next_pc += 1;
                    }
                }
            }

            ']' => {
                if bf_array[pointer] != 0 {
                    let mut depth = 1;
                    let mut next_pc = pc - 1;
                    while next_pc > 0 {
                        if input_vec[next_pc] == '[' {
                            depth -= 1;
                        } else if input_vec[next_pc] == ']' {
                            depth += 1;
                        }

                        if depth == 0 {
                            pc = next_pc;
                            break
                        }

                        next_pc -= 1;
                    }
                }
            }

            _ => {}
        }

        pc += 1;
    }
}
