//! Elephant Memory: a permanent, knowledge-graph-powered memory engine.
//!
//! Rust port of the original C++ Elephant Memory library. Exposes an
//! idiomatic Rust API plus a C-compatible FFI (see the `ffi` module).

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt;

/// A node in the knowledge graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entity {
    pub id: String,
    pub name: String,
    /// Category / classification. Named `type_` because `type` is a keyword.
    pub type_: String,
}

impl Entity {
    pub fn new(id: impl Into<String>, name: impl Into<String>, type_: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            type_: type_.into(),
        }
    }
}

/// An edge connecting two entities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relationship {
    pub from: String,
    pub relation: String,
    pub to: String,
}

impl Relationship {
    pub fn new(from: impl Into<String>, relation: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            relation: relation.into(),
            to: to.into(),
        }
    }
}

/// A knowledge-graph-powered memory engine.
#[derive(Debug, Default)]
pub struct ElephantMemory {
    entities: BTreeMap<String, Entity>,
    relationships: Vec<Relationship>,
    // Combinatorial indexes over the 3-position triple (from, relation, to).
    // Each index maps a key to relationship indices, so queries can enumerate
    // only the matching subset instead of scanning all relationships.
    out_index: HashMap<String, Vec<usize>>,           // from -> rel ids
    in_index: HashMap<String, Vec<usize>>,            // to -> rel ids
    rel_index: HashMap<String, Vec<usize>>,           // relation -> rel ids
    out_rel_index: HashMap<(String, String), Vec<usize>>, // (from, relation) -> rel ids
    rel_in_index: HashMap<(String, String), Vec<usize>>,  // (relation, to) -> rel ids
    out_in_index: HashMap<(String, String), Vec<usize>>,  // (from, to) -> rel ids
}

impl ElephantMemory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entity(&mut self, id: impl Into<String>, name: impl Into<String>, type_: impl Into<String>) {
        let id = id.into();
        self.entities.insert(id.clone(), Entity::new(id, name, type_));
    }

    #[allow(non_snake_case)]
    pub fn addEntity(&mut self, id: impl Into<String>, name: impl Into<String>, type_: impl Into<String>) {
        self.add_entity(id, name, type_);
    }

    pub fn add_relationship(&mut self, from: impl Into<String>, relation: impl Into<String>, to: impl Into<String>) {
        let rel = Relationship::new(from, relation, to);
        let idx = self.relationships.len();
        self.out_index.entry(rel.from.clone()).or_default().push(idx);
        self.in_index.entry(rel.to.clone()).or_default().push(idx);
        self.rel_index.entry(rel.relation.clone()).or_default().push(idx);
        self.out_rel_index
            .entry((rel.from.clone(), rel.relation.clone()))
            .or_default()
            .push(idx);
        self.rel_in_index
            .entry((rel.relation.clone(), rel.to.clone()))
            .or_default()
            .push(idx);
        self.out_in_index
            .entry((rel.from.clone(), rel.to.clone()))
            .or_default()
            .push(idx);
        self.relationships.push(rel);
    }

    #[allow(non_snake_case)]
    pub fn addRelationship(&mut self, from: impl Into<String>, relation: impl Into<String>, to: impl Into<String>) {
        self.add_relationship(from, relation, to);
    }

    pub fn get_entity(&self, id: &str) -> Option<&Entity> {
        self.entities.get(id)
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }

    pub fn relationships(&self) -> &[Relationship] {
        &self.relationships
    }

    /// Find relationships matching the given (optional) filters.
    ///
    /// Uses combinatorial mask routing over the triple (from, relation, to):
    /// the 2^3 possible specification patterns are routed to the tightest
    /// available index so only matching candidates are enumerated.
    pub fn find_relationships(
        &self,
        from: Option<&str>,
        relation: Option<&str>,
        to: Option<&str>,
    ) -> Vec<&Relationship> {
        let candidate_indices: Option<Vec<usize>> = match (from, relation, to) {
            (None, None, None) => None,
            (Some(f), None, None) => Some(self.out_index.get(f).cloned().unwrap_or_default()),
            (None, None, Some(t)) => Some(self.in_index.get(t).cloned().unwrap_or_default()),
            (None, Some(r), None) => Some(self.rel_index.get(r).cloned().unwrap_or_default()),
            (Some(f), Some(r), None) => Some(
                self.out_rel_index
                    .get(&(f.to_string(), r.to_string()))
                    .cloned()
                    .unwrap_or_default(),
            ),
            (None, Some(r), Some(t)) => Some(
                self.rel_in_index
                    .get(&(r.to_string(), t.to_string()))
                    .cloned()
                    .unwrap_or_default(),
            ),
            (Some(f), None, Some(t)) => Some(
                self.out_in_index
                    .get(&(f.to_string(), t.to_string()))
                    .cloned()
                    .unwrap_or_default(),
            ),
            (Some(f), Some(r), Some(_t)) => {
                // Tightest: use (from,relation) then verify `to`.
                Some(
                    self.out_rel_index
                        .get(&(f.to_string(), r.to_string()))
                        .cloned()
                        .unwrap_or_default(),
                )
            }
        };

        match candidate_indices {
            None => self.relationships.iter().collect(),
            Some(indices) => indices
                .into_iter()
                .map(|i| &self.relationships[i])
                .filter(|rel| {
                    from.map_or(true, |f| rel.from == f)
                        && relation.map_or(true, |r| rel.relation == r)
                        && to.map_or(true, |t| rel.to == t)
                })
                .collect(),
        }
    }

    /// Outgoing relationships from an entity.
    pub fn outgoing(&self, id: &str) -> Vec<&Relationship> {
        self.out_index
            .get(id)
            .map(|idxs| idxs.iter().map(|&i| &self.relationships[i]).collect())
            .unwrap_or_default()
    }

    /// Incoming relationships to an entity.
    pub fn incoming(&self, id: &str) -> Vec<&Relationship> {
        self.in_index
            .get(id)
            .map(|idxs| idxs.iter().map(|&i| &self.relationships[i]).collect())
            .unwrap_or_default()
    }

    /// Targets reachable from `id` via `relation`.
    pub fn related(&self, id: &str, relation: &str) -> Vec<&str> {
        self.out_rel_index
            .get(&(id.to_string(), relation.to_string()))
            .map(|idxs| idxs.iter().map(|&i| self.relationships[i].to.as_str()).collect())
            .unwrap_or_default()
    }

    /// Whether a given triple exists.
    pub fn has_triple(&self, from: &str, relation: &str, to: &str) -> bool {
        self.out_rel_index
            .get(&(from.to_string(), relation.to_string()))
            .map(|idxs| idxs.iter().any(|&i| self.relationships[i].to == to))
            .unwrap_or(false)
    }

    /// (in_degree, out_degree) for an entity.
    pub fn degree(&self, id: &str) -> (usize, usize) {
        let out = self.out_index.get(id).map_or(0, |v| v.len());
        let incoming = self.in_index.get(id).map_or(0, |v| v.len());
        (incoming, out)
    }

    /// Neighbor entity ids (undirected adjacency), deduplicated.
    pub fn neighbors(&self, id: &str) -> Vec<String> {
        let mut set: HashSet<String> = HashSet::new();
        if let Some(idxs) = self.out_index.get(id) {
            for &i in idxs {
                set.insert(self.relationships[i].to.clone());
            }
        }
        if let Some(idxs) = self.in_index.get(id) {
            for &i in idxs {
                set.insert(self.relationships[i].from.clone());
            }
        }
        set.remove(id);
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        v
    }

    /// Common neighbors of two entities (undirected). A combinatorial building
    /// block for triadic-closure / link-prediction scoring.
    pub fn common_neighbors(&self, a: &str, b: &str) -> Vec<String> {
        let na: HashSet<String> = self.neighbors(a).into_iter().collect();
        let mut common: Vec<String> = self
            .neighbors(b)
            .into_iter()
            .filter(|n| na.contains(n))
            .collect();
        common.sort();
        common.dedup();
        common
    }

    /// Connected components (undirected). Useful for detecting memory islands.
    pub fn components(&self) -> Vec<Vec<String>> {
        let mut visited: HashSet<String> = HashSet::new();
        let mut comps: Vec<Vec<String>> = Vec::new();
        let mut ids: Vec<String> = self.entities.keys().cloned().collect();
        ids.sort();

        for id in ids {
            if visited.contains(&id) {
                continue;
            }
            let mut comp: Vec<String> = Vec::new();
            let mut queue: VecDeque<String> = VecDeque::new();
            visited.insert(id.clone());
            queue.push_back(id.clone());
            while let Some(cur) = queue.pop_front() {
                comp.push(cur.clone());
                for n in self.neighbors(&cur) {
                    if !visited.contains(&n) {
                        visited.insert(n.clone());
                        queue.push_back(n);
                    }
                }
            }
            comp.sort();
            comps.push(comp);
        }
        comps
    }

    /// Breadth-first search path (list of entity ids) from `start` to `goal`,
    /// following any relationship directionally. Returns `None` if unreachable.
    pub fn path(&self, start: &str, goal: &str) -> Option<Vec<String>> {
        self.shortest_path(start, goal)
    }

    /// Shortest path (fewest edges) from `start` to `goal` following outgoing edges.
    pub fn shortest_path(&self, start: &str, goal: &str) -> Option<Vec<String>> {
        if !self.entities.contains_key(start) || !self.entities.contains_key(goal) {
            return None;
        }
        if start == goal {
            return Some(vec![start.to_string()]);
        }
        let mut visited: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<Vec<String>> = VecDeque::new();
        queue.push_back(vec![start.to_string()]);
        visited.insert(start.to_string());
        while let Some(path) = queue.pop_front() {
            let last = path.last().unwrap().clone();
            for r in self.outgoing(&last) {
                if visited.contains(&r.to) {
                    continue;
                }
                let mut next_path = path.clone();
                next_path.push(r.to.clone());
                if r.to == goal {
                    return Some(next_path);
                }
                visited.insert(r.to.clone());
                queue.push_back(next_path);
            }
        }
        None
    }

    /// Enumerate all simple paths from `start` to `goal` with length <= `max_len`.
    ///
    /// This is a combinatorial backtracking enumeration over simple paths.
    /// `max_len` bounds the search to avoid exponential blow-up on dense graphs.
    pub fn all_simple_paths(&self, start: &str, goal: &str, max_len: usize) -> Vec<Vec<String>> {
        let mut results: Vec<Vec<String>> = Vec::new();
        if !self.entities.contains_key(start) || !self.entities.contains_key(goal) {
            return results;
        }
        let mut path = vec![start.to_string()];
        let mut visited: HashSet<String> = HashSet::new();
        visited.insert(start.to_string());
        self.dfs_paths(start, goal, max_len, &mut path, &mut visited, &mut results);
        results.sort_by_key(|p| (p.len(), p.clone()));
        results
    }

    fn dfs_paths(
        &self,
        current: &str,
        goal: &str,
        max_len: usize,
        path: &mut Vec<String>,
        visited: &mut HashSet<String>,
        results: &mut Vec<Vec<String>>,
    ) {
        if current == goal {
            results.push(path.clone());
            return;
        }
        if path.len() > max_len {
            return;
        }
        // Collect and sort neighbors for deterministic enumeration.
        let mut nexts: Vec<String> = self.outgoing(current).iter().map(|r| r.to.clone()).collect();
        nexts.sort();
        nexts.dedup();
        for next in nexts {
            if visited.contains(&next) {
                continue;
            }
            visited.insert(next.clone());
            path.push(next.clone());
            self.dfs_paths(&next, goal, max_len, path, visited, results);
            path.pop();
            visited.remove(&next);
        }
    }

    /// K shortest simple paths from `start` to `goal` (Yen's algorithm, unweighted).
    ///
    /// Returns up to `k` simple paths in nondecreasing length order. This is a
    /// combinatorial enumeration that gives several distinct explanations/links.
    pub fn k_shortest_paths(&self, start: &str, goal: &str, k: usize) -> Vec<Vec<String>> {
        if k == 0 {
            return Vec::new();
        }
        let Some(first) = self.shortest_path(start, goal) else {
            return Vec::new();
        };
        let mut paths: Vec<Vec<String>> = vec![first];
        let mut candidates: Vec<Vec<String>> = Vec::new();

        for _ in 1..k {
            let prev = paths.last().unwrap().clone();
            // Spur node ranges over every position except the final goal.
            for i in 0..prev.len().saturating_sub(1) {
                let spur_node = &prev[i];
                let root_path = prev[..=i].to_vec();

                // Block edges used by existing paths that share this root.
                let mut blocked_edges: HashSet<(String, String)> = HashSet::new();
                for p in &paths {
                    if p.len() > i && p[..=i] == root_path[..] {
                        blocked_edges.insert((p[i].clone(), p[i + 1].clone()));
                    }
                }
                // Block root path nodes (except spur) to enforce simplicity.
                let mut blocked_nodes: HashSet<String> = root_path[..i].iter().cloned().collect();
                // spur_node itself must remain allowed.

                if let Some(spur_path) =
                    self.shortest_path_blocked(spur_node, goal, &blocked_nodes, &blocked_edges)
                {
                    let mut total = root_path[..i].to_vec();
                    total.extend(spur_path);
                    if !candidates.contains(&total) && !paths.contains(&total) {
                        candidates.push(total);
                    }
                }

                // (blocked_nodes was local; nothing to restore)
                let _ = &mut blocked_nodes; // silence unused mut warning in some cases
            }

            if candidates.is_empty() {
                break;
            }
            candidates.sort_by_key(|p| p.len());
            let next = candidates.remove(0);
            paths.push(next);
        }

        paths
    }

    fn shortest_path_blocked(
        &self,
        start: &str,
        goal: &str,
        blocked_nodes: &HashSet<String>,
        blocked_edges: &HashSet<(String, String)>,
    ) -> Option<Vec<String>> {
        if blocked_nodes.contains(start) || blocked_nodes.contains(goal) {
            return None;
        }
        if !self.entities.contains_key(start) || !self.entities.contains_key(goal) {
            return None;
        }
        if start == goal {
            return Some(vec![start.to_string()]);
        }
        let mut visited: HashSet<String> = blocked_nodes.clone();
        let mut queue: VecDeque<Vec<String>> = VecDeque::new();
        queue.push_back(vec![start.to_string()]);
        visited.insert(start.to_string());
        while let Some(path) = queue.pop_front() {
            let last = path.last().unwrap().clone();
            for r in self.outgoing(&last) {
                if blocked_edges.contains(&(last.clone(), r.to.clone())) {
                    continue;
                }
                if visited.contains(&r.to) {
                    continue;
                }
                let mut next_path = path.clone();
                next_path.push(r.to.clone());
                if r.to == goal {
                    return Some(next_path);
                }
                visited.insert(r.to.clone());
                queue.push_back(next_path);
            }
        }
        None
    }

    /// Build a small connecting subgraph for a set of terminal entity ids.
    ///
    /// Approximation: union shortest paths from the first terminal to every
    /// other terminal, then include all relationships among the selected nodes.
    /// (A practical Steiner-tree-style heuristic for context packing.)
    pub fn connecting_subgraph(&self, terminals: &[&str]) -> ElephantMemory {
        let mut selected: HashSet<String> = HashSet::new();
        if terminals.is_empty() {
            return ElephantMemory::new();
        }
        for &t in terminals {
            if self.entities.contains_key(t) {
                selected.insert(t.to_string());
            }
        }
        if let Some((&first, rest)) = terminals.split_first() {
            for &other in rest {
                if let Some(p) = self.shortest_path_undirected(first, other) {
                    for n in p {
                        selected.insert(n);
                    }
                }
            }
        }

        let mut sub = ElephantMemory::new();
        let mut ids: Vec<String> = selected.iter().cloned().collect();
        ids.sort();
        for id in &ids {
            if let Some(e) = self.entities.get(id) {
                sub.add_entity(e.id.clone(), e.name.clone(), e.type_.clone());
            }
        }
        for r in &self.relationships {
            if selected.contains(&r.from) && selected.contains(&r.to) {
                sub.add_relationship(r.from.clone(), r.relation.clone(), r.to.clone());
            }
        }
        sub
    }

    fn shortest_path_undirected(&self, start: &str, goal: &str) -> Option<Vec<String>> {
        if !self.entities.contains_key(start) || !self.entities.contains_key(goal) {
            return None;
        }
        if start == goal {
            return Some(vec![start.to_string()]);
        }
        let mut visited: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<Vec<String>> = VecDeque::new();
        queue.push_back(vec![start.to_string()]);
        visited.insert(start.to_string());
        while let Some(path) = queue.pop_front() {
            let last = path.last().unwrap().clone();
            for n in self.neighbors(&last) {
                if visited.contains(&n) {
                    continue;
                }
                let mut next_path = path.clone();
                next_path.push(n.clone());
                if n == goal {
                    return Some(next_path);
                }
                visited.insert(n.clone());
                queue.push_back(next_path);
            }
        }
        None
    }

    /// Reachable entity ids from `start` by following `relation` edges.
    /// (Combinatorial reachability query; avoids materializing full closure.)
    pub fn reachable(&self, start: &str, relation: &str) -> Vec<String> {
        let mut visited: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        visited.insert(start.to_string());
        queue.push_back(start.to_string());
        while let Some(cur) = queue.pop_front() {
            for &idx in self
                .out_rel_index
                .get(&(cur.clone(), relation.to_string()))
                .into_iter()
                .flatten()
            {
                let to = &self.relationships[idx].to;
                if !visited.contains(to) {
                    visited.insert(to.clone());
                    queue.push_back(to.clone());
                }
            }
        }
        visited.remove(start);
        let mut out: Vec<String> = visited.into_iter().collect();
        out.sort();
        out
    }

    /// Persist the graph to a simple line-based format.
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        use std::io::Write;
        let mut f = std::fs::File::create(path)?;
        for e in self.entities.values() {
            writeln!(f, "E\t{}\t{}\t{}", e.id, e.name, e.type_)?;
        }
        for r in &self.relationships {
            writeln!(f, "R\t{}\t{}\t{}", r.from, r.relation, r.to)?;
        }
        Ok(())
    }

    /// Load a graph from the format produced by `save`.
    pub fn load(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let mut mem = Self::new();
        for line in content.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            match parts.as_slice() {
                ["E", id, name, ty] => mem.add_entity(*id, *name, *ty),
                ["R", from, rel, to] => mem.add_relationship(*from, *rel, *to),
                _ => {}
            }
        }
        Ok(mem)
    }

    /// Compute transitive closure for a relation: if a-R-b and b-R-c then add a-R-c.
    ///
    /// Uses adjacency-based reachability per node (DFS) instead of repeated full
    /// triple scans. Adds edges only when missing; terminates on finite graphs.
    pub fn transitive_closure(&mut self, relation: &str) {
        // Snapshot source nodes that have this relation.
        let sources: Vec<String> = self
            .relationships
            .iter()
            .filter(|r| r.relation == relation)
            .map(|r| r.from.clone())
            .collect();
        let mut sources_unique = sources;
        sources_unique.sort();
        sources_unique.dedup();

        for src in sources_unique {
            let reachable = self.reachable(&src, relation);
            for to in reachable {
                if !self.has_triple(&src, relation, &to) {
                    self.add_relationship(src.clone(), relation, to);
                }
            }
        }
    }

    /// Greedy context selection: pick up to `k` entities most relevant to `query_terms`
    /// with a simple coverage + novelty objective (submodular-style greedy heuristic).
    ///
    /// Each selected entity should cover query terms (name/type/id token overlap)
    /// while adding novelty relative to already selected entities.
    pub fn select_context(&self, query_terms: &[&str], k: usize) -> Vec<&Entity> {
        if k == 0 || query_terms.is_empty() {
            return Vec::new();
        }
        let terms: Vec<String> = query_terms
            .iter()
            .map(|t| t.to_lowercase())
            .filter(|t| !t.is_empty())
            .collect();
        if terms.is_empty() {
            return Vec::new();
        }

        let mut covered: HashSet<String> = HashSet::new();
        let mut selected: Vec<&Entity> = Vec::new();
        let mut remaining: Vec<&Entity> = self.entities.values().collect();

        while selected.len() < k && !remaining.is_empty() {
            let mut best_idx: Option<usize> = None;
            let mut best_score: i64 = i64::MIN;
            for (i, e) in remaining.iter().enumerate() {
                let mut score: i64 = 0;
                let hay = format!("{} {} {}", e.id, e.name, e.type_).to_lowercase();
                for t in &terms {
                    if hay.contains(t) {
                        score += 2;
                        if !covered.contains(t) {
                            score += 3; // novelty/coverage gain
                        }
                    }
                }
                // Small diversity bonus for entities not already "near" selected ones.
                if !selected.is_empty() {
                    let overlaps_selected = selected.iter().any(|s| s.type_ == e.type_);
                    if !overlaps_selected {
                        score += 1;
                    }
                }
                if score > best_score {
                    best_score = score;
                    best_idx = Some(i);
                }
            }

            match best_idx {
                Some(i) if best_score > 0 => {
                    let e = remaining.remove(i);
                    let hay = format!("{} {} {}", e.id, e.name, e.type_).to_lowercase();
                    for t in &terms {
                        if hay.contains(t) {
                            covered.insert(t.clone());
                        }
                    }
                    selected.push(e);
                }
                _ => break,
            }
        }

        selected
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn relationship_count(&self) -> usize {
        self.relationships.len()
    }

    pub fn to_string_graph(&self) -> String {
        let mut out = String::new();
        out.push_str("Entities:\n");
        for e in self.entities.values() {
            out.push_str(&format!("{}: {} ({})\n", e.id, e.name, e.type_));
        }
        out.push_str("Relationships:\n");
        for r in &self.relationships {
            out.push_str(&format!("{} --[{}]--> {}\n", r.from, r.relation, r.to));
        }
        out
    }

    pub fn print_graph(&self) {
        print!("{}", self.to_string_graph());
    }

    #[allow(non_snake_case)]
    pub fn printGraph(&self) {
        self.print_graph();
    }
}

impl fmt::Display for ElephantMemory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string_graph())
    }
}

pub mod ffi {
    use super::ElephantMemory;
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;

    pub type ElephantMemoryHandle = *mut ElephantMemory;

    fn to_str<'a>(p: *const c_char) -> &'a str {
        if p.is_null() {
            return "";
        }
        unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("")
    }

    #[no_mangle]
    pub extern "C" fn em_create() -> ElephantMemoryHandle {
        Box::into_raw(Box::new(ElephantMemory::new()))
    }

    #[no_mangle]
    pub extern "C" fn em_free(handle: ElephantMemoryHandle) {
        if !handle.is_null() {
            unsafe {
                drop(Box::from_raw(handle));
            }
        }
    }

    #[no_mangle]
    pub extern "C" fn em_add_entity(
        handle: ElephantMemoryHandle,
        id: *const c_char,
        name: *const c_char,
        type_: *const c_char,
    ) {
        if handle.is_null() {
            return;
        }
        unsafe {
            (*handle).add_entity(to_str(id), to_str(name), to_str(type_));
        }
    }

    #[no_mangle]
    pub extern "C" fn em_add_relationship(
        handle: ElephantMemoryHandle,
        from: *const c_char,
        relation: *const c_char,
        to: *const c_char,
    ) {
        if handle.is_null() {
            return;
        }
        unsafe {
            (*handle).add_relationship(to_str(from), to_str(relation), to_str(to));
        }
    }

    #[no_mangle]
    pub extern "C" fn em_print_graph(handle: ElephantMemoryHandle) {
        if handle.is_null() {
            return;
        }
        unsafe {
            (*handle).print_graph();
        }
    }

    #[allow(dead_code)]
    pub fn into_c_string(s: String) -> CString {
        CString::new(s).unwrap_or_default()
    }
}

pub use ffi::*;
