pub fn d1p1(){
    println!("hello");
}

use std::fs;

fn main() {
    let content: String = fs::read_to_string("input.txt").unwrap();
    let mut counter = 50;
    let mut position = 50;
    //part one
    let mut zeroes = 0;
    //part two
    let mut new_zeroes = 0;
    for line in content.split("\n") {
        if line ==""{continue;}

        let steps = parser(line);

        //part two
        //new_zeroes += does_it_pass(position, steps);
        new_zeroes += stupid_mode(position, steps);

        counter = (counter+steps) %100;
        position = ((position+steps) %100 + 100) % 100;
        println!("position: {position}");

        //part one
        if counter == 0 {zeroes+=1}
        //if position == 0 {new_zeroes+=1}
    }
    println!("{zeroes}");
    println!("{new_zeroes}");
}

fn does_it_pass(position: i32, step: i32) -> i32 {
    if step > 0 {
        if position+step>=100 {
            let added = (position+step)/100 ;
            println!("positive {}, position: {position}, step: {step}", added);
            added 
        } else {0}
    } else {
        if position+step<=0 && position !=0 {
            let added = ((step+position)*-1)/100 +1;
            println!("negative {}, position: {position}, step: {step}", added);
            added
        } else {0}
    }
}

fn stupid_mode(position: i32, steps: i32) -> i32{
    let mut pos = position;
    let mut zeroes = 0;
    for _ in 0..steps {
        if steps.is_positive(){
            pos += 1;
        } else {pos -=1}
        if pos == 100{
            pos = 0
        }
        if pos ==-1 {
            pos = 99
        }
        if pos ==0{
            zeroes +=1;
        }
    }
    zeroes
}

fn parser(code: &str) -> i32{
    let steps: i32 = str::parse(match code.get(1..) {
        Some(value) => value,
        None => {panic!("\"{}\"", code)}
    }).unwrap();
    match code.chars().nth(0).unwrap() {
        'L' => {
            -1*steps
        }
        'R' => {
            steps
        }
        _ => {
            panic!("szar van a palacsintaban")
        }
    }
}
