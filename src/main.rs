use ren_art::mix;
use ren_art::PrimaryColor;
// use art::kinds::PrimaryColor;
// use art::utils::mix; //top level insteas

fn main() {
    let red = PrimaryColor::Red;
    let yellow = PrimaryColor::Yellow;
    mix(red, yellow);
}
