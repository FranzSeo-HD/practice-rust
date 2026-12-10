fn main() {
    let item = (1234, "product", "30kg");
    println!("Print -> ID: {}, Name: {},  Weight: {}", item.0, item.1, item.2);

    let item = ["1234", "product", "30kg"];
    println!("Print -> ID: {}, Name: {},  Weight: {}", item[0], item[1], item[2]);
}
