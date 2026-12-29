#[derive(Debug)]
enum Shape {
    Circle(f64),
    Square(f64),
    Triangle(f64, f64), // base, height
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Square(length) => length * length,
        Shape::Triangle(base, height) => 0.5 * base * height,
    }
}

fn largest_shape(shapes: &[Shape]) -> Option<&Shape> {
    shapes
        .iter()
        .max_by(|a, b| area(a).total_cmp(&area(b)))
}

fn main() {
    let shapes = vec![Shape::Circle(5.0), Shape::Square(3.0), Shape::Triangle(4.0, 3.0)];

    // let total_area: f64 = shapes
    //     .iter()
    //     .map(|shape| match shape {
    //         Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
    //         Shape::Square(length) => length * length,
    //         Shape::Triangle(base, height) => 0.5 * base * height,
    //     })
    //     .sum();

    let total_area: f64 = shapes.iter().map(area).sum();
    println!("Total area: {} sq. units", total_area);

    match largest_shape(&shapes) {
    Some(shape) => {
        println!("Largest shape: {:?}", shape);
        println!("Area: {:.2}", area(shape));
    }
    None => println!("No shapes found"),
}

}
