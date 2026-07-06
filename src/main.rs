use std::env;
use std::fs;
use std::io;
use std::io::Write;
fn run_bf(code: &str) {
    let mut pointer = 0;
    let mut cmd_index = 0;
    let mut cache: Vec<u8> = vec![0];
    let chars: Vec<char> = code.chars().collect();
    while cmd_index < chars.len() {
        match chars[cmd_index] {
            '+' => cache[pointer] += 1,
            '-' => cache[pointer] -= 1,
            '>' => {
                pointer += 1;
                cache.push(0);
            }
            '<' => pointer -= 1,
            '.' => {
                print!("{}", cache[pointer] as char);
                io::stdout().flush().unwrap();
            }
            ',' => {
                let mut t = String::new();
                io::stdin().read_line(&mut t).unwrap();
                if let Some(ch) = t.trim().chars().next() {
                    cache[pointer] = ch as u8;
                }
            }
            '[' => {
                let mut loop_num = 0;
                if cache[pointer] == 0 {
                    loop {
                        if chars[cmd_index] == ']' {
                            loop_num -= 1;
                            if loop_num == 0 {
                                break;
                            }
                        } else if chars[cmd_index] == '[' {
                            loop_num += 1;
                        }
                        cmd_index += 1;
                    }
                    continue;
                };
            }
            ']' => {
                let mut loop_num = 0;
                if cache[pointer] != 0 {
                    loop {
                        if chars[cmd_index] == '[' {
                            loop_num -= 1;
                            if loop_num == 0 {
                                break;
                            }
                        } else if chars[cmd_index] == ']' {
                            loop_num += 1;
                        }
                        cmd_index -= 1;
                    }
                    continue;
                };
            }
            _ => (),
        }
        cmd_index += 1;
    }
    println!();
}
fn main() {
    let mut file_path: String = String::from("");
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        file_path = String::from(&args[1]);
    } else {
        print!("请输入文件路径:");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut file_path)
            .expect("读取文件路径出错");
    }
    let file_content = fs::read_to_string(file_path.trim()).expect("读取文件出错");
    run_bf(&file_content);
}
