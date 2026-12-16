use elephant_memory::ElephantMemory;

fn main() {
    let mut mem = ElephantMemory::new();

    // Entities
    mem.add_entity("paul", "Paul", "Person");
    mem.add_entity("tomatoes", "Tomatoes", "Food");
    mem.add_entity("bananas", "Bananas", "Food");

    // Relationships
    mem.add_relationship("paul", "loves", "tomatoes");
    mem.add_relationship("paul", "loves", "bananas");

    mem.print_graph();
}
