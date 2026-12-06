use crate::AnalysisHit;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CodeGraph {
    pub nodes: BTreeMap<String, GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub file: PathBuf,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub kind: String,
}

pub fn lookup(graph: &CodeGraph, query: &str) -> Vec<AnalysisHit> {
    let q = query.to_lowercase();
    let mut hits = Vec::new();
    for node in graph.nodes.values() {
        if node.name.to_lowercase().contains(&q) || node.id.to_lowercase().contains(&q) {
            hits.push(AnalysisHit {
                path: node.file.clone(),
                start_line: node.start_line,
                end_line: node.end_line,
                symbol: Some(node.name.clone()),
                kind: Some(node.kind.clone()),
                signature: None,
                score: if node.name.eq_ignore_ascii_case(query) {
                    100.0
                } else {
                    50.0
                },
                why: "graph-lookup".into(),
                snippet: None,
            });
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    hits
}

fn resolve_ids(graph: &CodeGraph, query: &str) -> Vec<String> {
    let q = query.to_lowercase();
    graph
        .nodes
        .values()
        .filter(|n| n.name.to_lowercase() == q || n.id.to_lowercase().contains(&q))
        .map(|n| n.id.clone())
        .collect()
}

pub fn callers(graph: &CodeGraph, query: &str, depth: usize) -> Vec<AnalysisHit> {
    neighbors_dir(graph, query, depth, true)
}

pub fn callees(graph: &CodeGraph, query: &str, depth: usize) -> Vec<AnalysisHit> {
    neighbors_dir(graph, query, depth, false)
}

fn neighbors_dir(graph: &CodeGraph, query: &str, depth: usize, incoming: bool) -> Vec<AnalysisHit> {
    let starts = resolve_ids(graph, query);
    let mut visited = BTreeSet::new();
    let mut queue: VecDeque<(String, usize)> = starts.into_iter().map(|id| (id, 0)).collect();
    let mut hits = Vec::new();

    while let Some((id, d)) = queue.pop_front() {
        if d >= depth.max(1) {
            continue;
        }
        for edge in &graph.edges {
            if edge.kind != "call" && edge.kind != "import" {
                continue;
            }
            let next = if incoming {
                if edge.to == id {
                    edge.from.clone()
                } else {
                    continue;
                }
            } else if edge.from == id {
                edge.to.clone()
            } else {
                continue;
            };
            if !visited.insert(next.clone()) {
                continue;
            }
            if let Some(node) = graph.nodes.get(&next) {
                hits.push(AnalysisHit {
                    path: node.file.clone(),
                    start_line: node.start_line,
                    end_line: node.end_line,
                    symbol: Some(node.name.clone()),
                    kind: Some(edge.kind.clone()),
                    signature: None,
                    score: (depth - d) as f64,
                    why: if incoming {
                        format!("caller depth={}", d + 1)
                    } else {
                        format!("callee depth={}", d + 1)
                    },
                    snippet: None,
                });
                queue.push_back((next, d + 1));
            }
        }
    }
    hits
}

pub fn neighbors(graph: &CodeGraph, query: &str) -> Vec<AnalysisHit> {
    let mut hits = callers(graph, query, 1);
    hits.extend(callees(graph, query, 1));
    hits
}

pub fn shortest_path(graph: &CodeGraph, from: &str, to: &str, limit: usize) -> Vec<String> {
    let starts = resolve_ids(graph, from);
    let goals: BTreeSet<String> = resolve_ids(graph, to).into_iter().collect();
    if starts.is_empty() || goals.is_empty() {
        return vec![];
    }

    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    for e in &graph.edges {
        adj.entry(e.from.clone()).or_default().push(e.to.clone());
    }

    for start in starts {
        let mut prev: HashMap<String, String> = HashMap::new();
        let mut q = VecDeque::new();
        q.push_back(start.clone());
        prev.insert(start.clone(), start.clone());
        let mut found = None;
        while let Some(cur) = q.pop_front() {
            if goals.contains(&cur) && cur != start {
                found = Some(cur);
                break;
            }
            if prev.len() > limit.max(32) {
                break;
            }
            for nxt in adj.get(&cur).into_iter().flatten() {
                if prev.contains_key(nxt) {
                    continue;
                }
                prev.insert(nxt.clone(), cur.clone());
                q.push_back(nxt.clone());
            }
        }
        if let Some(end) = found {
            let mut path = vec![end.clone()];
            let mut cur = end;
            while let Some(p) = prev.get(&cur) {
                if p == &cur {
                    break;
                }
                path.push(p.clone());
                cur = p.clone();
            }
            path.reverse();
            return path
                .into_iter()
                .filter_map(|id| graph.nodes.get(&id).map(|n| n.name.clone()))
                .collect();
        }
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_graph() -> CodeGraph {
        let mut graph = CodeGraph::default();
        graph.nodes.insert(
            "a".into(),
            GraphNode {
                id: "a".into(),
                name: "alpha_fn".into(),
                kind: "fn".into(),
                file: PathBuf::from("src/a.rs"),
                start_line: 1,
                end_line: 3,
            },
        );
        graph.nodes.insert(
            "b".into(),
            GraphNode {
                id: "b".into(),
                name: "beta_fn".into(),
                kind: "fn".into(),
                file: PathBuf::from("src/b.rs"),
                start_line: 1,
                end_line: 2,
            },
        );
        graph.edges.push(GraphEdge {
            from: "a".into(),
            to: "b".into(),
            kind: "call".into(),
        });
        graph
    }

    #[test]
    fn callers_find_edge() {
        let g = sample_graph();
        let c = callers(&g, "beta_fn", 1);
        assert!(!c.is_empty());
        assert_eq!(c[0].symbol.as_deref(), Some("alpha_fn"));
    }
}
