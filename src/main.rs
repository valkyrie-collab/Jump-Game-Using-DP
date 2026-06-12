use std::{
    io::{
        self,
        Write,
    },
    collections::{
        HashMap,
    },
};

fn find_min_jump(arr: &[i32], idx: i32, map: &mut HashMap<i32, bool>) -> bool {

    if idx < 0 && idx as usize >= arr.len() {
        return false;
    }

    if idx as usize == arr.len() - 1 {
        return true;
    }

    if map.contains_key(&idx) {
        return bool::clone(map.get(&idx).unwrap());
    }

    for xs in 1..=arr[idx as usize] {
        let nidx: i32 = xs + idx;

        if find_min_jump(arr, nidx, map) {
            map.insert(nidx, true);
            return true;
        }

    }

    map.insert(idx, false);
    false
}

fn main() {
    let mut buf: String = String::new();

    print!("Enter the size of the array: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let size: usize = if let Ok(x) = buf.trim().parse(){x} else {0};
    let mut arr: Vec<i32> = vec![-1; size];

    println!("Enter the values of array below: ");
    for xi in 0..size {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();
        arr[xi] = if let Ok(x) = buf.trim().parse() {x} else {-1};
    }

    // let arr: Vec<i32> = vec![2, 3, 1, 1, 4];

    if arr.len() == 1 && arr[0] == 0 {
        println!("true");
        return;
    }

    let mut map: HashMap<i32, bool> = HashMap::with_capacity(arr.len());
    let is_pos: bool = find_min_jump(&arr, 0, &mut map);
    println!("The answer is: {} | The cache is: {:?}", is_pos, map);
}
