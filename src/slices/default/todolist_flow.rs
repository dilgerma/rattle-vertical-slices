use crate::events::Event;

#[derive(Clone, Debug, PartialEq)]
pub struct TodoListRow {
    pub todo_id: String,
    pub title: String,
}

pub fn project(history: &[Event]) -> Vec<TodoListRow> {
    let mut rows: Vec<TodoListRow> = Vec::new();
    for e in history {
        match e {
            Event::TodoAdded { todo_id, title } => {
                rows.push(TodoListRow { todo_id: todo_id.clone(), title: title.clone() });
            }
            Event::TodoCompleted { todo_id } => {
                let mut kept: Vec<TodoListRow> = Vec::new();
                for r in rows {
                    if r.todo_id != *todo_id {
                        kept.push(r);
                    }
                }
                rows = kept;
            }
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn added(id: &str, title: &str) -> Event {
        Event::TodoAdded { todo_id: id.to_string(), title: title.to_string() }
    }
    fn row(id: &str, title: &str) -> TodoListRow {
        TodoListRow { todo_id: id.to_string(), title: title.to_string() }
    }
    // Assumption: the untitled board "Event" in the specs is TodoCompleted.
    fn completed(id: &str) -> Event {
        Event::TodoCompleted { todo_id: id.to_string() }
    }

    #[test]
    fn empty_history_gives_empty_list() {
        assert!(project(&[]).is_empty());
    }

    // Spec: Added todos appear in the list
    #[test]
    fn added_todos_appear_in_the_list() {
        let h = vec![added("todo-1", "Buy milk"), added("todo-2", "Call dentist")];
        assert_eq!(project(&h), vec![row("todo-1", "Buy milk"), row("todo-2", "Call dentist")]);
    }

    // Spec: Completed todo disappears from the list
    #[test]
    fn completed_todo_disappears_from_the_list() {
        let h = vec![added("todo-1", "Buy milk"), added("todo-2", "Call dentist"), completed("todo-1")];
        assert_eq!(project(&h), vec![row("todo-2", "Call dentist")]);
    }

    // Spec: List is empty once the last todo is completed
    #[test]
    fn list_is_empty_once_last_todo_completed() {
        let h = vec![added("todo-1", "Buy milk"), completed("todo-1")];
        assert!(project(&h).is_empty());
    }
}
