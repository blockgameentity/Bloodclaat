//! A `RefCell` that a struct owns: a clone has its own contents, a borrow changes what the struct
//! holds through `&self`, and the struct is moved into a function, a list and another struct.
use std::cell::RefCell;

#[derive(Clone)]
struct Book {
    title: String,
    lines: RefCell<Vec<String>>,
    seen: RefCell<u32>,
}

#[derive(Debug)]
struct Card {
    faces: RefCell<Vec<u32>>,
}

#[derive(Clone, Debug)]
struct Deck {
    top: Inner,
    drawn: RefCell<u32>,
}

#[derive(Clone, Debug)]
struct Inner {
    cards: RefCell<Vec<u32>>,
}

fn copied<T: Clone>(value: &T) -> T {
    value.clone()
}

struct Shelf {
    front: Book,
    back: RefCell<Vec<Book>>,
}

impl Book {
    fn new(title: &str) -> Book {
        Book { title: title.to_string(), lines: RefCell::new(Vec::new()), seen: RefCell::new(0) }
    }

    fn write(&self, line: &str) {
        self.lines.borrow_mut().push(line.to_string());
        *self.seen.borrow_mut() += 1;
    }

    fn read(&self) -> String {
        format!("{} {:?} {}", self.title, self.lines.borrow(), self.seen.borrow())
    }
}

fn taken(book: Book) -> Book {
    book.write("in a function");
    book
}

pub fn run() -> String {
    let mut out = String::new();
    let first = Book::new("a");
    first.write("one");
    let second = first.clone();
    second.write("two");
    first.write("three");
    out += &format!("{}\n{}\n", first.read(), second.read());

    let shelf = Shelf { front: taken(second), back: RefCell::new(vec![first]) };
    shelf.back.borrow_mut().push(Book::new("b"));
    shelf.front.write("on the shelf");
    for book in shelf.back.borrow().iter() {
        book.write("listed");
    }
    out += &format!("{}\n", shelf.front.read());
    for book in shelf.back.borrow().iter() {
        out += &format!("{}\n", book.read());
    }

    let books: Vec<Book> = vec![shelf.front.clone(), Book::new("c")];
    books[0].write("copy");
    out += &format!("{}\n{}\n{}\n", books[0].read(), books[1].read(), shelf.front.read());

    // Many, so that a slot that is not freed would show.
    let mut total = 0;
    for i in 0..5000 {
        let book = Book::new("d");
        book.write("x");
        let other = book.clone();
        other.write("y");
        total += other.lines.borrow().len() + book.lines.borrow().len() + i % 2;
    }
    out += &format!("{total}\n");

    let deck = Deck { top: Inner { cards: RefCell::new(vec![1, 2]) }, drawn: RefCell::new(0) };
    let spare = copied(&deck);
    deck.top.cards.borrow_mut().push(3);
    *deck.drawn.borrow_mut() += 1;
    spare.top.cards.borrow_mut().push(4);
    out += &format!("{:?}\n{:?}\n", deck, spare);
    out += &format!("{spare:#?}\n");
    {
        let held = deck.drawn.borrow_mut();
        out += &format!("{deck:?} {}\n", *held);
    }
    let decks = vec![spare.clone(), deck];
    out += &format!("{decks:?}\n");

    let mut card = Card { faces: RefCell::new(vec![7]) };
    card.faces.get_mut().push(8);
    out += &format!("{card:?}\n");
    let faces = card.faces.into_inner();
    out += &format!("{faces:?}\n");
    out
}
