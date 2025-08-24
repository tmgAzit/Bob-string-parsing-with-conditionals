pub fn reply(message: &str) -> &str {
    let message = message.trim();
    let is_question = message.ends_with('?');
    let has_letters = message.chars().any(|c| c.is_alphabetic());
    let is_yelling = has_letters && message == message.to_uppercase();

    if message.is_empty() {
        return "Fine. Be that way!";
    }

    match (is_yelling, is_question) {
        (true, true) => "Calm down, I know what I'm doing!",
        (true, false) => "Whoa, chill out!",
        (false, true) => "Sure.",
        _ => "Whatever.",
    }
}
