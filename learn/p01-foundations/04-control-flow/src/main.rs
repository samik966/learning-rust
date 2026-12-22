// Phase 1, step 4: control flow, ranges, `loop`.
// JS idea: same `if`, `for`, `while`, but `if` and `loop` produce values.
//
// Exercise: complete each TODO, then run `cargo run`.
// Task 5 is meant to produce a compiler error first. Read it, then fix it.
// Write one comment per task saying what you learned or what the compiler said.

// 1. `if` as an expression.
// TODO: write `fn abs(n: i32) -> i32` whose whole body is one
//       `if ... { ... } else { ... }` expression (no `return`, no `let`).
// Rust does not have ternary expresion equivalent to js/ts, so instead we can use if else in expression each if else block can return something.
fn abs(n: i32) -> i32 {
    if n >= 0 { n } else { -n }
}
// 2. `for` over a range.
// TODO: write `fn sum_evens(start: u32, end: u32) -> u32` that adds every
//       even number from start to end, INCLUDING end. Use `for` and `if`.
//       Hint: `%` is remainder, as in JS.

//the range operator helps to iterate over a range of values instead of traditional c style loop statement.
fn sum_evens(start: u32, end: u32) -> u32 {
    let mut sum = 0;
    for i in start..=end {
        if i % 2 == 0 {
            sum += i;
        }
    }
    sum
}

// 3. FizzBuzz (moved here from step 3).
// TODO: write `fn fizzbuzz(n: u32)` that prints "FizzBuzz" if n is divisible
//       by 3 and 5, "Fizz" if by 3, "Buzz" if by 5, otherwise the number.
//       Use `if` / `else if` / `else`, each branch calling println!.
// i used if else if else ladder but the compiler is showing warning and telling to use n.is_multiple_of(5), sticking to the ladder.

fn fizzbuzz(n: u32) {
    if n % 3 == 0 && n % 5 == 0 {
        println!("FizzBuzz");
    } else if n % 3 == 0 {
        println!("Fizz");
    } else if n % 5 == 0 {
        println!("Buzz");
    } else {
        println!("{n}");
    }
}

fn main() {
    // 1.
    // TODO: print abs(-7) and abs(7). Expect 7 and 7.
    println!("abs of -7: {}", abs(-7));
    println!("abs of 7: {}", abs(7));
    // 2.
    // TODO: print sum_evens(1, 10). Expect 30.
    //       Then try `start..end` instead of `start..=end`: what changes?
    // when using start..end it returns 20, because it runs only till 10 excluding 10.
    println!("sum_evens: {}", sum_evens(1, 10));

    // 3.
    // TODO: call fizzbuzz for every number from 1 to 15 with a `for` loop.
    for i in 1..=15 {
        fizzbuzz(i);
    }
    // 4. `loop` returns a value with `break`.
    // TODO: start `let mut power = 1;` and use `loop` to double it until it
    //       is at least 1000. Make the loop itself the value:
    //       `let first_big = loop { ... };`  Print it. Expect 1024.

    let mut power = 1;
    let first_big = loop {
        if power >= 1000 {
            break power;
        }
        power *= 2;
    };

    println!("first_big: {first_big}");

    // 5. No truthiness.
    // TODO: start `let mut countdown = 3;` and write `while countdown { ... }`
    //       that prints countdown and subtracts 1. Run, read the error.
    //       Fix the condition, then print "liftoff" after the loop.
    // countdown is integer not bool, and while expects condition to be bool expression, so it throws error:
    // mismatched types expected `bool`, found integer

    let mut countdown = 3;
    while countdown > 0 {
        println!("{countdown}");
        countdown -= 1;
    }
    println!("liftoff");
}
