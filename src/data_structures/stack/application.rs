use super::stack::Stack;

// Application A: Matching Parenthesis.

pub(self) fn matching_brackets(par: &str) -> bool {
    let mut parens_chars: Vec<char> = Vec::new();
    for parenthesis in par.chars() {
        parens_chars.push(parenthesis);
    }

    let mut index = 0;
    let mut is_match = true;
    let mut stack: Stack<char> = Stack::new();

    while index < parens_chars.len() && is_match {
        let paren = parens_chars[index];
        if '(' == paren {
            stack.push(paren);
        } else {
            if stack.is_empty() {
                is_match = false;
            } else {
                let _ = stack.pop();
            }
        }

        index += 1;
    }

    is_match && stack.is_empty()
}

pub(self) fn check_paren_match(open: char, close: char) -> bool {
    let openers = "({[";
    let closers = ")}]";

    openers.find(open) == closers.find(close)
}

pub(self) fn matching_all_brackets(bracket: &str) -> bool {
    let mut bracket_chars: Vec<char> = Vec::new();

    for brah in bracket.chars() {
        bracket_chars.push(brah)
    }

    let mut index = 0;
    let mut is_a_match = true;
    let mut stack: Stack<char> = Stack::new();

    while index < bracket_chars.len() && is_a_match {
        let brah_char = bracket_chars[index];

        if '(' == brah_char || '{' == brah_char || '[' == brah_char {
            stack.push(brah_char);
        }
        if ')' == brah_char || '}' == brah_char || ']' == brah_char {
            if stack.is_empty() {
                is_a_match = false
            } else {
                let top = stack.pop().unwrap();
                if !check_paren_match(top, brah_char) {
                    is_a_match = false;
                }
            }
        }
        // Skipped all the other letters or numbers or ..
        index += 1
    }

    is_a_match && stack.is_empty()
}

pub(crate) fn test() {
    let test_a = "()(()())";
    let test_b = "(()()))(";
    let test_c = "(){}[[]]";
    let test_d = "(}{{}})[]{]";

    let test_e = "(2+3){func}[abc]";
    let test_f = "(2+3)*(3-1";

    let res_a = matching_brackets(test_a);
    let res_b = matching_brackets(test_b);

    let res_c = matching_all_brackets(test_c);
    let res_d = matching_all_brackets(test_d);

    let res_e = matching_all_brackets(test_e);
    let res_f = matching_all_brackets(test_f);
    println!(
        "The results are as follows: (a and b) -> {} and {}",
        res_a, res_b
    );
    println!(
        "The results are as follows: (c and d) -> {} and {}",
        res_c, res_d
    );
    println!(
        "The results are as follows: (e and f) -> {} and {}",
        res_e, res_f
    );
}

// Application B: Converting Decimal Numbers into Binary.

pub(self) fn conversion(mut decimal: u32, base: u32) -> String {
    let mut reminders: Stack<_> = Stack::new();
    let digit = [
        '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
    ];
    while decimal > 0 {
        let rem = decimal % base;
        reminders.push(rem);

        decimal /= 2
    }

    let mut bin_string = "".to_string();
    while !reminders.is_empty() {
        let mut rem = reminders.pop().unwrap() as usize;
        bin_string += &digit[rem].to_string();
    }

    bin_string
}

pub(crate) fn test_binary() {
    let mut dec = 301;
    let bin = conversion(dec, 2);
    let hex = conversion(dec, 16);
    println!("The conversion from : decimal {dec} = binary {bin} = hexadecimal {hex}");
}
