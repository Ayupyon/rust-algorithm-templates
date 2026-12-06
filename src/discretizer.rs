#![allow(dead_code)]

struct Discretizer<T: Ord + Clone> {
    arr: Vec<T>,
}

impl<T: Ord + Clone> Discretizer<T> {
    pub fn from(mut arr: Vec<T>) -> Self {
        arr.sort_unstable();
        arr.dedup();
        Self { arr }
    }

    pub fn from_slice(arr: &[T]) -> Self {
        let arr = arr.to_vec();
        Self::from(arr)
    }

    pub fn len(&self) -> usize {
        self.arr.len()
    }

    pub fn get_index(&self, x: &T) -> Option<usize> {
        Some(self.arr.binary_search(x).ok()?)
    }

    pub fn get_element(&self, i: usize) -> &T {
        assert!(i < self.arr.len());
        &self.arr[i]
    }
}

#[cfg(test)]
mod tests {
    use super::Discretizer;

    #[test]
    fn from_vec_empty_input_has_no_indices() {
        let discretizer = Discretizer::<i32>::from(Vec::new());

        assert_eq!(discretizer.len(), 0);
        assert_eq!(discretizer.get_index(&0), None);
    }

    #[test]
    fn from_vec_maps_values_to_sorted_unique_indices() {
        for (input, expected) in [
            (vec![42], vec![42]),
            (vec![42, 42, 42], vec![42]),
            (vec![-10, 0, 10], vec![-10, 0, 10]),
            (
                vec![7, -3, 0, 7, i32::MAX, -3, i32::MIN, 0],
                vec![i32::MIN, -3, 0, 7, i32::MAX],
            ),
        ] {
            let discretizer = Discretizer::from(input);

            assert_eq!(discretizer.len(), expected.len());
            for (index, value) in expected.iter().enumerate() {
                assert_eq!(discretizer.get_index(value), Some(index));
                assert_eq!(discretizer.get_element(index), value);
            }
            assert_eq!(discretizer.get_index(&1), None);
        }
    }

    #[test]
    fn from_vec_accepts_owned_non_copy_elements() {
        let discretizer = Discretizer::from(vec![
            String::from("pear"),
            String::from("apple"),
            String::from("pear"),
        ]);

        assert_eq!(discretizer.len(), 2);
        assert_eq!(discretizer.get_index(&String::from("apple")), Some(0));
        assert_eq!(discretizer.get_index(&String::from("pear")), Some(1));
        assert_eq!(discretizer.get_element(0), "apple");
        assert_eq!(discretizer.get_element(1), "pear");
    }

    #[test]
    fn from_slice_only_includes_elements_in_selected_range() {
        let input = [99, 7, -3, 7, 100];
        let discretizer = Discretizer::from_slice(&input[1..4]);

        assert_eq!(discretizer.len(), 2);
        assert_eq!(discretizer.get_index(&-3), Some(0));
        assert_eq!(discretizer.get_index(&7), Some(1));
        assert_eq!(discretizer.get_element(0), &-3);
        assert_eq!(discretizer.get_element(1), &7);
        assert_eq!(discretizer.get_index(&99), None);
        assert_eq!(discretizer.get_index(&100), None);
        assert_eq!(input, [99, 7, -3, 7, 100]);
    }

    #[test]
    fn empty_input_has_no_indices() {
        let discretizer = Discretizer::<i32>::from_slice(&[]);

        assert_eq!(discretizer.len(), 0);
        assert_eq!(discretizer.get_index(&0), None);
    }

    #[test]
    fn unsorted_duplicates_map_to_sorted_unique_indices() {
        let input = [7, -3, 0, 7, i32::MAX, -3, i32::MIN, 0];
        let discretizer = Discretizer::from_slice(&input);
        let expected = [i32::MIN, -3, 0, 7, i32::MAX];

        assert_eq!(discretizer.len(), expected.len());
        for (index, value) in expected.iter().enumerate() {
            assert_eq!(discretizer.get_index(value), Some(index));
            assert_eq!(discretizer.get_element(index), value);
        }
        for value in &input {
            let index = discretizer.get_index(value).unwrap();
            assert_eq!(discretizer.get_element(index), value);
        }
    }

    #[test]
    fn singleton_and_repeated_values_have_one_index() {
        for input in [&[42][..], &[42, 42, 42][..]] {
            let discretizer = Discretizer::from_slice(input);

            assert_eq!(discretizer.len(), 1);
            assert_eq!(discretizer.get_index(&42), Some(0));
            assert_eq!(discretizer.get_element(0), &42);
        }
    }

    #[test]
    fn missing_values_before_between_and_after_elements_have_no_index() {
        let discretizer = Discretizer::from_slice(&[-10, 0, 10]);

        for value in [-11, -5, 5, 11] {
            assert_eq!(discretizer.get_index(&value), None);
        }
    }

    #[test]
    fn owns_clones_of_non_copy_elements_without_changing_input() {
        let mut input = vec![
            String::from("pear"),
            String::from("apple"),
            String::from("pear"),
        ];
        let discretizer = Discretizer::from_slice(&input);

        assert_eq!(input, ["pear", "apple", "pear"]);
        input[1].clear();
        drop(input);

        assert_eq!(discretizer.len(), 2);
        assert_eq!(discretizer.get_index(&String::from("apple")), Some(0));
        assert_eq!(discretizer.get_index(&String::from("pear")), Some(1));
        assert_eq!(discretizer.get_element(0), "apple");
        assert_eq!(discretizer.get_element(1), "pear");
    }

    #[test]
    #[should_panic]
    fn accessing_an_element_of_empty_input_panics() {
        Discretizer::<i32>::from_slice(&[]).get_element(0);
    }

    #[test]
    #[should_panic]
    fn accessing_index_equal_to_unique_length_panics() {
        let discretizer = Discretizer::from_slice(&[5, 5, 1]);

        discretizer.get_element(discretizer.len());
    }
}
