//! The book's quiz, in your terminal: cargo run -q -- ch01
//! The questions are in the files ch01.txt to ch12.txt, beside this program.

use std::collections::VecDeque;
use std::io::{self, BufRead, Write};

const TRIES: u32 = 3; // after this many wrong answers we show the right one

struct Question {
    ask: String,
    hints: Vec<String>,
    accept: String, // a number, a number and how far off it may be, or a letter
    answer: String,
}

/// Each question is a few lines that begin with a word and a colon. An empty line ends the question.
/// A line that begins with a space belongs to the line above it.
fn read(text: &str) -> Vec<Question> {
    let mut questions = Vec::new();
    for block in text.split("\n\n").filter(|block| !block.trim().is_empty()) {
        let mut q = Question { ask: String::new(), hints: Vec::new(), accept: String::new(), answer: String::new() };
        for line in block.trim().lines() {
            if line.starts_with(' ') {
                q.ask += "\n";
                q.ask += line;
                continue;
            }
            let (word, rest) = line.split_once(": ").expect("a line needs a word and a colon");
            match word {
                "ask" => q.ask = rest.to_string(),
                "hint" => q.hints.push(rest.to_string()),
                "accept" => q.accept = rest.to_string(),
                "answer" => q.answer = rest.to_string(),
                _ => panic!("unknown word: {word}"),
            }
        }
        questions.push(q);
    }
    questions
}

/// The numbers in an answer: "340 x 4 = 1,360 metres" gives 340, 4 and 1360.
fn numbers(text: &str) -> Vec<f64> {
    let plain = text.replace(',', "").replace('−', "-");
    plain
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .filter_map(|piece| piece.trim_end_matches('.').parse().ok())
        .collect()
}

/// Is this answer right? For a sum we look at the last number, and also at the first ("3 of them, 2 + 1").
fn right(accept: &str, typed: &str) -> bool {
    let mut parts = accept.split_whitespace();
    let wanted = parts.next().expect("accept needs a value");
    let Ok(value) = wanted.parse::<f64>() else {
        let word = typed.trim().trim_start_matches('(').to_lowercase();
        let mut letters = word.chars();
        let first = letters.next().map(String::from);
        return first.as_deref() == Some(wanted) && !letters.next().is_some_and(char::is_alphanumeric);
    };
    let slack: f64 = parts.next().map_or(0.000_001, |s| s.parse().expect("a number"));
    let found = numbers(typed);
    [found.first(), found.last()].into_iter().flatten().any(|n| (n - value).abs() <= slack)
}

/// Ask everything. A question that was answered wrongly comes back later.
fn session(questions: &[Question], input: &mut impl BufRead, out: &mut impl Write) -> io::Result<()> {
    let mut queue: VecDeque<(usize, u32, usize)> = (0..questions.len()).map(|i| (i, 0, 0)).collect();
    let (mut first_try, mut done) = (0, 0);
    writeln!(out, "Type your answer. Or type h for a hint, s to see the answer, q to stop.")?;
    'questions: while let Some((i, mut wrong, mut hint)) = queue.pop_front() {
        let q = &questions[i];
        writeln!(out, "\nQuestion {}: {}", i + 1, q.ask)?;
        loop {
            write!(out, "> ")?;
            out.flush()?;
            let mut typed = String::new();
            if input.read_line(&mut typed)? == 0 {
                break 'questions;
            }
            match typed.trim() {
                "" => continue,
                "q" => break 'questions,
                "s" => writeln!(out, "{}", q.answer)?,
                "h" => {
                    match q.hints.get(hint) {
                        Some(text) => writeln!(out, "Hint: {text}")?,
                        None => writeln!(out, "There are no more hints. Type s to see the answer.")?,
                    }
                    hint += 1;
                    continue;
                }
                typed if right(&q.accept, typed) => {
                    writeln!(out, "Yes. {}", q.answer)?;
                    if wrong == 0 {
                        first_try += 1;
                    }
                }
                _ => {
                    wrong += 1;
                    if wrong < TRIES {
                        writeln!(out, "Not yet. We'll come back to this one.")?;
                        queue.push_back((i, wrong, hint));
                        continue 'questions;
                    }
                    writeln!(out, "Not this time. {}", q.answer)?;
                }
            }
            done += 1;
            break;
        }
    }
    writeln!(out, "\n{done} of {} questions done, {first_try} right at the first try.", questions.len())
}

fn main() -> io::Result<()> {
    let name = std::env::args().nth(1).unwrap_or_default();
    let known = name.len() == 4 && name.starts_with("ch");
    match std::fs::read_to_string(format!("{name}.txt")) {
        Ok(text) if known => session(&read(&text.replace("\r\n", "\n")), &mut io::stdin().lock(), &mut io::stdout()),
        _ => {
            println!("Which chapter? From the folder code/quiz, type for example: cargo run -q -- ch01");
            println!("There is a quiz for each chapter from ch01 to ch12.");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        assert!(right("1360", "340 x 4 = 1,360 metres"));
        assert!(right("1360", "1360"));
        assert!(right("3.8 0.01", "3.8 s."));
        assert!(right("3", "3, because 2 + 1"));
        assert!(!right("1360", "1361"));
        assert!(!right("1360", "no idea"));
        assert!(right("b", "B") && right("b", "(b)") && right("b", "b) towards it"));
        assert!(!right("b", "a") && !right("b", "because") && !right("b", ""));
    }

    #[test]
    fn every_chapter_has_six_good_questions() {
        for chapter in 1..=12 {
            let questions = read(&std::fs::read_to_string(format!("ch{chapter:02}.txt")).unwrap());
            assert_eq!(questions.len(), 6, "chapter {chapter}");
            for q in questions {
                assert!(!q.hints.is_empty() && !q.answer.is_empty(), "{}", q.ask);
                match q.accept.split_whitespace().next().unwrap().parse::<f64>() {
                    // the shown answer must itself hold the number that we accept
                    Ok(value) => {
                        let slack = q.accept.split_whitespace().nth(1).map_or(1e-6, |s| s.parse().unwrap());
                        assert!(numbers(&q.answer).iter().any(|n| (n - value).abs() <= slack), "{}", q.ask)
                    }
                    Err(_) => {
                        assert_eq!(q.ask.matches("\n  (").count(), 3, "{}", q.ask);
                        assert!(q.answer.starts_with(&format!("({})", q.accept)), "{}", q.ask);
                    }
                }
            }
        }
    }

    #[test]
    fn a_wrong_answer_comes_back() {
        let questions = read("ask: One?\nhint: x\naccept: 1\nanswer: 1.\n\nask: Two?\nhint: y\naccept: 2\nanswer: 2.\n");
        let mut out = Vec::new();
        session(&questions, &mut "9\nh\n2\n1\n".as_bytes(), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.matches("Question 1").count(), 2);
        assert!(text.contains("Hint: y") && text.ends_with("2 of 2 questions done, 1 right at the first try.\n"));
    }
}
