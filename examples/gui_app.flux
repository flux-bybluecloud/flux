/// A simple GUI application — demonstrates Flux UI framework.

use flux.ui.*

fn main() {
    App.run(TodoApp)
}

struct TodoItem {
    id: Int
    title: String
    completed: Bool
}

struct TodoApp: View {
    @State mut items: List<TodoItem> = []
    @State mut new_title: String = ""
    @State mut next_id: Int = 1
    @State mut filter: Filter = Filter.All

    fn body(self) -> View {
        Window(title: "Todo App — Flux UI", width: 500, height: 600) {
            VStack(spacing: 16) {
                // Header
                Text("📝 Todo List")
                    .font(.title)
                    .color(.primary)

                // Input area
                HStack(spacing: 8) {
                    TextField("What needs to be done?", text: &self.new_title)
                        .on_submit { self.add_todo() }

                    Button("Add") { self.add_todo() }
                        .style(.primary)
                        .disabled(self.new_title.trim().is_empty())
                }

                // Filter buttons
                HStack(spacing: 8) {
                    FilterButton(label: "All", filter: Filter.All, selected: self.filter)
                    FilterButton(label: "Active", filter: Filter.Active, selected: self.filter)
                    FilterButton(label: "Done", filter: Filter.Done, selected: self.filter)
                }

                Divider()

                // Todo list
                let filtered = self.filtered_items()

                if filtered.is_empty() {
                    VStack {
                        Spacer()
                        Text("No tasks here!")
                            .color(.secondary)
                            .font(.body)
                        Spacer()
                    }
                    .frame(height: 200)
                } else {
                    ScrollView {
                        VStack(spacing: 4) {
                            for item in filtered {
                                TodoRow(
                                    item: item,
                                    on_toggle: fn() { self.toggle(item.id) },
                                    on_delete: fn() { self.delete(item.id) },
                                )
                            }
                        }
                    }
                }

                Divider()

                // Footer
                HStack {
                    let active_count = self.items.filter(fn(i) { not i.completed }).length
                    Text("{active_count} item(s) remaining")
                        .color(.secondary)
                        .font(.caption)

                    Spacer()

                    if self.items.any(fn(i) { i.completed }) {
                        Button("Clear completed") {
                            self.items = self.items.filter(fn(i) { not i.completed })
                        }
                        .style(.text)
                        .color(.red)
                    }
                }
            }
            .padding(24)
        }
    }

    fn add_todo(mut self) {
        let title = self.new_title.trim()
        if title.is_empty() { return }

        self.items.append(TodoItem {
            id: self.next_id
            title: title
            completed: false
        })
        self.next_id += 1
        self.new_title = ""
    }

    fn toggle(mut self, id: Int) {
        for mut item in &mut self.items {
            if item.id == id {
                item.completed = not item.completed
                break
            }
        }
    }

    fn delete(mut self, id: Int) {
        self.items = self.items.filter(fn(i) { i.id != id })
    }

    fn filtered_items(self) -> List<&TodoItem> {
        match self.filter {
            Filter.All    -> self.items.iter().collect()
            Filter.Active -> self.items.iter().filter(fn(i) { not i.completed }).collect()
            Filter.Done   -> self.items.iter().filter(fn(i) { i.completed }).collect()
        }
    }
}

enum Filter {
    All,
    Active,
    Done,
}

struct TodoRow: View {
    item: TodoItem
    on_toggle: fn()
    on_delete: fn()

    fn body(self) -> View {
        HStack(spacing: 12) {
            Toggle("", is_on: self.item.completed)
                .on_change { self.on_toggle() }

            Text(self.item.title)
                .strikethrough(self.item.completed)
                .color(if self.item.completed { .secondary } else { .primary })

            Spacer()

            Button(Icon(.trash, size: 16)) { self.on_delete() }
                .style(.text)
                .color(.red)
                .opacity(0.6)
        }
        .padding(8)
        .background(Color.gray.opacity(0.05))
        .corner_radius(6)
    }
}

struct FilterButton: View {
    label: String
    filter: Filter
    selected: Filter

    fn body(self) -> View {
        Button(self.label) {
            // parent would set filter
        }
        .style(if self.filter == self.selected { .primary } else { .outline })
        .size(.small)
    }
}
