//! A parser over a slice of its own that steps back where a rule does not fit: `split_first().map(..)` that writes the rest
//! back, and the slice kept to go back to, as `read_char` of the parser for IP addresses in rustls-pki-types.
struct Parser<'a> {
    state: &'a [u8],
}

impl<'a> Parser<'a> {
    fn new(input: &'a [u8]) -> Parser<'a> {
        Parser { state: input }
    }

    fn read_char(&mut self) -> Option<char> {
        self.state.split_first().map(|(&b, tail)| {
            self.state = tail;
            char::from(b)
        })
    }

    fn read_dot(&mut self) -> Option<()> {
        let state = self.state;
        let found = self.read_char();
        if found != Some('.') {
            self.state = state;
            return None;
        }
        Some(())
    }

    fn read_number(&mut self) -> Option<u8> {
        let state = self.state;
        let mut result = 0u32;
        let mut digits = 0;
        loop {
            let before = self.state;
            let Some(d) = self.read_char().and_then(|c| c.to_digit(10)) else {
                self.state = before;
                break;
            };
            result = result * 10 + d;
            digits += 1;
        }
        if digits == 0 || result > 255 {
            self.state = state;
            return None;
        }
        Some(result as u8)
    }

    fn read_address(&mut self) -> Option<[u8; 4]> {
        let mut groups = [0; 4];
        for i in 0..4 {
            if i > 0 {
                self.read_dot()?;
            }
            groups[i] = self.read_number()?;
        }
        Some(groups)
    }
}

fn main() {
    for text in ["127.0.0.1", "10.0.300.1", "1.2.3", "8.8.4.4/24", "", "x"] {
        let bytes = text.as_bytes().to_vec();
        let mut parser = Parser::new(&bytes);
        let address = parser.read_address();
        println!("{text:?} {address:?} leaves {:?}", parser.state);
        println!("{:?} then {:?}", parser.read_char(), parser.state.len());
    }
}
