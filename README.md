![PRiTE Cover](cover.png)

# PRiTE

**Write Easy, Work Strong**
Fast. Easy. Safe.

<p align="center">
  <a href="https://marketplace.visualstudio.com/items?itemName=kaptenamv.prite"><img src="https://img.shields.io/badge/VS%20CODE-MARKETPLACE-2563EB?style=for-the-badge" height="42"></a>
  <a href="https://github.com/kaptenamv/PRiTE/releases/latest"><img src="https://img.shields.io/badge/DOWNLOAD-macOS-7C3AED?style=for-the-badge&logo=apple&logoColor=white" height="42"></a>
  <a href="https://p.redotpay.com/m/JjONNWe22s"><img src="https://img.shields.io/badge/DONATE-SUPPORT%20PRiTE-C026D3?style=for-the-badge" height="42"></a>
</p>

PRiTE is a new programming language. Light, fast, easy, and powerful.
1.8MB only. You do not need another language. PRiTE has everything.

```prite
let name = "World"
print "Hello, " + name
```

## A clothing shop in 23 lines

23 lines of PRiTE generate a full clothing shop website with a real
rotating 3D product, 4 color variants, products, cart and checkout.
No HTML. No JavaScript.

```prite
make website "KAPTEN Wear" {
    page "Home" {
        model3d "assets/tshirt.glb"
    }
    make shop {
        product "PRiTE T-Shirt" 35.00
        cart
        buy "Checkout"
    }
}
```

Run it:

```bash
./target/release/prite run examples/clothing_shop.prite
python3 -m http.server 8765
```

Then open http://localhost:8765 and drag the t-shirt.

## How to Use PRiTE

### Method 1: Clone from 【entity-GitHub¦canonical_name=GitHub】 in VS Code

1. Open VS Code
2. Press Cmd + Shift + P
3. Type Git: Clone
4. Paste https://github.com/kaptenamv/PRiTE.git
5. Open the folder
6. In Terminal run:
   cargo build --release
   ./target/release/prite run examples/hello.prite

### Method 2: Install PRiTE Extension from Marketplace

1. Open VS Code
2. Open Extensions (Cmd + Shift + X)
3. Search PRiTE
4. Click Install
5. Open a .prite file and click Run

## Features

- Light: 1.8MB only
- Fast: Built in Rust, runs fast
- Easy: Simple commands like let, print, if
- One clear error with solution

## Games

- 2D Games with real window, physics, sound, particles, save
- 3D Games with cubes, spheres, ground, camera, shading, shadows

## Web

- Websites, Shop, Blog, Portfolio
- Interactive: alert, toggle, onclick, onhover, field
- Real 3D products with model3d: rotate, zoom, change color

## AI

- AI Chat, AI Generate, AI Help, AI Enemies

## Apps and Data

- Mobile Apps, Desktop Apps, Database, Multiplayer, Controller, Video and Camera

```prite
make app mobile {
    text "Mobile App"
    button "Tap Me"
}

make app desktop {
    text "Desktop App"
    button "Click"
}
```

## Install

```bash
git clone https://github.com/kaptenamv/PRiTE.git
cd PRiTE
cargo build --release
```

## Examples

```bash
./target/release/prite run examples/hello.prite
./target/release/prite run examples/clothing_shop.prite
./target/release/prite run examples/game_3d.prite
./target/release/prite run examples/website_full.prite
./target/release/prite run examples/ai_demo.prite
./target/release/prite run examples/all_in_one.prite
```

## Why PRiTE

- PRiTE: 1.8MB
- C++: 1GB+
- JavaScript: 100MB for interactive website
- Python: slow and heavy for AI

## Made by Kapten

