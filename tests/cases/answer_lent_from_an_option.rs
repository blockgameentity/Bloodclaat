// `Option<Result<O, E>>` whose value is lent as `Option<Result<&O, &E>>`, as aws-smithy-runtime-api's
// InterceptorContext.output_or_error does with `Result::as_ref` as a function value.
#[derive(Debug)]
pub struct Failed(String);

impl Drop for Failed {
    fn drop(&mut self) {
        println!("{} goes", self.0);
    }
}

#[derive(Debug)]
pub struct Context<O, E> {
    output_or_error: Option<Result<O, E>>,
    tries: u32,
}

impl<O, E> Context<O, E> {
    pub fn output_or_error(&self) -> Option<Result<&O, &E>> {
        self.output_or_error.as_ref().map(Result::as_ref)
    }
    pub fn is_failed(&self) -> bool {
        self.output_or_error.as_ref().map(|r| r.is_err()).unwrap_or_default()
    }
}

fn show(c: &Context<Vec<String>, Failed>) {
    match c.output_or_error() {
        Some(Ok(list)) => println!("{} of {:?}", list.len(), list),
        Some(Err(e)) => println!("{} {:?}", e.0, e),
        None => println!("nothing after {}", c.tries),
    }
    println!("{}", c.is_failed());
}

fn main() {
    let mut c = Context { output_or_error: None, tries: 2 };
    show(&c);
    c.output_or_error = Some(Ok(vec!["a".to_string()]));
    show(&c);
    c.output_or_error = Some(Err(Failed("late".to_string())));
    show(&c);
    if let Some(Err(e)) = c.output_or_error() {
        println!("{}", e.0.len());
    }
    c.output_or_error = Some(Ok(vec![]));
    show(&c);
}
