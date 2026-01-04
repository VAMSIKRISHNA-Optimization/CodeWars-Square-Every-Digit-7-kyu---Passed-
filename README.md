# CodeWars-Square-Every-Digit-7-kyu---Passed-
Welcome. In this kata, you are asked to square every digit of a number and concatenate them.

For example, if we run 9119 through the function, 811181 will come out, because 92 is 81 and 12 is 1. (81-1-1-81)

Example #2: An input of 765 will/should return 493625 because 72 is 49, 62 is 36, and 52 is 25. (49-36-25)

Note: The function accepts an integer and returns an integer.

Happy Coding!


TEST CASES:
#[cfg(test)]
mod tests {
    use super::square_digits;
    use rand::{thread_rng, Rng};
    
    fn reference_solution(num: u64) -> u64 {
        num
            .to_string()
            .chars()
            .map(|s| s.to_digit(10).unwrap())
            .map(|d| d * d)
            .map(|ss| ss.to_string())
            .collect::<String>()
            .parse::<u64>()
            .unwrap()
    }
    
    #[test]
    fn test_square_digits() {
        assert_eq!(square_digits(3212), 9414, "\nFailed with num 3212");
        assert_eq!(square_digits(2112), 4114, "\nFailed with num 2112");
        assert_eq!(square_digits(9119), 811181, "\nFailed with num 9119");
    }
    
    #[test]
    fn random_tests() {
        let mut rng = thread_rng();
        
        for _ in 0..100 {
            let num = rng.gen_range(0..=10000);
            let expected = reference_solution(num);
            assert_eq!(square_digits(num), expected, "\nFailed with num = {}", num);
        }
    }
}
