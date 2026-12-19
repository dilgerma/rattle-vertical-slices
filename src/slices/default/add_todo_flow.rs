use crate::events::Event;
use crate::eventstore::EventStore;
use super::add_todo::decide_add_todo;

pub struct AddTodo {
    pub title: String,
    pub todo_id: String,
}

pub fn handle(store: &mut EventStore, cmd: AddTodo) -> Result<(), String> {
    if decide_add_todo() {
        store.append(vec![Event::TodoAdded { todo_id: cmd.todo_id, title: cmd.title }]);
        Ok(())
    } else {
        Err("rejected".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Scenario #1: when Add Todo, then Todo Added (title, todoId)
    #[test]
    fn scenario_1_add_todo_emits_todo_added() {
        let mut store = EventStore::new();
        let r = handle(&mut store, AddTodo { title: "Buy milk".to_string(), todo_id: "todo-1".to_string() });
        assert!(r.is_ok());
        assert_eq!(
            store.all().to_vec(),
            vec![Event::TodoAdded { todo_id: "todo-1".to_string(), title: "Buy milk".to_string() }]
        );
    }
}
