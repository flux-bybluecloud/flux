/// Pattern matching — demonstrates all forms of Flux pattern matching.

fn main() {
    demo_basic_matching()
    demo_enum_matching()
    demo_guard_clauses()
    demo_destructuring()
    demo_nested_patterns()
    demo_range_patterns()
    demo_or_patterns()
}


fn demo_basic_matching() {
    print("=== Basic Matching ===")

    let grade = 85

    let letter = match grade {
        90..=100 -> "A"
        80..=89  -> "B"
        70..=79  -> "C"
        60..=69  -> "D"
        _        -> "F"
    }

    print("Grade {grade} = {letter}")
}


fn demo_enum_matching() {
    print("\n=== Enum Matching ===")

    enum Shape {
        Circle(radius: Float64),
        Rectangle(width: Float64, height: Float64),
        Triangle(base: Float64, height: Float64),
        Point,
    }

    let shapes = [
        Shape.Circle(radius: 5.0),
        Shape.Rectangle(width: 4.0, height: 6.0),
        Shape.Triangle(base: 3.0, height: 8.0),
        Shape.Point,
    ]

    for shape in shapes {
        let area = match shape {
            Shape.Circle(r)        -> 3.14159 * r * r
            Shape.Rectangle(w, h)  -> w * h
            Shape.Triangle(b, h)   -> 0.5 * b * h
            Shape.Point            -> 0.0
        }
        print("  Area: {area:.2}")
    }
}


fn demo_guard_clauses() {
    print("\n=== Guard Clauses ===")

    let values = [-5, 0, 3, 42, 100, 999]

    for value in values {
        let category = match value {
            x if x < 0    -> "negative"
            0             -> "zero"
            x if x < 10   -> "small"
            x if x < 100  -> "medium"
            _             -> "large"
        }
        print("  {value} is {category}")
    }
}


fn demo_destructuring() {
    print("\n=== Destructuring ===")

    // Tuple destructuring
    let point = (3, 4)
    let (x, y) = point
    print("  Point: ({x}, {y})")

    // Struct destructuring
    struct User {
        name: String
        age: Int
        email: String
    }

    let user = User { name: "Alice", age: 30, email: "alice@example.com" }

    match user {
        User { name, age, .. } if age >= 18 -> {
            print("  {name} is an adult (age {age})")
        }
        User { name, age, .. } -> {
            print("  {name} is a minor (age {age})")
        }
    }
}


fn demo_nested_patterns() {
    print("\n=== Nested Patterns ===")

    enum Json {
        Null,
        Bool(Bool),
        Number(Float64),
        Str(String),
        Array(List<Json>),
        Object(HashMap<String, Json>),
    }

    let data = Json.Object({
        "name": Json.Str("Alice")
        "age": Json.Number(30)
        "active": Json.Bool(true)
    })

    match data {
        Json.Object(map) -> {
            match map.get("name") {
                Some(Json.Str(name)) -> print("  Name: {name}")
                _                    -> print("  No name found")
            }
            match map.get("age") {
                Some(Json.Number(age)) -> print("  Age: {age}")
                _                      -> print("  No age found")
            }
        }
        _ -> print("  Not an object")
    }
}


fn demo_range_patterns() {
    print("\n=== Range Patterns ===")

    let chars = ['A', 'z', '5', '!', 'M']

    for ch in chars {
        let kind = match ch {
            'A'..='Z' -> "uppercase letter"
            'a'..='z' -> "lowercase letter"
            '0'..='9' -> "digit"
            _         -> "other"
        }
        print("  '{ch}' is a {kind}")
    }
}


fn demo_or_patterns() {
    print("\n=== Or Patterns ===")

    let values = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]

    for v in values {
        let description = match v {
            1 | 2 | 3           -> "small"
            4 | 5 | 6           -> "medium"
            n @ 7..=10          -> "large ({n})"
            _                   -> "unknown"
        }
        print("  {v}: {description}")
    }
}
