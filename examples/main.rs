use elephant_memory::ElephantMemory;

fn main() {
    let mut mem = ElephantMemory::new();
    mem.add_entity("1", "Paul", "Person");
    mem.add_entity("2", "RTX 4090", "GPU");
    mem.add_relationship("1", "likes", "2");
    mem.print_graph();
}
