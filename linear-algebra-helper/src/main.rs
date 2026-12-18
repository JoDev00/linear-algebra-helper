fn multiply_vectors(vec_a: Vec<i32>, vec_b: Vec<i32>) -> Vec<i32> {
    if vec_a.len() != vec_b.len() {
        // Todo: Replace this with a Result<i32, Error> later
        panic!("Vector lengths must match");
    };

    let mut vec: Vec<i32> = vec![];

    for i in 0..vec_a.len() {
        vec.push(vec_a[i] * vec_b[i]);
    }

    vec
}

fn add_vectors(vec_a: Vec<i32>, vec_b: Vec<i32>) -> Vec<i32> {
    if vec_a.len() != vec_b.len() {
        // Todo: Replace this with a Result<i32, Error> later
        panic!("Vector lengths must match");
    };

    let mut vec: Vec<i32> = vec![];

    for i in 0..vec_a.len() {
        vec.push(vec_a[i] + vec_b[i]);
    }

    vec
}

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

    #[test]
    fn test_add_vectors() {
        assert_eq!(add_vectors(vec![1], vec![1]), vec![2]);
        assert_eq!(add_vectors(vec![1, 1], vec![1, 1]), vec![2, 2]);
        assert_eq!(add_vectors(vec![2, 1], vec![1, 2]), vec![3, 3]);
        assert_eq!(add_vectors(vec![1, 2, 3], vec![4, -5, 6]), vec![5, -3, 9]);
        assert_eq!(add_vectors(vec![-4, -9], vec![-1, 2]), vec![-5, -7]);
    }

    #[test]
    fn test_multiply_vectors() {
        assert_eq!(multiply_vectors(vec![1], vec![1]), vec![1]);
        assert_eq!(multiply_vectors(vec![1, 1], vec![1, 1]), vec![1, 1]);
        assert_eq!(multiply_vectors(vec![2, 1], vec![1, 2]), vec![2, 2]);
        assert_eq!(
            multiply_vectors(vec![1, 2, 3], vec![4, -5, 6]),
            vec![4, -10, 18]
        );
        assert_eq!(multiply_vectors(vec![-4, -9], vec![-1, 2]), vec![4, -18]);
    }
}
