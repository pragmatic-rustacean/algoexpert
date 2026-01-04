
#![allow(unused)]

fn is_anagram(value: &str, compare: &str) -> bool {
    if value.len() != compare.len() {
        return false;
    }

    let mut val_char = Vec::new();
    for val in value.chars() {
        val_char.push(val);
    }
    let mut comp_char = Vec::new();
    for comp in compare.chars() {
        comp_char.push(comp);
    }
    // Loop controlling..
    let mut is_anagram = true;
    let mut found: bool;
    //
    let mut idx: usize = 0;
    let mut idx_1: usize;

    while idx < val_char.len() && is_anagram {
        idx_1 = 0;
        found = false;
        while idx_1 < comp_char.len() && !found {
            if val_char[idx] == comp_char[idx_1] {
                found = true
            } else {
                idx_1 += 1;
            }
        }

        // Replace a character with ' '
        if found {
            comp_char[idx_1] = ' ';
        } else {
            is_anagram = false
        }

        idx += 1;
    }
    is_anagram
}

fn sort_and_compare(value: &str, compare: &str) -> bool {
    if value.len() != compare.len() {
        return false;
    }

    let mut value_char = Vec::new();
    for val in value.chars() {
        value_char.push(val);
    }

    let mut comp_char = Vec::new();
    for comp in compare.chars() {
        comp_char.push(comp);
    }

    // sorting
    value_char.sort();
    comp_char.sort();

    let mut pos: usize = 0;
    let mut is_anagram = true;

    while pos < value_char.len() && is_anagram {
        if value_char[pos] == comp_char[pos] {
            pos += 1;
        } else {
            is_anagram = false
        }
    }

    is_anagram
}

fn count_and_compare(value: &str, compare: &str) -> bool {
    if value.len() != compare.len() {
        return false;
    }

    let mut val_count = [0; 26];
    let mut comp_count = [0; 26];

    for val in value.chars() {
        let pos = (val as usize) - 97;
        val_count[pos] += 1;
    }

    for comp in compare.chars() {
        let pos = (comp as usize) - 97;
        comp_count[pos] += 1;
    }

    let mut pos = 0;
    let mut is_anagram = true;

    while pos < 26 && is_anagram {
        if val_count[pos] == comp_count[pos] {
            pos += 1;
        } else {
            is_anagram = false;
        }
    }
    is_anagram
}
