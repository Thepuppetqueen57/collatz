use std::{io::Write, num::ParseIntError, process::exit};

fn input(prompt: &str) -> String {
    let mut cmd: String = Default::default();

    print!("{}", prompt);
    std::io::stdout().flush().unwrap();
    let _ = std::io::stdin().read_line(&mut cmd).unwrap();
    cmd = cmd.trim().to_string();

    return cmd;
}

fn is_odd(num: i64) -> bool {
    if num % 2 == 0 {
        false
    } else {
        true
    }
}

fn get_collatz_result(looping_int: &mut i64, continue_counting: &mut String, counting: bool) {
    while continue_counting == "buh" || continue_counting.to_lowercase() == "y" {
        if is_odd(*looping_int)
        && (*looping_int != 1 || continue_counting.to_lowercase() == "y") {
            *looping_int = *looping_int * 3 + 1;
            println!("{}", looping_int);
        } else if !is_odd(*looping_int)
        && (*looping_int != 1 || continue_counting.to_lowercase() == "y") {
            *looping_int = *looping_int / 2;
            println!("{}", looping_int);
        } else {
            if !counting {
                if continue_counting.to_lowercase() == "n"
                || continue_counting.to_lowercase() == "" {
                    exit(0)
                } else if continue_counting == "buh" {
                    *continue_counting = input("Value is in a loop! Continue? [y/N]: ");

                    if continue_counting.to_lowercase() == "n"
                    || continue_counting.to_lowercase() == "" {
                        exit(0)
                    }
                }
            } else {
                return;
            }
        }
    }
}

fn main() {
    let count_or_choose: String = input("Count numbers or pick a number [p/C]: ");
    if count_or_choose.to_lowercase() == "p" {
        let chosen_int: Result<i64, ParseIntError> = input("Type a number: ").parse::<i64>();
        match chosen_int {
            Ok(converted_int) => {
                let mut looping_int: i64 = converted_int;
                let mut continue_counting: String = "buh".to_string();

                get_collatz_result(&mut looping_int, &mut continue_counting, false);
            }

            _ => {
                println!("Invalid integar. Please try again.")
            }
        }
    } else if count_or_choose.to_lowercase() == "c" {
        let mut counted_int: u64 = 1;

        loop {
            let mut looping_int: i64 = counted_int as i64;
            let mut continue_counting: String = "buh".to_string();
            println!("new loop");

            get_collatz_result(&mut looping_int, &mut continue_counting, true);
            counted_int += 1;
        }
    }
}