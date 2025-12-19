fn main() {
    let string1 = String::from("Yankho");
    let string2 = String::from(" Ngolleka");

    let concatenated_string = concatenate_strings(&string1, &string2);

    println!("{}", concatenated_string);
}

fn concatenate_strings(s: &str, r: &str) -> String {
    let mut result = s.to_string();
    result.push_str(r);

    result
}
