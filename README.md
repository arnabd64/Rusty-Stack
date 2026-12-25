# 🦀 Rusty LIFO Stack

A small, fixed-capacity **stack** of decimal numbers, written in Rust to learn the language. 📚

## 🏠 Where this code lives

| Repository | Link |
|---|---|
| ⭐ **Main repository** | https://git.arnab-homelab.cc/arnab/Rusty-LIFO-Stack |
| 🪞 **GitHub mirror** | https://github.com/arnabd64/Rusty-Stack |

🐛 **Found a bug or have a question?** Anyone can [open an issue on GitHub](https://github.com/arnabd64/Rusty-Stack/issues).

## 🥞 What is a LIFO stack?

**LIFO** means **L**ast **I**n, **F**irst **O**ut. Think of a pile of plates: you add to the top, and you take from the top.

```text
push(1.0)    push(2.0)    push(3.0)    pop() → 3.0

                          │ 3.0 │ ⬅ top
             │ 2.0 │ ⬅    │ 2.0 │      │ 2.0 │ ⬅ top
│ 1.0 │ ⬅    │ 1.0 │      │ 1.0 │      │ 1.0 │
└─────┘      └─────┘      └─────┘      └─────┘
```

## 📁 Project layout

```text
Rusty-LIFO-Stack/
├── src/
│   ├── lib.rs          # 🧠 The Stack itself (library)
│   └── main.rs         # 🚪 Program entry point (binary)
├── tests/
│   └── test_stack.rs   # 🧪 Integration tests
├── Cargo.toml          # 📦 Project settings
└── Cargo.lock          # 🔒 Exact dependency versions
```

## 🚀 Getting started

You need [Rust](https://rustup.rs) **1.85 or newer**, because the project uses the 2024 edition.

```bash
git clone https://git.arnab-homelab.cc/arnab/Rusty-LIFO-Stack.git
cd Rusty-LIFO-Stack

cargo build   # 🔨 compile
cargo test    # 🧪 run the tests
cargo run     # ▶️ run main.rs
```

> ℹ️ `cargo run` currently prints only `Hello, world!`. It also warns that `Stack` is imported but unused. The stack is exercised by the tests.

## 🧰 API

| Method | What it does | Returns |
|---|---|---|
| `Stack::new(capacity)` | 🆕 Creates an empty stack. Panics if `capacity` is negative. | `Stack` |
| `push(value)` | ⬆️ Adds a value on top | `Some(new_head)`, or `None` if full |
| `pop()` | ⬇️ Removes the top value | `Some(value)`, or `None` if empty |
| `peek()` | 👀 Reads the top value without removing it | `Some(value)`, or `None` if empty |
| `get_head()` | 📍 Gives the index of the top item | `-1` if empty |

### ✨ Example

The package is named `cli_stack`, so that is the name you import.

```rust
use cli_stack::Stack;

fn main() {
    let mut stack = Stack::new(2);

    assert_eq!(stack.push(1.0), Some(0));
    assert_eq!(stack.push(2.0), Some(1));
    assert_eq!(stack.push(3.0), None); // 🚫 full

    assert_eq!(stack.peek(), Some(2.0));
    assert_eq!(stack.pop(), Some(2.0));
}
```

---

## 🎓 Rust concepts in this codebase

### 1. 📦 Packages and crates

A **crate** is a unit of compiled Rust code. This package has two:

- `lib.rs` is the **library crate**, which holds reusable logic.
- `main.rs` is the **binary crate**, which is the program you run.

`main.rs` and the tests bring the stack into scope with `use`:

```rust
use cli_stack::Stack;
```

### 2. 🏗️ Structs

A `struct` groups related data under one name.

```rust
pub struct Stack {
    head: i32,       // 📍 index of the top item
    capacity: i32,   // 📏 maximum number of items
    stack: Vec<f32>  // 🗃️ the items
}
```

### 3. 🔐 Visibility (`pub`)

Everything is **private by default**. `Stack` and its methods are `pub`, but its fields are not. Outside code cannot change `head` directly and break the stack, so it reads it through `get_head()`. This is called **encapsulation**.

### 4. 🔢 Types and casting

| Type | Meaning |
|---|---|
| `i32` | Signed 32-bit integer (can be negative, so `-1` works) |
| `f32` | 32-bit floating-point (decimal) number |
| `usize` | Unsigned integer used for sizes and indexes |
| `bool` | `true` or `false` |

Rust does not convert between number types silently. You ask for it with `as`:

```rust
self.stack[self.head as usize]
```

⚠️ Be careful: `-1 as usize` becomes a huge number. That is why `Stack::new(-1)` panics.

### 5. 🛠️ `impl` blocks, `Self` and constructors

`impl Stack { ... }` is where the behaviour of `Stack` lives. `Self` is shorthand for `Stack`.

```rust
pub fn new(capacity: i32) -> Self {
    Self {
        head: -1,
        capacity: capacity,
        stack: Vec::with_capacity(capacity as usize)
    }
}
```

Rust has no special constructor keyword. `new` is just a naming convention. It takes no `self`, so it is an **associated function**, called with `::` as in `Stack::new(3)`. Functions that take `self` are **methods**, called with `.` as in `stack.pop()`.

### 6. 🤝 Borrowing (`&self` and `&mut self`)

This is one of Rust's most important ideas.

| Syntax | Meaning | Used by |
|---|---|---|
| `&self` | 👀 Borrow to **read** | `get_head`, `peek` |
| `&mut self` | ✏️ Borrow to **change** | `push`, `pop` |

Borrowing lets a method use the stack without taking **ownership** of it, so you can keep using the stack afterwards. At any moment you can have many readers **or** one writer, never both. The compiler checks this for you. 🛡️

### 7. ✏️ Mutability

Variables cannot be changed unless you say so with `mut`.

```rust
let stack = Stack::new(3);      // 🔒 can peek, cannot push
let mut stack = Stack::new(3);  // 🔓 can push and pop
```

### 8. 🗃️ Vectors (`Vec<T>`)

A `Vec` is a growable list. `Vec<f32>` holds `f32` values. `Vec::with_capacity` reserves memory up front.

A `Vec` can still grow past that reserved space. The fixed limit comes from the check inside `push`.

### 9. 🎁 `Option<T>`

Rust has no `null`. A value that might be missing is an `Option`:

- `Some(value)` ✅ there is something
- `None` ❌ there is nothing

So `pop()` on an empty stack returns `None` instead of crashing, and the caller has to handle that case.

### 10. 🔀 Pattern matching (`match`)

`match` checks a value against patterns, and you must cover **every** possibility.

```rust
match self.stack.pop() {
    None => None,
    Some(value) => {
        self.head -= 1;
        Some(value)   // 📤 take the value out and pass it on
    }
}
```

### 11. ↩️ Expressions and implicit returns

The last expression in a block, written **without** a semicolon, is its value.

```rust
pub fn get_head(&self) -> i32 {
    self.head   // no `return`, no `;`
}
```

### 12. 📢 Macros

Names ending in `!` are **macros**, which generate code at compile time. Examples here are `println!`, `assert!` and `assert_eq!`.

### 13. 🧪 Testing

Files in `tests/` are **integration tests**. They use your library like an outside user would, so they can only reach `pub` items.

| Tool | Purpose |
|---|---|
| `#[test]` | 🏷️ Marks a function as a test |
| `assert_eq!(a, b)` | ⚖️ Fails if `a` and `b` differ |
| `assert!(x)` | ✔️ Fails if `x` is false |
| `#[should_panic]` | 💥 The test passes only if the code panics |
| `.expect("msg")` | 📤 Unwraps a `Some`, or panics with your message on `None` |

The 12 tests cover empty and full stacks, LIFO order, reuse after emptying, zero and negative capacity, and special floats.

🤓 **Fun fact:** `NaN` (Not a Number) is not equal to anything, even itself. That is why the tests use `is_nan()` instead of `assert_eq!`.

---

## 🌱 Ideas to try next

These are good practice exercises:

1. 🧹 Remove `head` and use `self.stack.len()`, which already tracks the size.
2. 📏 Make `capacity` a `usize`, so negative values are impossible.
3. ✂️ Write `capacity` instead of `capacity: capacity` (field init shorthand).
4. 🔀 Use `if`/`else` instead of `match` on a `bool`. `pop` can simply return `self.stack.pop()` once `head` is gone.
5. 🧬 Make it generic (`Stack<T>`) so it can hold any type.
6. 💻 Turn `main.rs` into an interactive command-line program.
