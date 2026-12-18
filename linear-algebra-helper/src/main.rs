fn dot_product(vec_a: Vec<i32>, vec_b: Vec<i32>) -> i32 {
    if vec_a.len() != vec_b.len() {
        // Todo: Replace this with a Result<i32, Error> later
        panic!("Vector lengths must match");
    };

    let mut dot: i32 = 0;

    for i in 0..vec_a.len() {
        dot += vec_a[i] * vec_b[i];
    }

    dot
}

fn main() {
    println!("{:}", dot_product(vec![1, 2, 3], vec![1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Got some examples from https://mathinsight.org/dot_product_examples
    #[test]
    fn test_dot_product() {
        assert_eq!(dot_product(vec![1], vec![1]), 1);
        assert_eq!(dot_product(vec![1, 1], vec![1, 1]), 2);
        assert_eq!(dot_product(vec![1, 2], vec![1, 2]), 5);
        assert_eq!(dot_product(vec![1, 2, 3], vec![4, -5, 6]), 12);
        assert_eq!(dot_product(vec![-4, -9], vec![-1, 2]), -14);
    }
}
