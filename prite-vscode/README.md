# PRiTE VS Code Extension

<p align="center">
  <a href="https://github.com/kaptenamv/PRiTE"><img src="https://img.shields.io/badge/GITHUB-PRiTE-7C3AED?style=for-the-badge&logo=github&logoColor=white" height="42"></a>
  <a href="https://github.com/kaptenamv/PRiTE/releases/latest"><img src="https://img.shields.io/badge/DOWNLOAD-macOS-2563EB?style=for-the-badge&logo=apple&logoColor=white" height="42"></a>
</p>


![PRiTE Cover](https://raw.githubusercontent.com/kaptenamv/PRiTE/main/cover.png)

**PRiTE** language support for Visual Studio Code: syntax highlighting, a Run button, and snippets for the PRiTE programming language.

> Write Easy, Work Strong — Fast, Easy, Safe. PRiTE is a light (1.8MB) programming language built in Rust.

## Features

- Syntax highlighting for `.prite` files
- Run button in the editor title bar
- Language configuration (comments, brackets, auto-closing pairs)
- Snippets for common PRiTE constructs

## Installation

1. Open VS Code
2. Open Extensions (`Cmd/Ctrl + Shift + X`)
3. Search **PRiTE**
4. Click **Install**

Or install the `.vsix` package:

```sh
code --install-extension prite-0.0.1.vsix
```

## Usage

1. Create a file with the `.prite` extension, e.g. `hello.prite`.
2. Write your PRiTE code.
3. Click the **Run PRiTE File** button (▶) in the editor title bar, or run in a terminal:

```sh
prite run hello.prite
```

## Code Example

```prite
let name = "World"
print "Hello, " + name

let a = 7
let b = 5
if a > b {
    print a + " is greater than " + b
} else {
    print b + " is greater than or equal to " + a
}

func status {
    print "Health ready"
}

for i in range(5) {
    print "reward " + i
}
```

## Commands

| Command | Description |
| --- | --- |
| `PRiTE: Run PRiTE File` | Save and run the current `.prite` file in a terminal |

## Repository

https://github.com/kaptenamv/PRiTE

## License

MIT — Made by Kapten
