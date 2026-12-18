// Todo: matrices would definitely benefit from a struct
pub fn add_matrices(
    matrix_a: Vec<Vec<i32>>,
    matrix_b: Vec<Vec<i32>>,
) -> Result<Vec<Vec<i32>>, String> {
    if matrix_a.len() != matrix_b.len() {
        return Err(String::from("Matrix dimensions must match".to_string()));
    };

    let mut multiplied_matrix: Vec<Vec<i32>> = vec![];

    for row in 0..matrix_a.len() {
        if matrix_a[row].len() != matrix_b[row].len() {
            return Err(String::from("Matrix dimensions must match".to_string()));
        }

        let mut column = vec![];

        for col in 0..matrix_a[row].len() {
            println!("{:?}", matrix_a[row][col]);
            column.push(matrix_a[row][col] + matrix_b[row][col]);
        }

        multiplied_matrix.push(column);
    }

    Ok(multiplied_matrix)
}
