use core::{
    fmt::{Display, Write as _},
    hash::Hash,
    ops::Add,
};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use super::grid::{Grid, index::GridIndex as _};

type NodeIndex = usize;

pub trait NodeId: Copy + Eq + Hash + Ord {}
impl<N: Copy + Eq + Hash + Ord> NodeId for N {}

/// `curr_to_neighbor_comparison` is a function that
///  has as arguments the current node and the neighbor node of the grid
/// and has to determine if these nodes have a edge in the graph.
pub fn build_graph4<T, G, F>(grid: &G, curr_to_neighbor_comparison: F) -> Vec<Vec<NodeIndex>>
where
    T: Clone,
    G: Grid<T>,
    F: Fn(&T, &T) -> bool,
{
    let mut vec = Vec::with_capacity(grid.len());
    for i in grid.all_indices() {
        let x = grid
            .get_neigbors4(i)
            .filter(|(_, val)| {
                curr_to_neighbor_comparison(
                    grid.get(i)
                        .expect("cant fail. Is checked to exist by get_neigbors4"),
                    val,
                )
            })
            .map(|(idx, _)| idx.to_flat_index(grid))
            .collect();
        vec.push(x);
    }
    vec
}

/// `curr_to_neighbor_comparison` is a function that
///  has as arguments the current node and the neighbor node of the grid
/// and has to determine if these nodes have a edge in the graph and the weight.
pub fn build_graph4_special<T, W, G, F>(grid: &G, curr_to_neighbor_comparison: F) -> Special<W>
where
    T: Clone,
    W: Copy,
    G: Grid<T>,
    F: Fn(&T, &T) -> Option<W> + Copy,
{
    Special::from_edges(grid.all_indices().flat_map(|from| {
        grid.get_neigbors4(from)
            .filter_map(move |(to_ind, to_val)| {
                curr_to_neighbor_comparison(
                    grid.get(from).expect("all_indices already checked that"),
                    to_val,
                )
                .map(|w| (from.to_flat_index(grid), to_ind.to_flat_index(grid), w))
            })
    }))
}

/// `curr_to_neighbor_comparison` is a function that
///  has as arguments the current node and the neighbor node of the grid
/// and has to determine if these nodes have a edge in the graph.
pub fn build_graph8<T, G, F>(grid: &G, curr_to_neighbor_comparison: F) -> Vec<Vec<NodeIndex>>
where
    T: Clone,
    G: Grid<T>,
    F: Fn(&T, &T) -> bool,
{
    let mut vec = Vec::with_capacity(grid.len());
    for i in grid.all_indices() {
        let x = grid
            .get_neigbors8(i)
            .filter(|(_, val)| {
                curr_to_neighbor_comparison(
                    grid.get(i)
                        .expect("cant fail. Is checked to exist by get_neigbors8"),
                    val,
                )
            })
            .map(|(idx, _)| idx.to_flat_index(grid))
            .collect();
        vec.push(x);
    }
    vec
}

pub trait WithoutWeights: Graph + Sized {
    fn add_edge(&mut self, from: Self::Node, to: Self::Node);
    fn from_edges<I>(it: I) -> Self
    where
        I: Iterator<Item = (Self::Node, Self::Node)>,
    {
        let mut g = Self::new();
        it.for_each(|(from, to)| g.add_edge(from, to));
        g
    }
}

pub trait WithWeights<T>: Graph + Sized
where
    T: Copy,
{
    fn weight(&self, from: Self::Node, to: Self::Node) -> Option<T>;
    fn add_edge(&mut self, from: Self::Node, to: Self::Node, weight: T);
    fn from_edges<I>(it: I) -> Self
    where
        I: Iterator<Item = (Self::Node, Self::Node, T)>,
    {
        let mut g = Self::new();
        it.for_each(|(from, to, weight)| g.add_edge(from, to, weight));
        g
    }
    #[must_use = "unecessary work"]
    fn reversed(&self) -> Self {
        Self::from_edges(self.nodes().flat_map(|u| {
            self.outgoing(u)
                .map(move |v| (v, u, self.weight(u, v).expect("Kante existiert")))
        }))
    }
    fn dijkstra_distances(
        &self,
        start: Self::Node,
        end: Option<Self::Node>, // Optional early stopping criterion
    ) -> HashMap<Self::Node, T>
    where
        T: Add<Output = T> + Default + Ord,
    {
        let mut dist = HashMap::new();
        let mut heap = BinaryHeap::new();
        let mut visited = HashSet::new();

        dist.insert(start, T::default());
        heap.push(State {
            cost: T::default(),
            position: start,
        });

        while let Some(State { cost, position }) = heap.pop() {
            if !visited.insert(position) {
                continue;
            }

            // Stop early if the target node is reached
            if let Some(target) = end
                && position == target
            {
                break;
            }

            for v in self.outgoing(position) {
                let weight = self.weight(position, v).unwrap();
                let next = State {
                    cost: cost + weight,
                    position: v,
                };

                if dist.get(&v).is_none_or(|&current| next.cost < current) {
                    dist.insert(v, next.cost);
                    heap.push(next);
                }
            }
        }

        dist
    }

    fn dijkstra_shortest_path(
        &self,
        start: Self::Node,
        end: Self::Node, // Required ending node
    ) -> (HashMap<Self::Node, T>, Vec<Self::Node>)
    where
        T: Add<Output = T> + Default + Ord,
    {
        let mut dist = HashMap::new();
        let mut paths: HashMap<Self::Node, Vec<Self::Node>> = HashMap::new();
        let mut heap = BinaryHeap::new();
        let mut visited = HashSet::new();

        dist.insert(start, T::default());
        paths.insert(start, vec![start]);
        heap.push(State {
            cost: T::default(),
            position: start,
        });

        while let Some(State { cost, position }) = heap.pop() {
            if !visited.insert(position) {
                continue;
            }

            // Stop when the target node is reached
            if position == end {
                break;
            }

            for v in self.outgoing(position) {
                let u = position;
                let weight = self.weight(u, v).unwrap();
                let next = State {
                    cost: cost + weight,
                    position: v,
                };

                if dist.get(&v).is_none_or(|&current| next.cost < current) {
                    dist.insert(v, next.cost);
                    heap.push(next);

                    let mut new_path = paths[&u].clone();
                    new_path.push(v);
                    paths.insert(v, new_path);
                }
            }
        }

        (dist, paths.remove(&end).unwrap_or_default())
    }

    fn all_pairs_shortest_distances(&self) -> HashMap<(Self::Node, Self::Node), T>
    where
        T: Add<Output = T> + Default + Ord,
    {
        let mut result = HashMap::new();

        for u in self.nodes() {
            for (v, d) in self.dijkstra_distances(u, None) {
                if u != v {
                    result.insert((u, v), d);
                }
            }
        }

        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct State<T, N> {
    cost: T,
    position: N,
}
impl<T: Ord, N: Ord> Ord for State<T, N> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        // umgedreht -> Min-Heap; Tie-Break über position, damit konsistent mit Eq
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}
impl<T: Ord, N: Ord> PartialOrd for State<T, N> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

pub trait Graph {
    type Node: NodeId;

    fn new() -> Self;
    fn incoming(&self, index: Self::Node) -> impl Iterator<Item = Self::Node>;
    fn outgoing(&self, index: Self::Node) -> impl Iterator<Item = Self::Node>;
    fn nodes_count(&self) -> usize;
    fn nodes(&self) -> impl Iterator<Item = Self::Node>;
    fn edges_count(&self) -> usize;
    fn remove_edge(&mut self, from: Self::Node, to: Self::Node) -> bool;

    fn connected_components(&self) -> Vec<HashSet<Self::Node>> {
        let mut visited = HashSet::new();
        let mut components = Vec::new();

        for start in self.nodes() {
            if visited.contains(&start) {
                continue;
            }

            let mut component = HashSet::new();
            let mut queue = VecDeque::new();
            queue.push_back(start);
            visited.insert(start);

            while let Some(node) = queue.pop_front() {
                component.insert(node);
                for neigh in self.outgoing(node).chain(self.incoming(node)) {
                    if visited.insert(neigh) {
                        queue.push_back(neigh);
                    }
                }
            }

            components.push(component);
        }

        components
    }

    fn all_paths(&self, start: Self::Node, end: Self::Node) -> Vec<Vec<Self::Node>>
    where
        Self: Sized,
    {
        let mut result = Vec::new();
        let mut path = Vec::new();
        dfs(self, start, end, &mut path, &mut result);
        result
    }
    fn count_paths(&self, start: Self::Node, end: Self::Node) -> u64
    where
        Self: Sized,
    {
        fn go<G>(graph: &G, current: G::Node, end: G::Node, memo: &mut HashMap<G::Node, u64>) -> u64
        where
            G: Graph,
        {
            if current == end {
                return 1;
            }
            if let Some(&c) = memo.get(&current) {
                return c;
            }
            let c = graph
                .outgoing(current)
                .map(|n| go(graph, n, end, memo))
                .sum();
            memo.insert(current, c);
            c
        }

        debug_assert!(self.is_dag(), "has to be a DAG");
        go(self, start, end, &mut HashMap::new())
    }
    fn to_dot<F, G>(
        &self,
        undirected: bool,
        node_label_fn: Option<F>,
        edge_label_fn: Option<G>,
    ) -> String
    where
        F: Fn(Self::Node) -> String,
        G: Fn(Self::Node, Self::Node) -> String,
        Self::Node: Display,
    {
        fn escape(s: &str) -> String {
            s.replace('\\', "\\\\").replace('"', "\\\"")
        }

        let mut dot = if undirected {
            String::from("graph G {\n")
        } else {
            String::from("digraph G {\n")
        };

        let ids: HashMap<Self::Node, usize> =
            self.nodes().enumerate().map(|(i, n)| (n, i)).collect();

        for node in self.nodes() {
            let label = node_label_fn
                .as_ref()
                .map_or_else(|| node.to_string(), |f| f(node));
            writeln!(dot, "    {} [label=\"{}\"];", ids[&node], escape(&label)).expect("cant fail");
        }

        let mut edges = HashSet::new();
        for node in self.nodes() {
            for neighbor in self.outgoing(node) {
                let edge = if undirected && neighbor < node {
                    (neighbor, node)
                } else {
                    (node, neighbor)
                };
                if edges.insert(edge) {
                    let label = edge_label_fn
                        .as_ref()
                        .map_or_else(String::new, |f| f(edge.0, edge.1));
                    writeln!(
                        dot,
                        "    {} {} {} [label=\"{}\"];",
                        ids[&edge.0],
                        if undirected { "--" } else { "->" },
                        ids[&edge.1],
                        escape(&label)
                    )
                    .expect("cant fail");
                }
            }
        }

        dot.push_str("}\n");
        dot
    }

    fn bron_kerbosch1(&self) -> Vec<HashSet<Self::Node>>
    where
        Self: Sized,
    {
        fn recurse<G>(
            graph: &G,
            r: &HashSet<G::Node>,
            p: &mut HashSet<G::Node>,
            x: &mut HashSet<G::Node>,
            all_cliques: &mut Vec<HashSet<G::Node>>,
        ) where
            G: Graph,
        {
            if p.is_empty() && x.is_empty() {
                // Report R as a maximal clique
                all_cliques.push(r.clone());
                return;
            }

            // Iterate over a copy of P to allow mutation of P during iteration
            for v in p.clone() {
                // R ⋃ {v}
                let mut new_r = r.clone();
                new_r.insert(v);

                // P ⋂ N(v)
                let mut new_p: HashSet<_> = graph.outgoing(v).filter(|n| p.contains(n)).collect();
                // X ⋂ N(v)
                let mut new_x: HashSet<_> = graph.outgoing(v).filter(|n| x.contains(n)).collect();

                recurse(graph, &new_r, &mut new_p, &mut new_x, all_cliques);

                // P := P \ {v}
                p.remove(&v);

                // X := X ⋃ {v}
                x.insert(v);
            }
        }

        let mut all_cliques = Vec::new();
        let mut p: HashSet<_> = self.nodes().collect();
        recurse(
            self,
            &HashSet::new(),
            &mut p,
            &mut HashSet::new(),
            &mut all_cliques,
        );
        all_cliques
    }

    fn topologocal_order(&self) -> Vec<Self::Node>
    where
        Self: Clone + Sized,
    {
        debug_assert!(self.is_dag());
        let mut graph = self.clone();
        let mut s = graph
            .nodes()
            .filter(|n| graph.incoming(*n).next().is_none())
            .collect::<Vec<_>>();
        let mut l = Vec::with_capacity(graph.nodes_count());
        while let Some(n) = s.pop() {
            l.push(n);
            let o = graph.outgoing(n).collect::<Vec<_>>();
            for m in o {
                graph.remove_edge(n, m);
                if graph.incoming(m).next().is_none() {
                    s.push(m);
                }
            }
        }
        assert!(graph.edges_count() == 0, "Graph has a cycle");
        l
    }

    fn is_dag(&self) -> bool
    where
        Self: Sized,
    {
        fn has_cycle<G>(
            graph: &G,
            current: G::Node,
            visited: &mut HashSet<G::Node>,
            stack: &mut HashSet<G::Node>,
        ) -> bool
        where
            G: Graph,
        {
            visited.insert(current);
            stack.insert(current);

            for neighbor in graph.outgoing(current) {
                if !visited.contains(&neighbor) {
                    if has_cycle(graph, neighbor, visited, stack) {
                        return true;
                    }
                } else if stack.contains(&neighbor) {
                    return true;
                }
            }

            stack.remove(&current);
            false
        }

        let mut visited = HashSet::new();
        let mut stack = HashSet::new();

        !self
            .nodes()
            .any(|n| !visited.contains(&n) && has_cycle(self, n, &mut visited, &mut stack))
    }
}

fn dfs<G>(
    graph: &G,
    current: G::Node,
    end: G::Node,
    path: &mut Vec<G::Node>,
    result: &mut Vec<Vec<G::Node>>,
) where
    G: Graph,
{
    path.push(current);

    if current == end {
        result.push(path.clone());
    } else {
        for neighbor in graph.outgoing(current) {
            if !path.contains(&neighbor) {
                dfs(graph, neighbor, end, path, result);
            }
        }
    }

    path.pop();
}

impl WithoutWeights for Vec<Vec<NodeIndex>> {
    fn add_edge(&mut self, from: NodeIndex, to: NodeIndex) {
        debug_assert!(!self[from].contains(&to));
        self[from].push(to);
    }
}

impl Graph for Vec<Vec<NodeIndex>> {
    type Node = NodeIndex;

    fn new() -> Self {
        vec![vec![]]
    }

    fn outgoing(&self, index: NodeIndex) -> impl Iterator<Item = NodeIndex> {
        self[index].iter().copied()
    }

    fn incoming(&self, index: NodeIndex) -> impl Iterator<Item = NodeIndex> {
        self.iter()
            .enumerate()
            .filter(move |(_, v)| v.contains(&index))
            .map(|(i, _)| i)
    }

    fn nodes_count(&self) -> usize {
        self.iter().flatten().collect::<HashSet<_>>().len()
    }

    fn edges_count(&self) -> usize {
        self.iter().map(Vec::len).sum()
    }

    fn nodes(&self) -> impl Iterator<Item = NodeIndex> {
        let mut vec = self
            .iter()
            .flatten()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        vec.sort_unstable();
        vec.into_iter()
    }

    fn remove_edge(&mut self, from: NodeIndex, to: NodeIndex) -> bool {
        self.get_mut(from)
            .and_then(|v| v.iter().position(|&x| x == to).map(|i| v.remove(i)))
            .is_some()
    }
}

#[derive(Debug, Clone)]
pub struct Special<T, N = NodeIndex> {
    adj_matrix: HashMap<N, HashSet<N>>,
    edges: HashMap<(N, N), T>,
}

impl<T, N: NodeId> Special<T, N> {
    pub fn remove_node(&mut self, index: N) -> bool {
        let incoming = self.incoming(index).collect::<Vec<_>>();
        let outgoing = self.outgoing(index).collect::<Vec<_>>();
        for incom in incoming {
            let x = self.edges.remove(&(incom, index));
            debug_assert!(x.is_some());
            let x = self.adj_matrix.get_mut(&incom).unwrap().remove(&index);
            debug_assert!(x);
        }
        for out in outgoing {
            let x = self.edges.remove(&(index, out));
            debug_assert!(x.is_some());
        }
        self.adj_matrix.remove(&index).is_some()
    }

    pub fn delete_edge(&mut self, from: N, to: N) -> bool {
        if self.edges.remove(&(from, to)).is_some() {
            let x = self.adj_matrix.get_mut(&from).unwrap().remove(&to);
            debug_assert!(x);
            true
        } else {
            debug_assert!(self.adj_matrix.get(&from).is_none_or(|x| !x.contains(&to)));
            false
        }
    }
}

impl<T, N: NodeId> Graph for Special<T, N> {
    type Node = N;

    fn new() -> Self {
        Self {
            adj_matrix: HashMap::new(),
            edges: HashMap::new(),
        }
    }

    fn outgoing(&self, index: N) -> impl Iterator<Item = N> {
        self.adj_matrix.get(&index).into_iter().flatten().copied()
    }

    fn incoming(&self, index: N) -> impl Iterator<Item = N> {
        self.adj_matrix
            .iter()
            .filter(move |(_, v)| v.contains(&index))
            .map(|(&i, _)| i)
    }

    fn nodes_count(&self) -> usize {
        self.nodes().count()
    }

    fn edges_count(&self) -> usize {
        self.edges.len()
    }

    fn nodes(&self) -> impl Iterator<Item = N> {
        let mut vec = self
            .adj_matrix
            .values()
            .flatten()
            .chain(self.adj_matrix.keys())
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        vec.sort_unstable();
        vec.into_iter()
    }

    fn remove_edge(&mut self, from: N, to: N) -> bool {
        if let Some(s) = self.adj_matrix.get_mut(&from) {
            s.remove(&to);
        }
        self.edges.remove(&(from, to)).is_some()
    }
}

impl<T: Copy, N: NodeId> WithWeights<T> for Special<T, N> {
    fn weight(&self, from: N, to: N) -> Option<T> {
        self.edges.get(&(from, to)).copied()
    }

    fn add_edge(&mut self, from: N, to: N, weight: T) {
        self.adj_matrix.entry(from).or_default().insert(to);
        self.edges.insert((from, to), weight);
    }
}
