// A `dyn` whose associated type is said to be a number, which a method takes by value: the trait takes it away for any type.
pub trait Marshall {
    type Input;
    fn marshall(&self, input: Self::Input) -> String;
}
pub struct Number(u32);
impl Marshall for Number { type Input = u32; fn marshall(&self, input: u32) -> String { format!("number {}", input + self.0) } }
pub struct Text;
impl Marshall for Text { type Input = String; fn marshall(&self, input: String) -> String { format!("text {input}") } }

pub struct Both { good: Box<dyn Marshall<Input = u32>>, bad: Box<dyn Marshall<Input = String>> }

pub fn run() -> String {
    let both = Both { good: Box::new(Number(1)), bad: Box::new(Text) };
    format!("{} {}", both.good.marshall(4), both.bad.marshall("no".to_string()))
}
