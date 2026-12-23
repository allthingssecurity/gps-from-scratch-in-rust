fn main() {
    let whole = 5.0; // seconds for sound to go from end to end
    let horn = 3.0; // seconds past twelve, on Maya's watch
    let bell = 4.0; // seconds past twelve, on Maya's watch

    let extra = horn + bell - whole;
    let fast = extra / 2.0;
    let from_horn = horn - fast;

    println!("the watch is fast by {fast} seconds");
    println!("the horn is really {from_horn} seconds away");
}
