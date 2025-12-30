use std::collections::HashMap;
use std::io;

fn main() {

    println!("Enter a list of numbers separated by spaces:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let numbers: Vec<i32> = input.split_whitespace()
        .map(|s| s.parse().expect("Please type a number!"))
        .collect();
    println!("You entered: {:?}", numbers);

    // define a vector of integers
    // let v1 = vec![1, 6, 3, 2, 5, 6, 7, 8, 9, 10, 7, 3, 10, 10, 10, 10];

    // get the median of the vector
    let median = get_median(&numbers);
    println!("median: {:?}", median);

    // get the mode of the vector 
    let mode = get_mode(&numbers);
    println!("mode: {:?}", mode);
}


fn get_median(vec: &Vec<i32>) -> i32 {

    // copy the vector and sort it 
    let mut sorted_vec = vec.clone();
    sorted_vec.sort();

    println!("sorted_vec: {:?}", sorted_vec);
    
    // get the median index of the sorted vector
    let med_index = sorted_vec.len() / 2;
    sorted_vec[med_index]
}

fn get_mode(vec: &Vec<i32>) -> i32 {
    // define a hash map to store the count of each number
    let mut mode = 0;
    let mut mode_count = 0;
    let mut mode_map = HashMap::new();
    for num in vec {
        let count = mode_map.entry(num).or_insert(0);
        *count += 1;
        if count > &mut mode_count {
            mode_count = *count;
            mode = *num;
        }
    }
    mode
}
