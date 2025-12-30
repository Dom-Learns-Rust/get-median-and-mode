use std::collections::HashMap;

fn main() {
    // define a vector of integers
    let v1 = vec![1, 6, 3, 2, 5, 6, 7, 8, 9, 10, 7, 3, 10, 10, 10, 10];

    // get the median of the vector
    let median = get_median(&v1);
    println!("median: {:?}", median);

    // get the mode of the vector 
    let mode = get_mode(&v1);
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
