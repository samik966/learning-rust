// Phase 1, step 5: `struct`, `impl`, methods, `&self`.
// JS idea: a class, but the data (struct) and the methods (impl) are written apart.
//
// Exercise: complete each TODO, then run `cargo run`.
// Task 6 is meant to produce a compiler error first. Read it, then fix it.
// Write one comment per task saying what you learned or what the compiler said.

// 1. The data.
// TODO: define `struct Rect` with two fields: `width: f64` and `height: f64`.
struct Rect {
    width: f64,
    height: f64,
}
// 2-5. The behaviour. Put every function below inside ONE `impl Rect { ... }` block.
//
impl Rect {
    // 2. TODO: `fn new(width: f64, height: f64) -> Self`
    //          A constructor: no `self` parameter. Build the Rect with the
    //          field init shorthand (`Self { width, height }`).
    fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
    //
    // 3. TODO: `fn area(&self) -> f64`
    //          Read the fields with `self.width` and `self.height`.
    //
    fn area(&self) -> f64 {
        self.width * self.height
    }
    // 4. TODO: `fn is_square(&self) -> bool`
    //
    fn is_square(&self) -> bool {
        self.width == self.height
    }
    // 5. TODO: `fn scaled(&self, factor: f64) -> Self`
    //          Return a NEW Rect with both sides multiplied by factor.
    //          Call `Self::new` inside it instead of writing the fields again.
    fn scaled(&self, factor: f64) -> Self {
        Self::new(self.width * factor, self.height * factor)
    }
}

fn main() {
    // 2-3.
    // TODO: create `let r = Rect::new(3.0, 4.0);` and print r.area(). Expect 12.
    let r = Rect::new(3.0, 4.0);
    println!("Area: {}", r.area());
    // 4.
    // TODO: print r.is_square() and Rect::new(5.0, 5.0).is_square().
    //       Expect false and true.
    // working as expected.
    println!("Is Square: {}", r.is_square());

    println!("Is Square: {}", Rect::new(5.0, 5.0).is_square());

    // 5.
    // TODO: create `let big = r.scaled(2.0);` and print big.area(). Expect 48.
    //       Then print r.area() again: did `r` change?
    // no it does not change the r binding, because in scaled we called the new function which would create new value and big binds to it.
    let big = r.scaled(2.0);
    println!("Big Area: {}", big.area());
    println!("Original Area: {}", r.area());

    // 6. Fields follow the binding's mutability.
    // TODO: write `r.width = 10.0;` and run. Read the error.
    //       Fix it the step 1 way, then print r.area(). Expect 40.
    // cannot assign to `r.width`, as `r` is not declared as mutable
    // so changed the mutability of r binding

    // changed r to mutable using shadowing we are mutatung width field.
    let mut r = r;
    r.width = 10.0;
    println!("Area: {}", r.area());

    // 7. Printing.
    // TODO: try `println!("{r}");` and read the error. Remove that line, then
    //       print the fields yourself: "Rect 10 x 4".
    //       (The error names a "trait". Traits come in Phase 2: just note what it says.)
    // `Rect` doesn't implement `std::fmt::Display` throws error.
    // println!("{r}");
    println!("Rect {} x {}", r.width, r.height);
}
