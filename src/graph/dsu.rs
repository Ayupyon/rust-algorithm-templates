#![allow(dead_code)]

struct Dsu {
    f: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Self {
            f: (0..n).collect(),
        }
    }

    fn find(&mut self, x: usize) -> usize {
        let mut stk = vec![x];
        while let Some(&x) = stk.last()
            && self.f[x] != x
        {
            stk.push(self.f[x]);
        }
        let res = stk.pop().unwrap();
        while let Some(x) = stk.pop() {
            self.f[x] = res;
        }
        res
    }

    fn merge(&mut self, x: usize, y: usize) {
        let (fx, fy) = (self.find(x), self.find(y));
        if fx != fy {
            self.f[fy] = fx;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Dsu;

    #[test]
    fn empty_dsu_has_no_nodes() {
        assert!(Dsu::new(0).f.is_empty());
    }

    #[test]
    fn new_nodes_belong_to_distinct_sets() {
        for n in [1, 2, 8] {
            let mut dsu = Dsu::new(n);

            assert_eq!(dsu.f.len(), n);
            for node in 0..n {
                assert_eq!(dsu.find(node), node);
            }
        }
    }

    #[test]
    fn merge_joins_whole_components_using_non_root_nodes() {
        let mut dsu = Dsu::new(7);
        dsu.merge(0, 1);
        dsu.merge(2, 3);
        dsu.merge(4, 5);

        dsu.merge(1, 3);

        let root = dsu.find(0);
        for node in 1..4 {
            assert_eq!(dsu.find(node), root);
        }
        assert_eq!(dsu.find(4), dsu.find(5));
        assert_ne!(dsu.find(4), root);
        assert_ne!(dsu.find(6), root);
        assert_ne!(dsu.find(6), dsu.find(4));

        dsu.merge(3, 5);
        dsu.merge(6, 1);

        let root = dsu.find(0);
        for node in 1..7 {
            assert_eq!(dsu.find(node), root);
        }
    }

    #[test]
    fn self_repeated_and_reversed_merges_preserve_connectivity() {
        let mut singleton = Dsu::new(1);
        singleton.merge(0, 0);
        assert_eq!(singleton.find(0), 0);

        let mut dsu = Dsu::new(4);
        dsu.merge(0, 1);
        dsu.merge(1, 2);
        let root = dsu.find(0);

        for (x, y) in [(0, 1), (1, 0), (2, 0), (1, 2), (2, 2), (3, 3)] {
            dsu.merge(x, y);

            for node in 0..3 {
                assert_eq!(dsu.find(node), root);
            }
            assert_eq!(dsu.find(3), 3);
            assert_ne!(dsu.find(3), root);
        }
    }

    #[test]
    fn find_compresses_every_node_on_a_chain() {
        let n = 64;
        let mut dsu = Dsu::new(n);
        for node in 1..n {
            dsu.merge(node, node - 1);
        }
        for node in 0..n - 1 {
            assert_eq!(dsu.f[node], node + 1);
        }

        assert_eq!(dsu.find(0), n - 1);
        assert!(dsu.f.iter().all(|&parent| parent == n - 1));
        assert_eq!(dsu.find(0), n - 1);
        assert_eq!(dsu.find(n - 1), n - 1);
    }

    #[test]
    fn generated_merges_match_a_component_label_model() {
        let mut random_state = 42_u64;
        for n in [2, 7, 16, 31] {
            let mut dsu = Dsu::new(n);
            let mut labels: Vec<_> = (0..n).collect();

            for step in 0..128 {
                random_state = random_state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let x = (random_state >> 32) as usize % n;
                random_state = random_state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let y = (random_state >> 32) as usize % n;

                dsu.merge(x, y);
                let (old_label, new_label) = (labels[y], labels[x]);
                for label in &mut labels {
                    if *label == old_label {
                        *label = new_label;
                    }
                }

                for a in 0..n {
                    for b in 0..n {
                        assert_eq!(
                            dsu.find(a) == dsu.find(b),
                            labels[a] == labels[b],
                            "incorrect connectivity for ({a}, {b}) after merge({x}, {y}) \
                             at step {step} with {n} nodes"
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn find_on_empty_dsu_panics() {
        Dsu::new(0).find(0);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn find_at_node_count_panics() {
        Dsu::new(3).find(3);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn merge_with_invalid_first_node_panics() {
        Dsu::new(3).merge(3, 0);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn merge_with_invalid_second_node_panics() {
        Dsu::new(3).merge(0, 3);
    }
}
