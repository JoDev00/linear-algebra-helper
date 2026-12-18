use std::io::Error;

fn multiply_vectors(vec_a: Vec<i32>, vec_b: Vec<i32>) -> Result<Vec<i32>, String> {
    if vec_a.len() != vec_b.len() {
        return Err(String::from("Vector lengths must match".to_string()));
    };

    let mut vec: Vec<i32> = vec![];

    for i in 0..vec_a.len() {
        vec.push(vec_a[i] * vec_b[i]);
    }

    Ok(vec)
}

fn add_vectors(vec_a: Vec<i32>, vec_b: Vec<i32>) -> Result<Vec<i32>, String> {
    if vec_a.len() != vec_b.len() {
        return Err(String::from("Vector lengths must match".to_string()));
    };

    let mut vec: Vec<i32> = vec![];

    for i in 0..vec_a.len() {
        vec.push(vec_a[i] + vec_b[i]);
    }

    Ok(vec)
}

fn dot_product(vec_a: Vec<i32>, vec_b: Vec<i32>) -> Result<i32, String> {
    if vec_a.len() != vec_b.len() {
        return Err(String::from("Vector lengths must match".to_string()));
    };

    let mut dot: i32 = 0;

    for i in 0..vec_a.len() {
        dot += vec_a[i] * vec_b[i];
    }

    Ok(dot)
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    // Got some examples from https://mathinsight.org/dot_product_examples
    #[test]
    fn test_dot_product() {
        assert_eq!(dot_product(vec![1], vec![1]), Ok(1));
        assert_eq!(dot_product(vec![1, 1], vec![1, 1]), Ok(2));
        assert_eq!(dot_product(vec![1, 2], vec![1, 2]), Ok(5));
        assert_eq!(dot_product(vec![1, 2, 3], vec![4, -5, 6]), Ok(12));
        assert_eq!(dot_product(vec![-4, -9], vec![-1, 2]), Ok(-14));
    }

    #[test]
    fn test_add_vectors() {
        assert_eq!(add_vectors(vec![1], vec![1]), Ok(vec![2]));
        assert_eq!(add_vectors(vec![1, 1], vec![1, 1]), Ok(vec![2, 2]));
        assert_eq!(add_vectors(vec![2, 1], vec![1, 2]), Ok(vec![3, 3]));
        assert_eq!(
            add_vectors(vec![1, 2, 3], vec![4, -5, 6]),
            Ok(vec![5, -3, 9])
        );
        assert_eq!(add_vectors(vec![-4, -9], vec![-1, 2]), Ok(vec![-5, -7]));
    }

    #[test]
    fn test_multiply_vectors() {
        assert_eq!(multiply_vectors(vec![1], vec![1]), Ok(vec![1]));
        assert_eq!(multiply_vectors(vec![1, 1], vec![1, 1]), Ok(vec![1, 1]));
        assert_eq!(multiply_vectors(vec![2, 1], vec![1, 2]), Ok(vec![2, 2]));
        assert_eq!(
            multiply_vectors(vec![1, 2, 3], vec![4, -5, 6]),
            Ok(vec![4, -10, 18])
        );
        assert_eq!(
            multiply_vectors(vec![-4, -9], vec![-1, 2]),
            Ok(vec![4, -18])
        );
    }
}
