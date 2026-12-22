// Phase 1, step 3: functions, last-expression return, no `;`.
// JS idea: an arrow function `(x) => x * 2` returns its last expression.
//
// Exercise: complete each TODO, then run `cargo run`.
// Task 2 is meant to produce a compiler error first. Read it, then fix it.
// Write one comment per task saying what you learned or what the compiler said.
//
// Note: the plan's fizzbuzz needs `if` and loops (step 4), so it moves there.

// 1. A function with typed parameters and a return type.
// TODO: write `fn c_to_f(c: f64) -> f64` that returns c * 9.0 / 5.0 + 32.0.
//       Do not use the `return` keyword. Do not end the body with `;`.
fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}
// 2. The semicolon trap.
// TODO: write `fn double(n: i32) -> i32` whose body is `n * 2;` (WITH the `;`).
//       Run, read the error, write a comment explaining it, then fix it.
fn double(n: i32) -> i32 {
    n * 2
}

// 3. Returning more than one value.
// TODO: write `fn rect_stats(width: f64, height: f64) -> (f64, f64)`
//       that returns (area, perimeter) as a tuple.
fn rect_stats(width: f64, height: f64) -> (f64, f64) {
    (width * height, 2.0 * (width + height))
}
// 4. A function that returns nothing.
// TODO: write `fn print_temp(c: f64)` (no `->`) that prints
//       "<c> C = <f> F", using c_to_f to get f.
fn print_temp(c: f64) {
    let f = c_to_f(c);
    println!("{c} C = {f} F");
}

fn main() {
    // 1.
    // TODO: call c_to_f(100.0) and print the result. Expect 212.
    // Rust returns the last expression, given it does not have ';' at the end

    let value = c_to_f(100.0);
    println!("c: {value}");

    // 2.
    // TODO: call double(21) and print the result. Expect 42.
    // i tried adding only ; not return it complained:
    // "mismatched types expected `i32`, found `()`"

    let v = double(21);
    println!("{v}");

    // 3.
    // TODO: call rect_stats(3.0, 4.0) and destructure the tuple into
    //       `area` and `perimeter` in one `let`. Print both. Expect 12 and 14.
    // Had to use 2.0 for float mulitiplication; returned the tuple as the last-expression return

    // destrcutred the tuple and printed it.
    let (area, perimeter) = rect_stats(3.0, 4.0);
    println!("area: {area}, perimeter: {perimeter}");

    // 4.
    // TODO: call print_temp(36.6).
    // this function will not return anything, or we can say it will return empty tuple

    print_temp(36.6);

    // 5. Blocks are expressions too.
    // TODO: declare `let squared_plus_one = { ... };` where the block
    //       declares `let x = 7;` and ends with `x * x + 1` (no `;`).
    //       Print it. Expect 50.
    // learned that block can assign value with the last expression returned.
    let squared_plus_one = {
        let x = 7;
        x * x + 1
    };

    println!("{squared_plus_one}");
}
