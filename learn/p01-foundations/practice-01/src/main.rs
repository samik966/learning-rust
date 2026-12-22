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
// q1 inner: 10
// q1 outer: 11
// Corrected: actual output is inner 11, outer 10 (my numbers were swapped).
// x = 5, then x = 5 * 2 = 10. The block makes a new x = 10 + 1 = 11 and
// prints it. When the block ends, that inner x is gone and the outer x
// (still 10) is printed.
// Why:
// we are shadowing the outer scoped name at first on the let x = x * 2; line and then inside the block shadowing does not change the outer scoped x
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
// Prediction: m = -56
// Why doesn't Rust stop you?
// rust does not know this at compile time. so a bitwise operation on it will return -56
// Corrected: the value is visible here (200). Rust does not stop it because
// `as` is defined to never fail: it keeps the same 8 bits and reads them as
// signed, so 200 - 256 = -56. Checked conversions come later.

fn q2() {
    let n: u8 = 200;
    let m = n as i8;
    println!("q2: {m}");
}

// 3. The `;` trap, plus a surprise.
// TODO: uncomment `half` and the call in q3, run, read the error, fix it.
// Error: return type error because we have used ; so the function returns empty tuple.
// After the fix, predict what half(7) prints: 3
// Why: i am not sure why it did not failed. is it because the compiler does not know the runtime value so it does devision and then casts to i32 and by that dropping decimal places?
// Corrected: no runtime trick and no cast. i32 / i32 is integer division:
// the result is an i32 and the remainder is dropped (7 / 2 = 3,
// -7 / 2 = -3, toward zero). No float exists. For 3.5 use 7.0 / 2.0.
// JS gives 3.5 because it has only one number type.
//
fn half(n: i32) -> i32 {
    n / 2
}
fn q3() {
    println!("q3: {}", half(7));
}

// 4. `if` as an expression.
// TODO: uncomment, run, read the error. Fix it by changing ONE branch.
// Error: the if and else block has incompatible types.
// Why does Rust refuse this?
// else is returning integer but the if is returning char.
fn q4() {
    let score = 70;
    let grade = if score >= 50 { 'P' } else { 'F' };
    println!("q4: {grade}");
}

// 5. Ranges.
// Prediction: a = 6   b = 10
// Why are they different?
// loop for a goes till 4 excluding it, so it add only upto 3
// loop for b goes till 4 including 4 and adds that as well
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
//       Powers of 3: 1, 3, 9, 27, 81, 243, ...

fn first_power_of_3_at_least(n: u32) -> u32 {
    let mut power = 1;
    loop {
        if power >= n {
            break power;
        }
        power *= 3;
    }
}

fn q6() {
    println!("{}", first_power_of_3_at_least(1));
    println!("{}", first_power_of_3_at_least(100));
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
struct Circle {
    radius: f64,
}

impl Circle {
    // associated function
    fn new(radius: f64) -> Self {
        Self { radius }
    }
    // associated function
    fn unit() -> Self {
        Self::new(1.0)
    }
    // method
    fn diameter(&self) -> f64 {
        self.radius * 2.0
    }
    // method
    fn area(&self) -> f64 {
        // Corrected: pi was typed as 3.14169. std::f64::consts::PI avoids such typos.
        3.14159 * self.radius * self.radius
    }
}

fn q7() {
    // TODO: print Circle::new(2.0).area().      Expect about 12.56636.
    // TODO: print Circle::unit().diameter().    Expect 2.
    println!("{}", Circle::new(2.0).area());
    println!("{}", Circle::unit().diameter());
}

// 8. Read the signature. EXPLAIN ONLY: do not fix, leave it commented out.
// The fix needs step 10.
// Cannot assign to `self.x`, which is behind a `&` reference
// this happend because &self is only read only and it does not allow mutation. we could allow if used &mut self. which we are yet to learn.

// struct Point {
//     x: i32,
//      y: i32,
//  }
//
//  impl Point {
//      fn shift(&self, dx: i32) {
//          self.x += dx;
//      }
// }
//
// What does `&self` promise to the caller?
// Why is the compiler right to refuse `self.x += dx`?
// Answer: `&self` promises the caller that their value comes back exactly as
// it was given: the method only reads it. With `let p` (not `mut`),
// `p.shift(5)` could otherwise change p without anyone writing `mut`, which
// breaks the step 1 rule. So the compiler refuses the assignment.

fn main() {
    q1();
    q2();
    q3();
    q4();
    q5();
    q6();
    q7();
}
