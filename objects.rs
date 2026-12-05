use std::collections::HashMap;

fn main() {
    // 1. Replace the existing values with your own information, then add a new property named city.
    let mut me: HashMap<String, String> = HashMap::new();
    me.insert("name".to_string(), "Jake Overall".to_string());
    me.insert("age".to_string(), "29".to_string());
    me.insert("hair color".to_string(), "brown".to_string());

    // 2. Iterate over the object and print the property (key) names.
    //    Expected: name, age, hair color, city (order may vary)
}
