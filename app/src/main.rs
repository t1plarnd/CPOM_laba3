
use app::FieldElement;
use std::hint::black_box;
use std::io;
use std::time::Instant;

fn read_element(name: &str) -> FieldElement {
    loop {
        println!("Enter {} in HEX:", name);

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match FieldElement::from_hex(&input) {
            Ok(value) => return value,
            Err(error) => println!("Error: {}", error),
        }
    }
}

fn print_element(name: &str, value: &FieldElement) {
    println!("{}", name);
    println!("HEX: {}", value.to_hex());
    println!("BIN: {}", value.to_bits());
    println!();
}

fn check(condition: bool, name: &str) {
    if condition {
        println!("[OK] {}", name);
    } else {
        println!("[FAILED] {}", name);
    }
}

fn measure<F>(name: &str, iterations: u32, mut operation: F)
where
    F: FnMut(),
{
    let start = Instant::now();

    for _ in 0..iterations {
        operation();
    }

    let elapsed = start.elapsed();
    let average = elapsed.as_nanos() / iterations as u128;

    println!("{:<20} {:>12} ns", name, average);
}

fn main() {
    println!("GF(2^233) FIELD");
    println!("Variant 5");
    println!("f(x) = x^233 + x^9 + x^4 + x + 1");
    println!();

    let zero = FieldElement::zero();
    let one = FieldElement::one();

    let a = read_element("A");
    let b = read_element("B");
    let c = read_element("C");

    println!();
    println!("INPUT ELEMENTS");

    print_element("A", &a);
    print_element("B", &b);
    print_element("C", &c);

    println!("FIELD OPERATIONS");

    print_element("Zero", &zero);
    print_element("One", &one);

    let sum = a.add(&b);
    let product = a.multiply(&b);
    let square = a.square();
    let power = a.power(&c);

    print_element("A + B", &sum);
    print_element("A * B", &product);
    print_element("A^2", &square);
    print_element("A^C", &power);

    println!("Trace(A): {}", a.trace());
    println!();

    match a.inverse() {
        Ok(value) => {
            print_element("Inverse of A", &value);
        }
        Err(error) => {
            println!("Inverse of A: {}", error);
        }
    }

    match b.inverse() {
        Ok(value) => {
            print_element("Inverse of B", &value);
            print_element("A / B", &a.multiply(&value));
        }
        Err(error) => {
            println!("Inverse of B: {}", error);
            println!("A / B cannot be calculated");
        }
    }

    println!("BIT CONVERSION");

    let bits = a.to_bits();
    let restored = FieldElement::from_bits(&bits).unwrap();

    println!("Original HEX: {}", a.to_hex());
    println!("Restored HEX: {}", restored.to_hex());
    println!();
    println!("BENCHMARK");
    println!("Average execution time:");
    println!();

    measure("Addition", 100000, || {
        black_box(a.add(&b));
    });

    measure("Multiplication", 5000, || {
        black_box(a.multiply(&b));
    });

    measure("Square", 5000, || {
        black_box(a.square());
    });

    measure("Power", 500, || {
        black_box(a.power(&c));
    });

    if a != zero {
        measure("Inverse", 500, || {
            black_box(a.inverse().unwrap());
        });
    }

    measure("Trace", 500, || {
        black_box(a.trace());
    });

    measure("To bits", 10000, || {
        black_box(a.to_bits());
    });

    measure("To HEX", 10000, || {
        black_box(a.to_hex());
    });

    measure("From HEX", 10000, || {
        black_box(FieldElement::from_hex(&a.to_hex()).unwrap());
    });

    measure("From bits", 10000, || {
        black_box(FieldElement::from_bits(&bits).unwrap());
    });

    println!();
    println!("PROGRAM FINISHED");
}
