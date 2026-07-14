fn main() {
    std::env::args()
        .skip(1)
        .collect::<String>()
        .to_ascii_uppercase()
        .chars()
        .for_each(|c| print!("{} ", c as u8));
}
