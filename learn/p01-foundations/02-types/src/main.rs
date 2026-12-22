// Phase 1, step 2: typed integers, floats, bool, char, tuples.
// JS idea: TypeScript `number`, but every number says its size.
//
// Exercise: complete each TODO, then run `cargo run`.
// Some TODOs are meant to produce a compiler error first. Read it, then fix it.
// Write one comment per task saying what the compiler stopped you from doing.

fn main() {
    // 1. Celsius to Fahrenheit. Formula: F = C * 9 / 5 + 32
    // When created fahrenheit the compiler complained  about integer and float mulltiplcation error. so converted the 9, 5 and 32 to float.
    let celsius: f64 = 36.6;
    let fahrenheit: f64 = celsius * 9.0 / 5.0 + 32.0;
    // TODO: declare `fahrenheit` with an explicit f64 type, using the formula
    //       exactly as written above first. Then fix what the compiler says.
    println!("{celsius} C = {fahrenheit} F");

    // 2. Integer sizes. A u8 holds 0 to 255.
    // the next cannot be u8, it exceeds the u8 size, so i think `as` should work to cast the max_bytes to u16.
    let max_byte: u8 = 255;
    // TODO: declare `next: u8 = max_byte + 1;` and run. Read the error.
    //       Then change the TYPES (not the values) so `next` holds 256.
    let next: u16 = max_byte as u16 + 1;
    println!("next = {next}");

    // 3. Mixing integer and float. 1,000,000 rows, each 0.25 KB.
    // cannot multiply `u32` by `f64`. again used `as`, alternatively we could change the rows to f64 and add .0 to it.
    let rows: u32 = 1_000_000;
    let kb_per_row: f64 = 0.25;
    // TODO: declare `total_kb: f64` as rows times kb_per_row.
    //       Run it, read the error, fix it with `as`.
    let total_kb: f64 = rows as f64 * kb_per_row;
    println!("total = {total_kb} KB");
    // 4. bool and char
    // TODO: declare `is_header: bool` set to true.
    let is_header: bool = true;

    // TODO: declare `delimiter: char` set to a comma.
    // mismatched types got &str instead of char
    let delimiter: char = ',';
    //       Try double quotes first, read the error, then fix it.
    println!("header? {is_header}, delimiter = {delimiter}");

    // 5. Tuples: a cell address as (row, column)
    // TODO: declare `cell: (u32, u32)` set to row 3, column 5.
    let cell: (u32, u32) = (3, 5);
    let (row, col) = cell;
    let row1 = cell.0;
    let col1 = cell.1;
    // TODO: read it two ways: `cell.0` / `cell.1`, and destructuring
    //       `let (row, col) = cell;`
    println!("row {row}, col {col}");
    println!("row1 {row1}, col1 {col1}");

    // 6. Predict. No annotation: what type does Rust pick?
    // TODO: write your guess in a comment next to each line.
    //       I will tell you the answer when I review.
    let a = 5; // guess: i32
    let b = 2.0; // guess: f64
    let _ = (a, b); // only silences "unused variable" warnings; ignore it
    // what needs to do here for _?

    let x: i32 = 300;
    let c = x as u8; // compiles, c = 44
    println!("c: {c}")
}
