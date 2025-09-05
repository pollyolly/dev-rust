struct Sedan;
impl LandCapable for Sedan {
    /* fn drive(&self) {
      println!("Sedan Driving");
    }*/
}

struct SUV;
impl LandCapable for SUV {
/*    fn drive(&self) {
        println!("SUV driving");
    }*/
}

trait LandCapable {
    //This will print if drive() not exists in impl Sedan
   fn drive(&self) {
        println!("Default drive");
   }
}

trait WaterCapable {
    //This will print if float() not exists in impl SUV
   fn float(&self) {
        println!("Default float");
   }
}
                //This is called Super Traits
trait Amphibious: WaterCapable + LandCapable {}
struct Hovercraft;
impl Amphibious for Hovercraft {}
impl LandCapable for Hovercraft {}
impl WaterCapable for Hovercraft {}

fn driving_sedan(vehicle: &Sedan){
    vehicle.drive();
}
                        //We can also use "&impl LandCapable"
fn driving_suv(vehicle: &dyn LandCapable) {
   vehicle.drive();
}

fn traverse_frozen_lake(vehicle: &impl Amphibious){
    vehicle.drive();
    vehicle.float();
}

fn main(){
    let hc = Hovercraft;
    traverse_frozen_lake(&hc);
    let sedan = Sedan;
    let suv = SUV;
    //sedan.drive();
    driving_sedan(&sedan);
    driving_suv(&suv);
}
