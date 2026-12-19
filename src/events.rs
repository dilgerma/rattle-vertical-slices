// One enum for every domain event of the model. Build slices append variants here, never
// duplicate one: check for an existing variant first. Variant name = event title, fields =
// slice.json `events[].fields[]` in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    // e.g. CustomerRegistered { customer_id: String, email: String },
    // Assumption: fields mirror the Todo List read model (Add Todo slice not yet loaded).
    TodoAdded { todo_id: String, title: String },
    // Assumption: the board event is untitled ("Event"); named TodoCompleted after its slice.
    TodoCompleted { todo_id: String },
}
