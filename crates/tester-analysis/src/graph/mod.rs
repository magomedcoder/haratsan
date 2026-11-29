pub mod cache;
pub mod extract;
pub mod legacy;
pub mod store;

use anyhow::Result;
use extract::GraphExtractor;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use store::GraphStore;
use tester_core::model::Symbol;

use crate::workspace_scan;

pub use legacy::{callers, callees, lookup, neighbors, shortest_path, CodeGraph, GraphEdge, GraphNode};

fn parse_location_lines(loc: &str) -> (usize, usize) {
    let (a, b) = loc.split_once('-').unwrap_or((loc, loc));
    let start = a.trim_start_matches('L').parse().unwrap_or(1);
    let end = b.trim_start_matches('L').parse().unwrap_or(start);
    (start, end)
}

fn norm_edge_kind(relation: &str) -> String {
    match relation {
        "calls" => "call".into(),
        "imports" => "import".into(),
        other => other.to_string(),
    }
}

pub fn store_to_code_graph(store: &GraphStore) -> CodeGraph {
    let mut graph = CodeGraph::default();
    for node in store.all_nodes() {
        let (start_line, end_line) = parse_location_lines(&node.source_location);
        graph.nodes.insert(
            node.id.clone(),
            GraphNode {
                id: node.id.clone(),
                name: node.label.clone(),
                kind: node.kind.clone(),
                file: PathBuf::from(&node.source_file),
                start_line,
                end_line,
            },
        );
    }
    for (from, to, edge) in store.all_edge_data() {
        graph.edges.push(GraphEdge {
            from,
            to,
            kind: norm_edge_kind(&edge.relation),
        });
    }
    graph
}

pub fn ensure_graph_store(root: &std::path::Path, enabled: bool) -> Result<GraphStore> {
    if !enabled {
        return Ok(GraphStore::new());
    }

    let path = cache::GraphCache::cache_path(root);
    let scan = workspace_scan::scan_workspace(root);

    let (mut cache, mut store) = cache::GraphCache::load(&path).unwrap_or((
        cache::GraphCache {
            file_hashes: HashMap::new(),
        },
        GraphStore::new(),
    ));

    let current: HashSet<&str> = scan.iter().map(|f| f.rel.as_str()).collect();
    let mut need_work = store.stats().node_count == 0;
    for f in &scan {
        if cache.is_stale(&f.rel, &f.hash) {
            need_work = true;
            break;
        }
    }
    if !need_work {
        for old in cache.file_hashes.keys() {
            if !current.contains(old.as_str()) {
                need_work = true;
                break;
            }
        }
    }

    if !need_work {
        return Ok(store);
    }

    let Ok(extractor) = GraphExtractor::new() else {
        return Ok(GraphStore::new());
    };

    for old in cache
        .file_hashes
        .keys()
        .cloned()
        .collect::<Vec<_>>()
    {
        if !current.contains(old.as_str()) {
            store.remove_nodes_for_file(&old);
        }
    }

    let mut new_hashes = HashMap::new();
    for file in &scan {
        new_hashes.insert(file.rel.clone(), file.hash.clone());
        if !cache.is_stale(&file.rel, &file.hash) {
            continue;
        }
        store.remove_nodes_for_file(&file.rel);
        let Ok(content) = std::fs::read_to_string(&file.path) else {
            continue;
        };
        let Ok((nodes, edges)) = extractor.extract_from_file(&file.path, &file.rel, &content) else {
            continue;
        };
        for n in nodes {
            store.add_node(n);
        }
        for e in edges {
            store.add_edge(e);
        }
    }

    store.rebuild_edges();
    cache.file_hashes = new_hashes;
    cache::GraphCache::save(&path, &store, &cache.file_hashes);
    Ok(store)
}

pub fn ensure_graph(root: &std::path::Path, symbols: &[Symbol], enabled: bool) -> Result<CodeGraph> {
    if !enabled {
        return Ok(CodeGraph::default());
    }

    let store = ensure_graph_store(root, true)?;
    if store.stats().node_count > 0 {
        return Ok(store_to_code_graph(&store));
    }

    legacy::ensure_graph_heuristic(root, symbols, true)
}
