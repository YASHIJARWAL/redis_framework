use crate::commands::Command;
pub fn parse(input:&str)->Command{
    let input = input.trim();
    if input.starts_with("*"){
        return parse_resp(input);
    }
    parse_inline(input)
}
pub fn parse_resp(input:&str)->Command{
    let mut lines = input.split("\r\n");
    let first= match lines.next() {
        Some(lines)=>lines,
        None=>return Command::Invalid,
    };
    let count:usize=match first.strip_prefix('*'){
        Some(num)=>num.parse().unwrap_or(0),
        None=>return Command::Invalid,
    };
    let mut parts =Vec::new();
    for _ in 0..count {
        // $<len>
        let len_line = match lines.next() {
            Some(line) => line,
            None => return Command::Invalid,
        };
        if !len_line.starts_with('$') {
            return Command::Invalid;
        }
        // actual value
        let value = match lines.next() {
            Some(val) => val,
            None => return Command::Invalid,
        };
        parts.push(value);
    }

    build_command(parts)
}
pub fn parse_inline(input: &str)->Command{
    let parts:Vec<&str>= input.split_whitespace().collect();
    build_command(parts)
}
pub fn build_command(parts:Vec<&str>)->Command{
    match parts.as_slice() {
            ["SET",key,value]=>{
                Command::Set((*key).to_string(), (*value).to_string())
            }
            ["GET",key]=>{
                Command::Get((*key).to_string())
            }
            _=>Command::Invalid
    }
}
