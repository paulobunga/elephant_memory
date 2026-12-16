# Elephant Memory

Elephant Memory is a **permanent, knowledge-graph-powered memory engine** implemented in **Rust** for performance, safety, and cross-language use.

It provides a small, embeddable way to store and query information as a graph. It's designed as a long-term memory layer for AI agents, applications, and systems.

## Features

- **Entities**: represent people, objects, or concepts as nodes (`id`, `name`, `type`).
- **Relationships**: connect entities with directed, labeled edges (`from --[relation]--> to`).
- **Combinatorial query routing**: relationship lookups are routed by triple-mask (`from/relation/to`) indexes for fast matching.
- **Graph traversal**: shortest path, bounded simple-path enumeration, and k-shortest simple paths (Yen's algorithm).
- **Context extraction**: build a connecting subgraph around selected entities (Steiner-tree-style heuristic).
- **Graph analysis**: degree, neighbors, common neighbors, connected components, and relation reachability/transitive closure.
- **Context selection**: greedy coverage/novelty selection of entities for a query budget.
- **Persistence**: save/load a graph to a simple line-based format.
- **C FFI**: C-compatible API for use from other languages.

## Getting Started

### Prerequisites

- Rust toolchain (`cargo`). The repository ships a `rust-toolchain.toml`.

### Build and test

```bash
git clone https://github.com/paulobunga/elephant_memory.git
cd elephant_memory
cargo build
cargo test
```

### Run the example

```bash
cargo run --example main
```

## Usage (Rust)

```rust
use elephant_memory::ElephantMemory;

fn main() {
    let mut mem = ElephantMemory::new();
    mem.add_entity("1", "Paul", "Person");
    mem.add_entity("2", "RTX 4090", "GPU");
    mem.add_entity("3", "PC", "Computer");

    mem.add_relationship("1", "owns", "3");
    mem.add_relationship("3", "has", "2");
    mem.add_relationship("1", "likes", "2");

    // Indexed triple query (from/relation/to mask routing)
    let likes = mem.find_relationships(Some("1"), Some("likes"), None);
    assert_eq!(likes[0].to, "2");

    // Combinatorial path enumeration
    let paths = mem.all_simple_paths("1", "2", 4);
    // e.g. ["1","2"], ["1","3","2"]
    println!("{:?}", paths);

    // K shortest simple paths
    let k_paths = mem.k_shortest_paths("1", "2", 2);
    println!("{:?}", k_paths);

    // Connecting subgraph around terminals
    let sub = mem.connecting_subgraph(&["1", "2"]);
    sub.print_graph();

    // Graph structure
    let (incoming, outgoing) = mem.degree("1");
    println!("degree(in,out) = ({incoming},{outgoing})");
    println!("components = {:?}", mem.components());

    mem.print_graph();
}
```

## C FFI (cross-language)

The library also exports a C-compatible API (see `src/lib.rs`, `ffi` module) for use from C and other languages via FFI.

```c
#include "ElephantMemory_c.h" /* consumer-provided header matching the FFI */

int main() {
    ElephantMemoryHandle mem = em_create();
    em_add_entity(mem, "1", "Paul", "Person");
    em_add_entity(mem, "2", "RTX 4090", "GPU");
    em_add_relationship(mem, "1", "likes", "2");
    em_print_graph(mem);
    em_free(mem);
    return 0;
}
```

Exported functions: `em_create`, `em_free`, `em_add_entity`, `em_add_relationship`, `em_print_graph`.

## Core API

- `add_entity(id, name, type_)` / `add_relationship(from, relation, to)`
- `get_entity`, `entities`, `relationships`
- `find_relationships(from, relation, to)` with `Option` filters (mask-routed)
- `outgoing`, `incoming`, `related`, `has_triple`
- `path` / `shortest_path`, `all_simple_paths`, `k_shortest_paths`
- `connecting_subgraph`, `reachable`, `transitive_closure`
- `degree`, `neighbors`, `common_neighbors`, `components`
- `select_context(query_terms, k)`
- `save`, `load`

## Contributing

Contributions are welcome.

1. Fork the project
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m "feat: add amazing feature"`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

Distributed under the MIT License. See `LICENSE` for more information.
