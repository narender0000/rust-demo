use art::mix;
use art::PrimaryColor;
// use art::kinds::PrimaryColor;
// use art::utils::mix; //top level insteas

fn main() {
    let red = PrimaryColor::Red;
    let yellow = PrimaryColor::Yellow;
    mix(red, yellow);
}
