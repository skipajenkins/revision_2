
# 🦀 Geometry Revision 2 — Enums, Structs & Match Control Flow in Rust

---

This project is a revision exercise covering several foundational Rust concepts:

* Enums

* Structs

* Match control flow

* Method-like function patterns

* Debugging with dbg!() and #[derive(Debug)]

You implement a generic area() function that computes an area based on which geometry variant (rectangle or triangle) is provided, along with a Dimensions struct holding the needed measurements.

It’s a hands-on consolidation of material from The Rust Programming Language.

---

## 🎯 Learning Objectives

By the end of this exercise, you should understand:

✅ Enums

How to define enums and use them in match expressions.

✅ Structs

How to create and instantiate custom structures.

✅ Using Enums + Structs Together

Passing enums and structs as parameters into functions.

✅ Pattern Matching

How match branches allow type-driven behavior.

✅ Debugging Tools

Using:
```bash
#[derive(Debug)]

dbg!()
```
✅ Basic Geometry Calculations

Implementing area calculations based on shape type.

---

## ⚙️ Setting Up the Environment
### 📁Step 1 — Check Rust Installation
```bash
rustc --version
cargo --version
```

If Rust is not installed, use Rustup:
```bash
curl https://sh.rustup.rs -sSf | sh
```
### 📁 Step 2 — Create the Project

If you want to recreate the environment manually:
```bash
cargo new revision_2
cd revision_2
```

Replace src/main.rs with the code below.

### 🧩 Project Code
```bash

// REVISION 2
 //In this revision I revised how to write enums,structs and match control flow in a function.
//How to implement area with a struct and enum as parameters.
//How to create instances of  those struct.enum and area in main.
//How to properly implement the debug macro "dbg!()" and "[#derive(Debug)]".
  
#[derive(Debug)]

enum Geometry{
    Rectangle,
    Triangle,
    
    //OTHER GEOMETRY OPTION WE CAN EXPERIMENT WITH.

    //Square
    //Sphere
}

struct Dimensions{
    length_radius:f32,
    width_height:f32, 
}

fn area(arg_x:Geometry,arg_y:Dimensions) -> f32{
        match arg_x
        {
            Geometry::Rectangle => arg_y.length_radius * arg_y.width_height,
            Geometry::Triangle => (0.50) * arg_y.length_radius * arg_y.width_height,
            
            //AREA FOR THE EXTRA OPTION

            //Geometry::Square => arg_y.length_radius * arg_y.length_radius,
            //Geometry::Sphere => 2.0 * (3.142857) * arg_y.length_radius * arg_y.width_height,
        }
}


fn main() {

    let geo_1 = Geometry::Rectangle;
    let geo_1_dimension = Dimensions{
        length_radius: 3.0,
        width_height : 4.0,
    };
    let area_1 = area(geo_1,geo_1_dimension);
    dbg!(area_1);

    let geo_2 = Geometry::Triangle;
    let geo_2_dimension = Dimensions{
        length_radius: 9.0,
        width_height: 16.0,
    };
    let area_2  = area(geo_2,geo_2_dimension);
    dbg!(area_2);

}   

```

---

## 📐 How the Program Works
🔹 1. Geometry Enum

Represents available shapes:

Variant	Meaning
* Rectangle	Uses length × width
* Triangle	Uses ½ × base × height

You can optionally extend it with square or sphere.

🔹 2. Dimensions Struct

Holds the measuring values needed for area calculations.
```bash
struct Dimensions {
    length_radius: f32,
    width_height: f32,
}
```

This flexible design lets one struct work for multiple geometry types.

🔹 3. The area() Function

A single function handles different shapes using a match:
```bash
match arg_x { ... }
```

Rust forces you to handle all enum variants, giving you compile-time safety.

🔹 4. Debugging with dbg!()
```bash
dbg!(value):
```
Prints both the expression AND its value

Includes file + line number

Returns ownership back (unlike println!)

Example:
```bash
dbg!(area_1);
```
### ▶️ Step 3 — Run the Program
```bash
cargo run
```

---

## 📤 Example Output
```bash
[src/main.rs:32] area_1 = 12.0
[src/main.rs:41] area_2 = 72.0
```

---

## 🧠 Key Concepts Recap
Concept	Explanation
Enum	A type that can be one of several variants
Struct	A custom data model holding fields
Match	Pattern matching for branching logic
dbg!()	Debug macro showing detailed output
#[derive(Debug)]	Enables structs/enums to be printed

---

## 🚀 Future Enhancements

Add new shapes (Square, Circle, Sphere).

Convert area() into a trait implementation.

Add user input to calculate areas dynamically.

Refactor using method syntax (impl Geometry).

---

## 🦀 Built With

Rust

Cargo

A lot of practice & revisions

---

## 📄 License

This project is open-source under the MIT License.
