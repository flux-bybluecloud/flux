/// Classes and traits — demonstrates OOP patterns, inheritance, and polymorphism.

fn main() {
    demo_structs_and_traits()
    demo_classes_and_inheritance()
    demo_polymorphism()
    demo_extension_methods()
}


fn demo_structs_and_traits() {
    print("=== Structs and Traits ===")

    trait Shape {
        fn area(self) -> Float64
        fn perimeter(self) -> Float64
        fn name(self) -> String
    }

    trait Printable {
        fn description(self) -> String
    }

    struct Circle {
        radius: Float64
    }

    struct Rectangle {
        width: Float64
        height: Float64
    }

    struct Triangle {
        a: Float64
        b: Float64
        c: Float64
    }

    impl Shape for Circle {
        fn area(self) -> Float64 = 3.14159 * self.radius * self.radius
        fn perimeter(self) -> Float64 = 2.0 * 3.14159 * self.radius
        fn name(self) -> String = "Circle"
    }

    impl Shape for Rectangle {
        fn area(self) -> Float64 = self.width * self.height
        fn perimeter(self) -> Float64 = 2.0 * (self.width + self.height)
        fn name(self) -> String = "Rectangle"
    }

    impl Shape for Triangle {
        fn area(self) -> Float64 {
            let s = (self.a + self.b + self.c) / 2.0
            return (s * (s - self.a) * (s - self.b) * (s - self.c)).sqrt()
        }
        fn perimeter(self) -> Float64 = self.a + self.b + self.c
        fn name(self) -> String = "Triangle"
    }

    // Implement Printable for all Shapes
    impl<T: Shape> Printable for T {
        fn description(self) -> String {
            return "{self.name()}: area={self.area():.2}, perimeter={self.perimeter():.2}"
        }
    }

    let shapes: List<&dyn Shape> = [
        &Circle { radius: 5.0 },
        &Rectangle { width: 4.0, height: 6.0 },
        &Triangle { a: 3.0, b: 4.0, c: 5.0 },
    ]

    for shape in shapes {
        print("  {shape.description()}")
    }
}


fn demo_classes_and_inheritance() {
    print("\n=== Classes and Inheritance ===")

    class Vehicle {
        make: String
        model: String
        year: Int
        mut speed: Float64

        init(make: String, model: String, year: Int) {
            self.make = make
            self.model = model
            self.year = year
            self.speed = 0.0
        }

        fn accelerate(mut self, amount: Float64) {
            self.speed += amount
            if self.speed < 0.0 { self.speed = 0.0 }
        }

        fn brake(mut self, amount: Float64) {
            self.speed -= amount
            if self.speed < 0.0 { self.speed = 0.0 }
        }

        fn display(self) -> String {
            return "{self.year} {self.make} {self.model} — {self.speed:.1} km/h"
        }
    }

    class ElectricCar: Vehicle {
        battery_level: Float64  // 0.0 to 100.0

        init(make: String, model: String, year: Int) {
            super.init(make: make, model: model, year: year)
            self.battery_level = 100.0
        }

        fn charge(mut self, amount: Float64) {
            self.battery_level = (self.battery_level + amount).min(100.0)
        }

        fn display(self) -> String {
            return "{super.display()} 🔋 {self.battery_level:.0}%"
        }
    }

    let car = Vehicle(make: "Toyota", model: "Camry", year: 2024)
    car.accelerate(60.0)
    print("  {car.display()}")

    let tesla = ElectricCar(make: "Tesla", model: "Model 3", year: 2025)
    tesla.accelerate(100.0)
    tesla.battery_level = 75.0
    print("  {tesla.display()}")
}


fn demo_polymorphism() {
    print("\n=== Polymorphism ===")

    trait Drawable {
        fn draw(self)
    }

    struct TextElement {
        content: String
    }

    struct ImageElement {
        path: String
        width: Int
        height: Int
    }

    struct ButtonElement {
        label: String
        action: fn()
    }

    impl Drawable for TextElement {
        fn draw(self) { print("    [Text] {self.content}") }
    }

    impl Drawable for ImageElement {
        fn draw(self) { print("    [Image] {self.path} ({self.width}x{self.height})") }
    }

    impl Drawable for ButtonElement {
        fn draw(self) { print("    [Button] {self.label}") }
    }

    // Polymorphic collection
    let elements: List<&dyn Drawable> = [
        &TextElement { content: "Welcome to Flux!" },
        &ImageElement { path: "logo.png", width: 200, height: 100 },
        &ButtonElement { label: "Click Me", action: fn() { print("Clicked!") } },
        &TextElement { content: "Footer text" },
    ]

    print("  Drawing UI:")
    for element in elements {
        element.draw()
    }
}


fn demo_extension_methods() {
    print("\n=== Extension Methods ===")

    extend Int {
        fn is_even(self) -> Bool = self % 2 == 0
        fn is_odd(self) -> Bool = self % 2 != 0
        fn factorial(self) -> Int {
            if self <= 1 { return 1 }
            return self * (self - 1).factorial()
        }
        fn times(self, action: fn(Int)) {
            for i in 0..self {
                action(i)
            }
        }
    }

    extend String {
        fn is_palindrome(self) -> Bool {
            let reversed = self.chars().reverse().collect_string()
            return self.to_lower() == reversed.to_lower()
        }

        fn word_count(self) -> Int {
            return self.split(" ").filter(fn(w) { not w.is_empty() }).length
        }
    }

    print("  42 is even: {42.is_even()}")
    print("  7 is odd: {7.is_odd()}")
    print("  5! = {5.factorial()}")

    3.times(fn(i) {
        print("  Iteration {i}")
    })

    print("  'racecar' is palindrome: {"racecar".is_palindrome()}")
    print("  'hello' is palindrome: {"hello".is_palindrome()}")
    print("  Word count of 'Hello World Flux': {"Hello World Flux".word_count()}")
}
