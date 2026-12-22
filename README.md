# learning-rust

Learning Rust from zero to advanced over 13 weeks, coming from
JavaScript/TypeScript: one small exercise crate per concept, a learning
log, and a one-screen cheat sheet per topic. Curriculum: [PLAN.md](PLAN.md).

```
learning-rust/
  CLAUDE.md                   tutor rules
  PLAN.md                     curriculum: phases, steps, method, resources
  learn/
    LEARNING.md               log of concepts, mistakes, questions
    p01-foundations/          one tiny crate per topic exercise
  cheatsheets/                one file per topic
    _TEMPLATE.md
```

## Daily routine (2-3 hours)
- 30-45 min: read the concept or do Rustlings, no AI help.
- ~90 min: do the exercise or apply the concept in your own project; ask Claude only for hints.
- 15-30 min: Claude reviews, then you write the LEARNING.md entry.
- Weekly: quiz, review the week, plan the next. Keep one lighter day.

## Running an exercise
```sh
cd learn/p01-foundations/01-immutability
cargo run
```
