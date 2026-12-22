// Phase 1, step 1: immutable by default, `let mut`, shadowing.
// JS idea: everything is `const` unless you ask.
//
// Exercise: this file has 5 "cannot assign twice to immutable variable"
// errors. Run `cargo run`, read each error, and fix it.
// For each fix, decide: should it be `let mut`, or shadowing (`let x = ...` again)?
// Write one comment per fix saying why you chose it.

fn main() {
    // 1. A counter
    // Reason for mut: count value is changing so we use mut to say this variable is mutable
    let mut count = 0;
    count = count + 1;
    println!("count = {count}");

    // 2. A running total
    // Reason for mut: total value is changing so we use mut to say this variable is mutable
    let mut total = 10;
    total += 5;
    println!("total = {total}");

    // 3. Cleaning up a value once, then never changing it again
    // Reason for let: Using shadowing here because we are binding the same value with new trimmed value. final value still remains immutable.
    let input = "  hello  ";
    let input = input.trim();
    println!("input = '{input}'");

    // 4. A loop that builds a string
    // Reason for mut: String message inside the for block is like block scoped and shadowing will work only inside that block, so used mut so that the outher variable binding updates.
    let mut message = String::new();
    for word in ["rust", "is", "fun"] {
        message = message + word + " ";
    }
    println!("message = {message}");

    // 5. Reassigning after a check
    // Same reason here.
    let mut limit = 100;
    if limit > 50 {
        limit = 50;
    }
    println!("limit = {limit}");
}
