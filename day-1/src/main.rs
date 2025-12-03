use std::fs;

fn solve_problem_1(lines: &Vec<String>) -> i32 {
    let mut pos = 50;
    let mut count = 0;
    for line in lines {
        let dir = if line.chars().nth(0).unwrap() == 'R' {1} else {-1};
        let inc: i32 = line[1..].parse().unwrap();
        pos += dir * inc;
        while pos > 99 {
            println!("*{pos}");
            pos -= 100;
        }
        while pos < 0 {
            println!("*{pos}");
            pos += 100;
        }
        if pos == 0 {
            count += 1;
        }
        println!("{pos}");
    }
    count
}

fn solve_problem_2(lines: &Vec<String>) -> i32 {
    let mut pos = 50;
    let mut count = 0;
    for line in lines {
        let start = pos;
        let dir = if line.chars().nth(0).unwrap() == 'R' {1} else {-1};
        let mut inc: i32 = line[1..].parse().unwrap();
        if  inc == 0 {
            continue;
        }
        count += inc / 100;
        inc %= 100;
        pos += dir * inc;
        if pos > 99 {
            println!("*{pos} #{count}");
            pos -= 100;
            if pos != 0 && start != 0 {
                count += 1;
            }
        } else if pos < 0 {
            println!("*{pos} #{count}");
            pos += 100;
            if pos != 0 && start != 0 {
                count += 1;
            }
        }
        if pos == 0 {
            count += 1;
        }
        println!("{pos} #{count}");
    }
    count
}

fn main() {
    let lines: Vec<String> = fs::read_to_string("./input.txt").unwrap()
        .lines()
        .map(String::from)
        .collect();

    let solution_1 = solve_problem_1(&lines);
    let solution_2 = solve_problem_2(&lines);

    println!("Solution 1: {solution_1}");
    println!("Solution 2: {solution_2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> Vec<String> {
        vec![
            String::from("L68"),
            String::from("L30"),
            String::from("R48"),
            String::from("L5"),
            String::from("R60"),
            String::from("L55"),
            String::from("L1"),
            String::from("L99"),
            String::from("R14"),
            String::from("L82")
        ]
    }

    #[test]
    fn test_solve_problem_1() {
        assert_eq!(solve_problem_1(&lines()), 3);
    }

    #[test]
    fn test_solve_problem_2() {
        assert_eq!(solve_problem_2(&lines()), 6);
    }
}
