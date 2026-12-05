use scientific_toolkit::toolkit::math::domain::matrix::Matrix;

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- new() and dimension validation ----------

    #[test]
    fn new_with_matching_length_succeeds() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        assert!(m.is_ok());
    }

    #[test]
    fn new_with_mismatched_length_is_error() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0]);
        assert!(m.is_err());
    }

    #[test]
    fn new_with_overflowing_dimensions_is_error() {
        let m = Matrix::new(usize::MAX, 2, vec![]);
        assert!(m.is_err());
    }

    #[test]
    fn rows_cols_data_accessors_work() {
        let m = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        assert_eq!(m.rows(), 2);
        assert_eq!(m.cols(), 3);
        assert_eq!(m.data(), &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    }

    // ---------- get() seguro ----------

    #[test]
    fn get_within_bounds_returns_value() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        assert_eq!(*m.get(0, 1).unwrap(), 2.0);
        assert_eq!(*m.get(1, 0).unwrap(), 3.0);
    }

    #[test]
    fn get_out_of_bounds_is_error() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        assert!(m.get(2, 0).is_err());
        assert!(m.get(0, 2).is_err());
    }

    // ---------- Index / IndexMut ----------

    #[test]
    fn index_returns_correct_value() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        assert_eq!(m[(0, 0)], 1.0);
        assert_eq!(m[(1, 1)], 4.0);
    }

    #[test]
    fn index_mut_allows_updating_value() {
        let mut m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        m[(0, 0)] = 99.0;
        assert_eq!(m[(0, 0)], 99.0);
    }

    #[test]
    #[should_panic]
    fn index_out_of_bounds_panics() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let _ = m[(5, 5)];
    }

    // ---------- transpose ----------

    #[test]
    fn transpose_swaps_rows_and_cols() {
        // [1 2 3]      [1 4]
        // [4 5 6]  ->  [2 5]
        //              [3 6]
        let m = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        let t = m.transpose();

        assert_eq!(t.rows(), 3);
        assert_eq!(t.cols(), 2);
        assert_eq!(t.data(), &[1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
    }

    #[test]
    fn transpose_of_square_matrix_is_correct() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let t = m.transpose();
        assert_eq!(t.data(), &[1.0, 3.0, 2.0, 4.0]);
    }

    #[test]
    fn transpose_twice_returns_original() {
        let m = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        let t = m.transpose().transpose();
        assert_eq!(t, m);
    }

    // ---------- determinant ----------

    #[test]
    fn determinant_of_2x2_is_correct() {
        // |1 2|
        // |3 4|  = 1*4 - 2*3 = -2
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        assert_eq!(m.determinant().unwrap(), -2.0);
    }

    #[test]
    fn determinant_of_identity_is_one() {
        let m = Matrix::new(3, 3, vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]).unwrap();
        assert_eq!(m.determinant().unwrap(), 1.0);
    }

    #[test]
    fn determinant_of_singular_matrix_is_zero() {
        // row 2 is a multiple of row 1 -> singular
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 2.0, 4.0]).unwrap();
        assert_eq!(m.determinant().unwrap(), 0.0);
    }

    #[test]
    fn determinant_of_non_square_matrix_is_error() {
        let m = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        assert!(m.determinant().is_err());
    }

    // ---------- inverse ----------

    #[test]
    fn inverse_of_2x2_is_correct() {
        // A = [4 7]      A^-1 = [ 0.6 -0.7]
        //     [2 6]             [-0.2  0.4]
        let m = Matrix::new(2, 2, vec![4.0, 7.0, 2.0, 6.0]).unwrap();
        let inv = m.inverse().unwrap();

        let expected = [0.6, -0.7, -0.2, 0.4];
        for (a, b) in inv.data().iter().zip(expected.iter()) {
            assert!((a - b).abs() < 1e-9, "expected {b}, got {a}");
        }
    }

    #[test]
    fn inverse_of_singular_matrix_is_error() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 2.0, 4.0]).unwrap();
        assert!(m.inverse().is_err());
    }

    #[test]
    fn inverse_of_non_square_matrix_is_error() {
        let m = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        assert!(m.inverse().is_err());
    }

    #[test]
    fn inverse_of_identity_is_identity() {
        let m = Matrix::new(2, 2, vec![1.0, 0.0, 0.0, 1.0]).unwrap();
        let inv = m.inverse().unwrap();
        assert_eq!(inv.data(), &[1.0, 0.0, 0.0, 1.0]);
    }
}
