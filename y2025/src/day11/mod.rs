use std::collections::{HashMap, HashSet};

pub fn puzzle1(input: &str) -> i64 {
    let mut num_paths = 0;

    let mut graph_map: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in input.lines() {
        let mut split = line.split(": ");
        let node = split.nth(0).unwrap();
        let connected = split.nth(0).unwrap().split(" ").collect();

        graph_map.insert(node, connected);
    }

    let mut node_stack: Vec<&str> = graph_map.get("you").unwrap().to_vec();

    // Do DFS
    while node_stack.len() > 0 {
        let current = node_stack.pop().unwrap();

        if current == "out" {
            num_paths += 1;
            continue;
        }

        let next_nodes = graph_map.get(current).unwrap();

        node_stack.extend(next_nodes);
    }

    num_paths
}

pub fn puzzle2(input: &str) -> i64 {
    let mut num_paths = 0;

    let mut graph_map: HashMap<&str, Vec<&str>> = HashMap::new();

    for line in input.lines() {
        let mut split = line.split(": ");
        let node = split.nth(0).unwrap();
        let connected = split.nth(0).unwrap().split(" ").collect();

        graph_map.insert(node, connected);
    }

    // Topological sort
    let mut topological_sort: Vec<&str> = vec![];
    let mut no_incoming_set: Vec<&str> = graph_map.get("svr").unwrap().to_vec();

    while no_incoming_set.len() > 0 {
        let current = no_incoming_set.pop().unwrap();

        topological_sort.push(current);
    }

    let mut node_stack: Vec<(&str, i64)> = graph_map
        .get("fft")
        .unwrap()
        .iter()
        .map(|string: &&str| (*string, 1))
        .collect();

    while node_stack.len() > 0 {
        let current = node_stack.pop().unwrap();

        let node = current.0;
        let mut count = current.1;

        let next_nodes: Vec<(&str, i64)> = graph_map
            .get(node)
            .unwrap()
            .iter()
            .map(|string: &&str| (*string, count))
            .collect();

        node_stack.extend(next_nodes);
    }

    num_paths
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");
    const EXAMPLE2: &str = include_str!("example2.txt");
    const INPUT: &str = include_str!("input.txt");

    #[test]
    fn test_day_11_puzzle1_example() {
        assert_eq!(puzzle1(EXAMPLE), 5);
    }

    #[test]
    fn test_day_11_puzzle1_input() {
        assert_eq!(puzzle1(INPUT), 786);
    }

    #[test]
    fn test_day_11_puzzle2_example2() {
        assert_eq!(puzzle2(EXAMPLE2), 2);
    }

    #[test]
    fn test_day_11_puzzle2_input() {
        assert_eq!(puzzle2(INPUT), 1539238860);
    }
}
