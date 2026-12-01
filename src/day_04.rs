/*
    Part 1: Some crypto basic.
*/
use md5::{Digest, Md5};
use rayon::prelude::*;

pub fn day_04_part_1(data: &str) -> i64 {
    let mut hasher = Md5::new();
    hasher.update(data);

    /*for i in 1..123456789 {
        let mut hasher = hasher.clone();
        hasher.update(i.to_string());
        let result = hasher.finalize();
        if result[0] == 0 && result[1] == 0 && result[2] < 16 {
            println!("{:x}", result);
            return i as i64;
        }
    }*/

    (1i64..123456789)
        .into_par_iter()
        .find_first(|&i| {
            let mut hasher = hasher.clone();
            hasher.update(i.to_string());
            let result = hasher.finalize();
            result[0] == 0 && result[1] == 0 && result[2] < 16
        })
        .expect("Unable to poop money")
}

pub fn day_04_part_2(data: &str) -> i64 {
    let mut hasher = Md5::new();
    hasher.update(data);
    (1i64..123456789)
        .into_par_iter()
        .find_first(|&i| {
            let mut hasher = hasher.clone();
            hasher.update(i.to_string());
            let result = hasher.finalize();
            result[0] == 0 && result[1] == 0 && result[2] == 0
        })
        .expect("Unable to poop money")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_04_part_1() {
        assert_eq!(day_04_part_1("abcdef"), 609043);
        assert_eq!(day_04_part_1("pqrstuv"), 1048970);
    }

    #[test]
    fn test_day_04_part_2() {
        assert_eq!(day_04_part_2("abcdef"), 42);
    }
}
