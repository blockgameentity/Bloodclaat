// Names given to `&mut` parameters only so that rustc warns of nothing, as the hooks of the AWS SDK do.
#[derive(Debug, Clone)]
struct Bag {
    items: Vec<u32>,
}

struct Context<'a> {
    seen: &'a mut u32,
}

trait Hook {
    fn before(&self, context: &mut Bag, components: &Bag, cfg: &mut Bag) -> Result<(), String> {
        let (_ctx, _rc, _cfg) = (context, components, cfg);
        Ok(())
    }
    fn after(&self, context: &Context<'_>, cfg: &mut Bag) -> Result<(), String> {
        let (_ctx, _cfg) = (context, cfg);
        Ok(())
    }
}

struct Quiet;

impl Hook for Quiet {}

struct Counts;

impl Hook for Counts {
    fn before(&self, context: &mut Bag, components: &Bag, cfg: &mut Bag) -> Result<(), String> {
        let (ctx, _rc, to) = (context, components, cfg);
        to.items.push(ctx.items.len() as u32);
        ctx.items.push(7);
        Ok(())
    }
}

fn one_read(a: &mut Bag, b: &mut Bag) -> usize {
    let (_a, b) = (a, b);
    b.items.push(1);
    b.items.len()
}

fn single(a: &mut Bag) {
    let _unused = a;
}

struct Ends(&'static str);

impl Drop for Ends {
    fn drop(&mut self) {
        println!("ends {}", self.0);
    }
}

// What is owned still ends where the block does.
fn owned(a: Ends, b: &mut Bag) {
    let (_a, _b) = (a, b);
    println!("inside");
}

fn main() {
    let mut a = Bag { items: vec![1] };
    let mut b = Bag { items: vec![2, 3] };
    let c = Bag { items: vec![] };
    let mut n = 4;
    let context = Context { seen: &mut n };
    println!("{:?}", Quiet.before(&mut a, &c, &mut b));
    println!("{:?}", Quiet.after(&context, &mut b));
    *context.seen += 1;
    println!("{:?}", Counts.before(&mut a, &c, &mut b));
    println!("{}", one_read(&mut a, &mut b));
    single(&mut a);
    owned(Ends("a"), &mut b);
    println!("{a:?} {b:?} {n}");
}
