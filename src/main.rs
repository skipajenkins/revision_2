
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
