struct Names {
    all: Vec<Vec<Option<String>>>,
}

impl Names {
    /// Three parameters, each the item of the one before.
    fn new<P, G, N>(patterns: P) -> Result<Names, String>
    where
        P: IntoIterator<Item = G>,
        G: IntoIterator<Item = Option<N>>,
        N: AsRef<str>,
    {
        let mut names = Names { all: vec![] };
        for (at, groups) in patterns.into_iter().enumerate() {
            let mut groups = groups.into_iter().enumerate();
            match groups.next() {
                None => return Err(format!("{at} has no groups")),
                Some((_, Some(_))) => return Err(format!("{at} names its first")),
                Some((_, None)) => {}
            }
            let mut own = vec![None];
            for (group, name) in groups {
                own.push(name.map(|n| format!("{group}{}", n.as_ref())));
            }
            names.all.push(own);
        }
        Ok(names)
    }
}

fn shown(names: Result<Names, String>) {
    match names {
        Ok(names) => println!("{:?}", names.all),
        Err(why) => println!("{why}"),
    }
}

fn main() {
    shown(Names::new([[None::<&str>]]));
    shown(Names::new([[None, Some("a")], [None, None]]));
    shown(Names::new(vec![vec![None, Some("b".to_string())], vec![]]));
    shown(Names::new(vec![vec![Some("c")]]));
}
