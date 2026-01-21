pub trait Problem<'a>: Sized {
    fn parse_input(reader: &mut Reader<'a>) -> Option<Self>;
    fn solve(self) -> String;

    fn test_all(input: &'a str, expected: &str) {
        let mut reader = Reader::new(input);
        let t: usize = reader.lines.next().unwrap().trim().parse().unwrap();

        let mut results = Vec::with_capacity(t);
        for _ in 0..t {
            let problem: Self = reader.next_case().expect("failed to parse input");
            let solution = problem.solve();
            results.push(solution);
        }

        assert_eq!(results.join("\n"), expected);
    }
}

pub struct Reader<'a> {
    pub lines: std::str::Lines<'a>,
}

impl<'a> Reader<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            lines: input.lines(),
        }
    }

    pub fn next_case<T: Problem<'a>>(&mut self) -> Option<T> {
        T::parse_input(self)
    }
}
