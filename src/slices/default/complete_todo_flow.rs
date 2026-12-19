use crate::events::Event;
use crate::eventstore::EventStore;
use super::complete_todo::decide_complete_todo;

pub struct CompleteTodo {
    pub todo_id: String,
}

// Projection: facts for this todo id. Assumption: the board event is untitled, named TodoCompleted.
fn is_added(history: &[Event], id: &str) -> bool {
    for e in history {
        if let Event::TodoAdded { todo_id, .. } = e {
            if todo_id == id {
                return true;
            }
        }
    }
    false
}

fn is_completed(history: &[Event], id: &str) -> bool {
    for e in history {
        if let Event::TodoCompleted { todo_id } = e {
            if todo_id == id {
                return true;
            }
        }
    }
    false
}

pub fn handle(store: &mut EventStore, cmd: CompleteTodo) -> Result<(), String> {
    let added = is_added(store.all(), &cmd.todo_id);
    let completed = is_completed(store.all(), &cmd.todo_id);
    match decide_complete_todo(added, completed) {
        0 => {
            store.append(vec![Event::TodoCompleted { todo_id: cmd.todo_id }]);
            Ok(())
        }
        1 => Err("Todo does not exist".to_string()),
        _ => Err("Todo is already completed".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn added(id: &str, title: &str) -> Event {
        Event::TodoAdded { todo_id: id.to_string(), title: title.to_string() }
    }

    #[test]
    fn complete_an_open_todo() {
        let mut store = EventStore::new();
        store.append(vec![added("todo-1", "Buy milk")]);
        assert!(handle(&mut store, CompleteTodo { todo_id: "todo-1".to_string() }).is_ok());
        assert_eq!(
            store.all().to_vec(),
            vec![added("todo-1", "Buy milk"), Event::TodoCompleted { todo_id: "todo-1".to_string() }]
        );
    }

    #[test]
    fn reject_completing_an_already_completed_todo() {
        let mut store = EventStore::new();
        store.append(vec![added("todo-1", "Buy milk"), Event::TodoCompleted { todo_id: "todo-1".to_string() }]);
        let r = handle(&mut store, CompleteTodo { todo_id: "todo-1".to_string() });
        assert_eq!(r, Err("Todo is already completed".to_string()));
        assert_eq!(store.all().len(), 2);
    }

    #[test]
    fn reject_completing_a_todo_that_was_never_added() {
        let mut store = EventStore::new();
        let r = handle(&mut store, CompleteTodo { todo_id: "todo-404".to_string() });
        assert_eq!(r, Err("Todo does not exist".to_string()));
        assert!(store.all().is_empty());
    }
}
