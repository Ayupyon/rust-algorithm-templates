#![allow(dead_code)]

pub fn calc_directed_euler_path(mut g: Vec<Vec<usize>>) -> Vec<usize> {
    let n = g.len();
    let m: usize = g.iter().map(|arr| arr.len()).sum();
    if m == 0 {
        return Vec::new();
    }

    let mut in_deg = vec![0; n];
    for neighbors in &g {
        for &v in neighbors {
            in_deg[v] += 1;
        }
    }

    let mut start = 0;
    let mut odd_cnt = 0;
    for u in 0..n {
        assert!(g[u].len().abs_diff(in_deg[u]) <= 1);
        if g[u].len() != in_deg[u] {
            odd_cnt += 1;
            assert!(odd_cnt <= 2);
            if g[u].len() > in_deg[u] {
                start = u;
            }
        }
    }

    // Skip isolate node when we don't find a node of odd degree
    while g[start].len() == 0 {
        start += 1;
    }

    let mut stk = vec![start];
    let mut res = Vec::with_capacity(m + 1);
    while let Some(&u) = stk.last() {
        if let Some(v) = g[u].pop() {
            stk.push(v);
        } else {
            res.push(stk.pop().unwrap());
        }
    }

    assert!(res.len() == m + 1);
    res.reverse();
    res
}

// In undirected graph, the adjacent list of input graph for each node u are list of (neighbor_v,
// edge_id), assert edge_id in [0, m).
pub fn calc_euler_path(mut g: Vec<Vec<(usize, usize)>>) -> Vec<usize> {
    let n = g.len();
    let m: usize = g.iter().map(|arr| arr.len()).sum();
    if m == 0 {
        return Vec::new();
    }

    let mut start = 0;
    let mut odd_cnt = 0;
    for u in 0..n {
        if g[u].len() % 2 == 1 {
            odd_cnt += 1;
            assert!(odd_cnt <= 2);
            if odd_cnt == 1 {
                start = u;
            }
        }
    }

    // Skip isolate node when we don't find a node of odd degree
    while g[start].len() == 0 {
        start += 1;
    }

    let mut stk = vec![start];
    let mut res = Vec::with_capacity(m + 1);
    let mut vis = vec![false; m];
    while let Some(&u) = stk.last() {
        while let Some(&(_, e)) = g[u].last()
            && vis[e]
        {
            g[u].pop();
        }
        if let Some((v, e)) = g[u].pop() {
            stk.push(v);
            vis[e] = true;
        } else {
            res.push(stk.pop().unwrap());
        }
    }

    assert!(res.len() == m / 2 + 1);
    res.reverse();
    res
}

#[cfg(test)]
mod tests {
    use super::{calc_directed_euler_path, calc_euler_path};

    fn directed_graph(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
        let mut g = vec![Vec::new(); n];
        for &(u, v) in edges {
            g[u].push(v);
        }
        g
    }

    fn undirected_graph(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<(usize, usize)>> {
        let mut g = vec![Vec::new(); n];
        for (id, &(u, v)) in edges.iter().enumerate() {
            g[u].push((v, id));
            g[v].push((u, id));
        }
        g
    }

    fn assert_uses_every_edge(n: usize, edges: &[(usize, usize)], path: &[usize], directed: bool) {
        if edges.is_empty() {
            assert!(path.is_empty());
            return;
        }

        assert_eq!(
            path.len(),
            edges.len() + 1,
            "edges={edges:?}, path={path:?}"
        );
        assert!(path.iter().all(|&u| u < n));

        // Consume the original edge multiset, independently of adjacency order or IDs.
        let mut remaining = edges.to_vec();
        for step in path.windows(2) {
            let index = remaining
                .iter()
                .position(|&(u, v)| {
                    (u == step[0] && v == step[1]) || (!directed && v == step[0] && u == step[1])
                })
                .unwrap_or_else(|| {
                    panic!("missing or reused edge {step:?}: edges={edges:?}, path={path:?}")
                });
            remaining.swap_remove(index);
        }
        assert!(remaining.is_empty());
    }

    #[test]
    fn graphs_without_edges_return_empty_paths() {
        for n in [0, 1, 5] {
            assert!(calc_directed_euler_path(vec![Vec::new(); n]).is_empty());
            assert!(calc_euler_path(vec![Vec::new(); n]).is_empty());
        }
    }

    #[test]
    fn undirected_single_edge_is_used_once() {
        let edges = [(0, 1)];
        let path = calc_euler_path(undirected_graph(2, &edges));
        assert_uses_every_edge(2, &edges, &path, false);
    }

    #[test]
    fn undirected_open_path_starts_at_an_odd_vertex_even_with_cycles() {
        let edges = [(3, 4), (4, 5), (5, 3), (3, 1), (1, 2)];
        let path = calc_euler_path(undirected_graph(6, &edges));
        assert_uses_every_edge(6, &edges, &path, false);
        assert!(matches!((path[0], *path.last().unwrap()), (2, 3) | (3, 2)));
    }

    #[test]
    fn undirected_circuit_skips_isolated_vertices() {
        let edges = [(1, 2), (2, 3), (3, 1)];
        let path = calc_euler_path(undirected_graph(5, &edges));
        assert_uses_every_edge(5, &edges, &path, false);
        assert_eq!(path.first(), path.last());
    }

    #[test]
    fn undirected_parallel_edges_keep_distinct_ids() {
        for count in 2..=5 {
            let edges = vec![(0, 1); count];
            let path = calc_euler_path(undirected_graph(2, &edges));
            assert_uses_every_edge(2, &edges, &path, false);
            assert_eq!(path.first() == path.last(), count % 2 == 0);
        }
    }

    #[test]
    fn undirected_self_loops_are_used_once_each() {
        let cases = [
            vec![(1, 1)],
            vec![(1, 1), (1, 1)],
            vec![(1, 1), (1, 1), (1, 2), (2, 2)],
        ];
        for edges in cases {
            let path = calc_euler_path(undirected_graph(4, &edges));
            assert_uses_every_edge(4, &edges, &path, false);
        }
    }

    #[test]
    fn undirected_edge_ids_can_be_sparse_and_out_of_order() {
        let edges = [(1, 2), (1, 2), (1, 1), (2, 2)];
        let mut g = undirected_graph(4, &edges);
        for neighbors in &mut g {
            for (_, id) in neighbors.iter_mut() {
                *id = 2 * (edges.len() - 1 - *id) + 1;
            }
            neighbors.reverse();
        }
        let path = calc_euler_path(g);
        assert_uses_every_edge(4, &edges, &path, false);
    }

    #[test]
    fn directed_open_path_starts_at_the_outdegree_surplus_vertex() {
        let edges = [(2, 1), (1, 2), (2, 3), (3, 4)];
        let path = calc_directed_euler_path(directed_graph(6, &edges));
        assert_uses_every_edge(6, &edges, &path, true);
        assert_eq!(path.first(), Some(&2));
        assert_eq!(path.last(), Some(&4));
    }

    #[test]
    fn directed_circuit_skips_isolated_vertices() {
        let edges = [(1, 2), (2, 3), (3, 1)];
        let path = calc_directed_euler_path(directed_graph(5, &edges));
        assert_uses_every_edge(5, &edges, &path, true);
        assert_eq!(path.first(), path.last());
    }

    #[test]
    fn directed_cycles_are_spliced_before_an_early_terminal_edge() {
        let edges = [(0, 1), (1, 0), (0, 2)];
        let path = calc_directed_euler_path(directed_graph(3, &edges));
        assert_uses_every_edge(3, &edges, &path, true);
        assert_eq!(path.first(), Some(&0));
        assert_eq!(path.last(), Some(&2));
    }

    #[test]
    fn directed_parallel_edges_and_self_loops_preserve_multiplicity() {
        let cases = [
            vec![(0, 0)],
            vec![(0, 0), (0, 0)],
            vec![(0, 0), (0, 1), (0, 1), (1, 0), (1, 0), (1, 1)],
        ];
        for edges in cases {
            let path = calc_directed_euler_path(directed_graph(2, &edges));
            assert_uses_every_edge(2, &edges, &path, true);
        }
    }

    #[test]
    fn generated_walks_use_every_edge_in_both_graph_types() {
        let mut random_state = 42_u64;
        for n in 1..=10 {
            for edge_count in 0..=40 {
                // The generating walk proves existence, without prescribing output order.
                let mut edges = Vec::new();
                let mut u = n - 1;
                for _ in 0..edge_count {
                    random_state = random_state
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1);
                    let v = (random_state >> 32) as usize % n;
                    edges.push((u, v));
                    u = v;
                }

                let directed = calc_directed_euler_path(directed_graph(n, &edges));
                assert_uses_every_edge(n, &edges, &directed, true);
                let undirected = calc_euler_path(undirected_graph(n, &edges));
                assert_uses_every_edge(n, &edges, &undirected, false);
            }
        }
    }

    #[test]
    #[should_panic]
    fn undirected_graph_with_four_odd_vertices_is_rejected() {
        calc_euler_path(undirected_graph(4, &[(0, 1), (0, 2), (0, 3)]));
    }

    #[test]
    #[should_panic]
    fn undirected_disconnected_edge_components_are_rejected() {
        calc_euler_path(undirected_graph(2, &[(0, 0), (1, 1)]));
    }

    #[test]
    #[should_panic]
    fn directed_degree_difference_greater_than_one_is_rejected() {
        calc_directed_euler_path(directed_graph(3, &[(0, 1), (0, 2)]));
    }

    #[test]
    #[should_panic]
    fn directed_multiple_open_paths_are_rejected() {
        calc_directed_euler_path(directed_graph(4, &[(0, 1), (2, 3)]));
    }

    #[test]
    #[should_panic]
    fn directed_disconnected_edge_components_are_rejected() {
        calc_directed_euler_path(directed_graph(2, &[(0, 0), (1, 1)]));
    }
}
