// Practice set 1: review of Phase 1, steps 1 to 5.
// Uses only what you have learned so far.
//
// How to work through it:
// - Questions 1, 2 and 5 are "predict, then run". Write your prediction in
//   the comment FIRST, then run `cargo run` and compare.
// - Questions 3 and 4 are commented out because they do not compile.
//   Uncomment one, run, read the error, then fix it. Write in a comment what
//   the compiler stopped you from doing.
// - Questions 6 and 7 ask you to write code.
// - Question 8 is explain-only. Leave it commented out.
//
// Each question is its own function, called from `main` at the bottom.

// 1. Shadowing and blocks.
// Prediction (before running):
// Why:
fn q1() {
    let x = 5;
    let x = x * 2;
    {
        let x = x + 1;
        println!("q1 inner: {x}");
    }
    println!("q1 outer: {x}");
}

// 2. Casts.
// Prediction: m =
// Why doesn't Rust stop you?
fn q2() {
    let n: u8 = 200;
    let m = n as i8;
    println!("q2: {m}");
}

// 3. The `;` trap, plus a surprise.
// TODO: uncomment `half` and the call in q3, run, read the error, fix it.
// Error:
// After the fix, predict what half(7) prints:
// Why:
//
// fn half(n: i32) -> i32 {
//     n / 2;
// }
fn q3() {
    // println!("q3: {}", half(7));
}

// 4. `if` as an expression.
// TODO: uncomment, run, read the error. Fix it by changing ONE branch.
// Error:
// Why does Rust refuse this?
fn q4() {
    // let score = 70;
    // let grade = if score >= 50 { 'P' } else { 0 };
    // println!("q4: {grade}");
}

// 5. Ranges.
// Prediction: a =    b =
// Why are they different?
fn q5() {
    let mut a = 0;
    for i in 1..4 {
        a += i;
    }
    let mut b = 0;
    for i in 1..=4 {
        b += i;
    }
    println!("q5: {a} {b}");
}

// 6. `loop` with a `break` value.
// TODO: write `fn first_power_of_3_at_least(n: u32) -> u32`.
//       Use `loop` and `break value`: no `while`, no `for`.
//       It returns the SMALLEST power of 3 that is >= n.
//       Powers of 3 (start at 1, multiply by 3): 1, 3, 9, 27, 81, 243, ...
//       Examples: n = 1 gives 1, n = 2 gives 3, n = 3 gives 3,
//                 n = 10 gives 27, n = 100 gives 243.
//       Same idea as step 4 task 4, with 3 instead of 2 and n instead of 1000.
fn q6() {
    // TODO: print first_power_of_3_at_least(100). Expect 243.
    // TODO: print first_power_of_3_at_least(1).   Expect 1.
}

// 7. A struct.
// TODO: define `struct Circle { radius: f64 }`.
// TODO: in ONE `impl Circle` block, write:
//       - `fn new(radius: f64) -> Self`
//       - `fn unit() -> Self` that returns a circle of radius 1.0
//         (reuse `Self::new`)
//       - `fn diameter(&self) -> f64`
//       - `fn area(&self) -> f64`, using 3.14159 for pi
// In a comment, mark each one as "associated function" or "method".
fn q7() {
    // TODO: print Circle::new(2.0).area().      Expect about 12.56636.
    // TODO: print Circle::unit().diameter().    Expect 2.
}

// 8. Read the signature. EXPLAIN ONLY: do not fix, leave it commented out.
// The fix needs step 10.
//
// struct Point {
//     x: i32,
//     y: i32,
// }
//
// impl Point {
//     fn shift(&self, dx: i32) {
//         self.x += dx;
//     }
// }
//
// What does `&self` promise to the caller?
// Why is the compiler right to refuse `self.x += dx`?
// Answer:

fn main() {
    q1();
    q2();
    q3();
    q4();
    q5();
    q6();
    q7();
}
