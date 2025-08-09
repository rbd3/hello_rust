#![allow(unused)]

#[derive(Debug)]
struct Point {
    x: f32,
    y: f32,
}

//implement methods for Point
impl Point {
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    fn move_to(&mut self, new_x: f32, new_y: f32) {
        self.x = new_x;
        self.y = new_y;
    }
}

//TRAIT
struct Solidity {
    version: String,
}

struct Rust {
    version: String,
}

trait  Compiler {
    fn compile(&self, file_path: &str) -> String;
}

impl Compiler for Solidity {
    fn compile(&self, file_path: &str) -> String {
        format!("Solidity {}", file_path)
    }
    
}

fn compile(lang: &impl Compiler, file_path: &str) -> String {
    lang.compile(file_path)
}

fn main() {
    println!("Hello, world!");
    let mut p = Point { x: 3.0, y: 4.0 };
    p.move_to(1.0, 3.0);
    println!("Point after moving: {:?}", p);

    // Using the Compiler trait
    let sol = Solidity { version: "0.8".to_string() };
    let rust = Rust { version: "1.60".to_string() };

    println!("sol compile: {}", sol.compile("hello.sol"));
   // println!("rust compile: {}", rust.compile());

   println!("sol compile: {}", compile(&sol, "hello.rs"));
   // println!("Solidity compile: {}", compile(&rust, "hello.rs"));
}
