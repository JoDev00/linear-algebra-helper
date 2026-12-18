mod matrix;
mod vector;

fn main() {
    println!(
        "{:?}",
        matrix::add_matrices(vec![vec![1, 2, 3]], vec![vec![1, 2, 3]]).unwrap()
    );
}
