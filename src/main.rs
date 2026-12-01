fn main() {
    let mut string = String::from("MATMEX LUCHSHE VSEH");
    println!("{}", process(&mut string));
}

fn process(text: &mut String) -> &str {
    let (start, end) = {
        let trimmed = text.trim_start();
        let start = text.len() - trimmed.len();
        let word_len = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        (start, start + word_len)
    };

    text.push('!');
    &text[start..end]
}

#[cfg(test)]
#[path = "../tests/unit/process.rs"]
mod process_tests;
