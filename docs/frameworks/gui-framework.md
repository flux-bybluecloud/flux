# Flux UI — Cross-Platform GUI Framework

---

## 1. Overview

Flux UI is a declarative, cross-platform GUI framework inspired by SwiftUI and Flutter. It compiles to native platform widgets, providing a native look and feel on every platform.

---

## 2. Basic Syntax

```flux
use flux.ui.*

fn main() {
    App.run(MyApp)
}

struct MyApp: View {
    fn body(self) -> View {
        Window(title: "Hello Flux UI") {
            VStack(spacing: 16) {
                Text("Welcome to Flux UI! ⚡")
                    .font(.title)
                    .color(.primary)

                Text("Build beautiful cross-platform apps")
                    .font(.body)
                    .color(.secondary)

                Button("Get Started") {
                    print("Button clicked!")
                }
                .style(.primary)
                .padding(12)
            }
            .padding(24)
            .alignment(.center)
        }
    }
}
```

---

## 3. Core Components

### 3.1 Layout

| Component | Description |
|-----------|-------------|
| `VStack` | Vertical stack layout |
| `HStack` | Horizontal stack layout |
| `ZStack` | Overlay stack (front to back) |
| `Grid` | Grid layout |
| `ScrollView` | Scrollable container |
| `Spacer` | Flexible space |
| `Divider` | Visual separator |
| `Padding` | Add padding |

```flux
VStack(spacing: 8) {
    HStack {
        Image("avatar.png")
            .size(48, 48)
            .corner_radius(24)

        VStack(alignment: .leading) {
            Text(user.name).font(.headline)
            Text(user.email).font(.caption).color(.secondary)
        }

        Spacer()

        Badge("Online").color(.green)
    }

    Divider()

    Text(user.bio)
        .font(.body)
        .line_limit(3)
}
```

### 3.2 Input Components

```flux
// Text field
TextField("Email", text: &email)
    .keyboard_type(.email)
    .autocomplete(.email)

// Password field
SecureField("Password", text: &password)

// Text area
TextEditor(text: &content)
    .frame(height: 200)

// Toggle
Toggle("Notifications", is_on: &notifications_enabled)

// Slider
Slider(value: &volume, range: 0.0..=1.0)

// Picker / Dropdown
Picker("Color", selection: &selected_color) {
    Text("Red").tag("red")
    Text("Green").tag("green")
    Text("Blue").tag("blue")
}

// Date picker
DatePicker("Birthday", selection: &birthday)
```

### 3.3 Display Components

```flux
// Image
Image("photo.jpg")
    .resizable()
    .aspect_ratio(.fit)
    .frame(width: 200, height: 200)

// Icon
Icon(.heart, size: 24, color: .red)

// Progress
ProgressBar(value: 0.75)
ProgressSpinner()

// List
List(items) { item in
    HStack {
        Text(item.name)
        Spacer()
        Text(item.value).color(.secondary)
    }
}

// Table
Table(data) {
    Column("Name", key: \.name)
    Column("Email", key: \.email)
    Column("Role", key: \.role)
}
```

---

## 4. State Management

### 4.1 State

```flux
struct Counter: View {
    @State mut count: Int = 0

    fn body(self) -> View {
        VStack {
            Text("Count: {self.count}")
                .font(.title)

            HStack(spacing: 16) {
                Button("-") { self.count -= 1 }
                Button("+") { self.count += 1 }
            }
        }
    }
}
```

### 4.2 Binding

```flux
struct ParentView: View {
    @State mut name: String = ""

    fn body(self) -> View {
        VStack {
            NameEditor(name: &self.name)
            Text("Hello, {self.name}!")
        }
    }
}

struct NameEditor: View {
    @Binding name: String

    fn body(self) -> View {
        TextField("Your name", text: &self.name)
    }
}
```

### 4.3 Observable

```flux
@Observable
class UserStore {
    mut users: List<User> = []
    mut is_loading: Bool = false

    async fn fetch_users(mut self) {
        self.is_loading = true
        self.users = await api.get_users()
        self.is_loading = false
    }
}

struct UserList: View {
    @ObservedObject store: UserStore

    fn body(self) -> View {
        VStack {
            if store.is_loading {
                ProgressSpinner()
            } else {
                List(store.users) { user in
                    Text(user.name)
                }
            }
        }
        .on_appear {
            await store.fetch_users()
        }
    }
}
```

### 4.4 Environment

```flux
// Define an environment value
struct Theme {
    primary_color: Color
    font_family: String
}

let dark_theme = Theme {
    primary_color: Color.hex("#BB86FC")
    font_family: "Inter"
}

// Provide it
App.run(MyApp)
    .environment(\.theme, dark_theme)

// Consume it
struct ThemedButton: View {
    @Environment(\.theme) theme: Theme
    label: String

    fn body(self) -> View {
        Button(label) { ... }
            .background(theme.primary_color)
            .font(.custom(theme.font_family, size: 16))
    }
}
```

---

## 5. Navigation

```flux
struct MyApp: View {
    fn body(self) -> View {
        NavigationStack {
            List(items) { item in
                NavigationLink(item.title, destination: DetailView(item: item))
            }
            .navigation_title("Items")
        }
    }
}

// Tab navigation
struct MainView: View {
    @State mut selected_tab: Int = 0

    fn body(self) -> View {
        TabView(selection: &selected_tab) {
            HomeView()
                .tab_item("Home", icon: .house)
                .tag(0)

            SearchView()
                .tab_item("Search", icon: .magnifying_glass)
                .tag(1)

            ProfileView()
                .tab_item("Profile", icon: .person)
                .tag(2)
        }
    }
}
```

---

## 6. Styling and Theming

```flux
// Modifiers
Text("Hello")
    .font(.title)
    .color(.white)
    .background(.blue)
    .padding(16)
    .corner_radius(8)
    .shadow(radius: 4, color: .black.opacity(0.2))
    .border(.gray, width: 1)

// Custom styles
style PrimaryButton: ButtonStyle {
    fn make_body(config: ButtonConfig) -> View {
        Text(config.label)
            .font(.headline)
            .color(.white)
            .padding(horizontal: 24, vertical: 12)
            .background(.blue)
            .corner_radius(8)
            .scale(config.is_pressed ? 0.95 : 1.0)
            .animation(.spring)
    }
}

Button("Login")
    .button_style(PrimaryButton)
```

---

## 7. Animations

```flux
struct AnimatedView: View {
    @State mut is_expanded: Bool = false

    fn body(self) -> View {
        VStack {
            Rectangle()
                .fill(.blue)
                .frame(
                    width: is_expanded ? 300 : 100,
                    height: is_expanded ? 300 : 100,
                )
                .corner_radius(is_expanded ? 16 : 50)
                .animation(.ease_in_out(duration: 0.3))

            Button(is_expanded ? "Shrink" : "Expand") {
                self.is_expanded = not self.is_expanded
            }
        }
    }
}
```

---

## 8. Platform Backends

| Platform | Backend | Rendering |
|----------|---------|-----------|
| macOS | AppKit / Cocoa | Native widgets |
| Windows | Win32 / WinUI 3 | Native widgets |
| Linux | GTK 4 | Native widgets |
| iOS | UIKit / SwiftUI bridge | Native widgets |
| Android | Android Views / Jetpack Compose bridge | Native widgets |
| Web | HTML/CSS/WASM | DOM elements |

### 8.1 Platform-Specific Code

```flux
#[cfg(target_os: "macos")]
fn show_native_dialog(title: String, message: String) {
    MacOS.alert(title: title, message: message)
}

#[cfg(target_os: "windows")]
fn show_native_dialog(title: String, message: String) {
    Windows.message_box(title: title, message: message)
}

#[cfg(target_os: "linux")]
fn show_native_dialog(title: String, message: String) {
    Gtk.dialog(title: title, message: message)
}
```

---

## 9. Accessibility

```flux
Button("Submit") {
    submit_form()
}
.accessibility_label("Submit the registration form")
.accessibility_hint("Double-tap to submit")
.accessibility_role(.button)

Image("chart.png")
    .accessibility_label("Sales chart showing 20% growth")

VStack {
    // Semantic grouping
}
.accessibility_element(children: .combine)
.accessibility_label("User profile section")
```

---

## 10. Hot Reload

During development, Flux UI supports hot reload:

```bash
flux ui dev
```

Changes to view code are reflected immediately without restarting the app. State is preserved across reloads.
