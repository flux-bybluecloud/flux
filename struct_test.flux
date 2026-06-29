struct Point {
    x: Int
    y: Int
}

fn add_points() -> Int {
    let pt = Point { x: 10, y: 20 }
    return pt.x + pt.y
}

fn main() -> Int {
    let result = add_points()
    print(result)
    return 0
}
