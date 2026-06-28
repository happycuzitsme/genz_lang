# genz-lang

A minimalistic interpreter for a Gen-Z themed programming language, written in Rust.

## Features

- **Slang-based syntax**: Write code using popular Gen-Z terms.
- **Interactive REPL**: Execute code line-by-line interactively.
- **File execution**: Run files containing code.

## Keywords and Syntax

| Gen-Z Keyword | Traditional Equivalent | Description |
| :--- | :--- | :--- |
| `bet` | `let` | Declares/binds a variable |
| `bruh` | `print` | Prints an expression to stdout |
| `sus` | `if` | Begins a conditional block |
| `cap` | `else` | Begins an alternative conditional block |
| `rizz` | `while` | Begins a loop block |
| `fr` | `true` | Boolean true literal |
| `nocap` | `false` | Boolean false literal |
| `lit` | `return` | Reserved for return statements |

## Example Code

Here is a simple example demonstrating variable assignment, loop, and conditional statements:

```text
bet count = 0;

rizz count < 5 {
    bet count = count + 1;
    
    sus count == 3 {
        bruh "three is sus";
    } cap {
        bruh count;
    }
}
```

## Getting Started

### Prerequisites

To build and run this project, you need the Rust toolchain installed.

### Running the REPL

Launch the interactive REPL shell:

```bash
cargo run
```

Type code line-by-line. To exit the REPL, type `exit`.

### Running a File

Run a script file:

```bash
cargo run -- path/to/script.gz
```
