use crate::utils::{Problem, Reader};

#[allow(dead_code)]
struct Demo<'a> {
    n: usize,
    words_line: &'a str,
}

impl<'a> Problem<'a> for Demo<'a> {
    fn parse_input(reader: &mut Reader<'a>) -> Option<Demo<'a>> {
        let n: usize = reader.lines.next()?.trim().parse().ok()?;
        let words_line = reader.lines.next()?;
        Some(Demo { n, words_line })
    }

    fn solve(self) -> String {
        let words: Vec<&str> = self.words_line.split_whitespace().collect();
        debug_assert_eq!(words.len(), self.n);

        // Example: return first character of each word joined
        words.iter().map(|w| w.chars().next().unwrap()).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::{problems::demo::Demo, utils::Problem};

    #[test]
    fn sample() {
        let input = "\
3
4
amir rima amin nima
1
codeforces
3
a ab abc
";
        let expected = "\
aran
c
aaa";
        Demo::test_all(input, expected);
    }
}
