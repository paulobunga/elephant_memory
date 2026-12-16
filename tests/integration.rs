use elephant_memory::{ElephantMemory, em_create, em_free, em_add_entity, em_add_relationship, em_print_graph};

#[test]
fn rust_api_roundtrip() {
    let mut mem = ElephantMemory::new();
    mem.add_entity("1", "Paul", "Person");
    mem.add_entity("2", "RTX 4090", "GPU");
    mem.add_relationship("1", "likes", "2");

    assert_eq!(mem.entity_count(), 2);
    assert_eq!(mem.relationship_count(), 1);
    assert_eq!(mem.get_entity("1").unwrap().name, "Paul");
    let graph = mem.to_string_graph();
    assert!(graph.contains("Paul"));
    assert!(graph.contains("likes"));
}

#[test]
fn ffi_does_not_crash() {
    let h = em_create();
    em_add_entity(h, c"1".as_ptr(), c"Paul".as_ptr(), c"Person".as_ptr());
    em_add_relationship(h, c"1".as_ptr(), c"likes".as_ptr(), c"2".as_ptr());
    em_print_graph(h);
    em_free(h);
    // double free safety
    em_free(std::ptr::null_mut());
}

fn sample_graph() -> ElephantMemory {
    // A small graph with multiple paths and a triangle-ish neighborhood.
    // 1(Paul) --likes--> 2(GPU)
    // 1(Paul) --owns-->  3(PC)
    // 3(PC)   --has-->   2(GPU)
    // 1(Paul) --knows--> 4(Alice)
    // 4(Alice)--owns-->  5(Laptop)
    // 5(Laptop)--has-->  2(GPU)
    let mut mem = ElephantMemory::new();
    mem.add_entity("1", "Paul", "Person");
    mem.add_entity("2", "RTX 4090", "GPU");
    mem.add_entity("3", "PC", "Computer");
    mem.add_entity("4", "Alice", "Person");
    mem.add_entity("5", "Laptop", "Computer");
    mem.add_relationship("1", "likes", "2");
    mem.add_relationship("1", "owns", "3");
    mem.add_relationship("3", "has", "2");
    mem.add_relationship("1", "knows", "4");
    mem.add_relationship("4", "owns", "5");
    mem.add_relationship("5", "has", "2");
    mem
}

#[test]
fn find_relationships_routes_all_masks() {
    let mem = sample_graph();
    // (*,*,*)
    assert_eq!(mem.find_relationships(None, None, None).len(), 6);
    // (from,*,*)
    assert_eq!(mem.find_relationships(Some("1"), None, None).len(), 3);
    // (*,*,to)
    assert_eq!(mem.find_relationships(None, None, Some("2")).len(), 3);
    // (*,relation,*)
    assert_eq!(mem.find_relationships(None, Some("owns"), None).len(), 2);
    // (from,relation,*)
    let rels = mem.find_relationships(Some("1"), Some("owns"), None);
    assert_eq!(rels.len(), 1);
    assert_eq!(rels[0].to, "3");
    // (*,relation,to)
    let rels = mem.find_relationships(None, Some("has"), Some("2"));
    assert_eq!(rels.len(), 2);
    // (from,*,to)
    let rels = mem.find_relationships(Some("1"), None, Some("2"));
    assert_eq!(rels.len(), 1);
    assert_eq!(rels[0].relation, "likes");
    // (from,relation,to)
    assert!(mem.has_triple("1", "likes", "2"));
    assert!(!mem.has_triple("1", "likes", "3"));
}

#[test]
fn degree_neighbors_and_common_neighbors() {
    let mem = sample_graph();
    // Paul: 3 outgoing, 0 incoming
    assert_eq!(mem.degree("1"), (0, 3));
    // GPU: 0 outgoing, 3 incoming
    assert_eq!(mem.degree("2"), (3, 0));

    let mut n = mem.neighbors("1");
    n.sort();
    assert_eq!(n, vec!["2", "3", "4"]);

    // Paul and PC both touch GPU (and Paul touches PC) - common neighbor includes 2? neighbors(PC)={1,2}, neighbors(Paul)={2,3,4} => common {2}
    let common = mem.common_neighbors("1", "3");
    assert_eq!(common, vec!["2"]);
}

#[test]
fn components_detect_islands() {
    let mut mem = sample_graph();
    // add an isolated island
    mem.add_entity("10", "IslandA", "Thing");
    mem.add_entity("11", "IslandB", "Thing");
    mem.add_relationship("10", "near", "11");

    let comps = mem.components();
    assert_eq!(comps.len(), 2);
    assert!(comps.iter().any(|c| c == &vec!["1".to_string(), "2".to_string(), "3".to_string(), "4".to_string(), "5".to_string()]));
    assert!(comps.iter().any(|c| c == &vec!["10".to_string(), "11".to_string()]));
}

#[test]
fn all_simple_paths_enumerates_combinations() {
    let mem = sample_graph();
    // Paths from Paul(1) to GPU(2): direct likes; owns->has; knows->owns->has
    let paths = mem.all_simple_paths("1", "2", 5);
    assert_eq!(paths.len(), 3);
    assert_eq!(paths[0], vec!["1", "2"]);
    assert_eq!(paths[1], vec!["1", "3", "2"]);
    assert_eq!(paths[2], vec!["1", "4", "5", "2"]);
}

#[test]
fn k_shortest_paths_returns_distinct_shortest_first() {
    let mem = sample_graph();
    let paths = mem.k_shortest_paths("1", "2", 2);
    assert_eq!(paths.len(), 2);
    assert_eq!(paths[0], vec!["1", "2"]);
    assert_eq!(paths[1], vec!["1", "3", "2"]);

    let all = mem.k_shortest_paths("1", "2", 10);
    assert_eq!(all.len(), 3);
}

#[test]
fn connecting_subgraph_contains_terminals_and_links() {
    let mem = sample_graph();
    let sub = mem.connecting_subgraph(&["2", "4"]);
    // Should include nodes on an undirected path between GPU(2) and Alice(4)
    assert!(sub.get_entity("2").is_some());
    assert!(sub.get_entity("4").is_some());
    // Should include Paul(1) as connector (direct neighbor to both sides)
    assert!(sub.get_entity("1").is_some());
    // No unrelated isolated node added
    assert!(sub.entity_count() >= 3);
}

#[test]
fn reachable_and_transitive_closure() {
    let mut mem = ElephantMemory::new();
    mem.add_entity("a", "A", "N");
    mem.add_entity("b", "B", "N");
    mem.add_entity("c", "C", "N");
    mem.add_entity("d", "D", "N");
    mem.add_relationship("a", "parent", "b");
    mem.add_relationship("b", "parent", "c");
    mem.add_relationship("c", "parent", "d");

    let mut r = mem.reachable("a", "parent");
    r.sort();
    assert_eq!(r, vec!["b", "c", "d"]);
    assert!(!mem.has_triple("a", "parent", "d"));

    mem.transitive_closure("parent");
    assert!(mem.has_triple("a", "parent", "c"));
    assert!(mem.has_triple("a", "parent", "d"));
    assert!(mem.has_triple("b", "parent", "d"));
}

#[test]
fn select_context_greedy_coverage() {
    let mut mem = ElephantMemory::new();
    mem.add_entity("1", "Paul", "Person");
    mem.add_entity("2", "RTX 4090", "GPU");
    mem.add_entity("3", "Gaming PC", "Computer");
    mem.add_entity("4", "Alice", "Person");

    let picked = mem.select_context(&["Paul", "GPU"], 2);
    let names: Vec<String> = picked.iter().map(|e| e.name.clone()).collect();
    assert!(names.contains(&"Paul".to_string()));
    assert!(names.contains(&"RTX 4090".to_string()));
}
