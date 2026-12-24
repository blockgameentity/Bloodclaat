struct Post { id: u64, state: u64, files: Vec<String> }
struct Source { name: String, posts: Vec<Post> }
struct App { active: Vec<Source>, log: Vec<String> }

fn group<'a>(app: &'a mut App, name: &str, id: u64) -> &'a mut Post {
    let source = app
        .active
        .iter()
        .rposition(|s| s.name == name)
        .unwrap_or_else(|| {
            app.active.push(Source { name: name.to_owned(), posts: Vec::new() });
            app.active.len() - 1
        });
    let posts = &mut app.active[source].posts;
    let post = posts.iter().rposition(|p| p.id == id).unwrap_or_else(|| {
        posts.push(Post { id, state: 0, files: Vec::new() });
        posts.len() - 1
    });
    &mut app.active[source].posts[post]
}

fn settle(post: &mut Post) {
    for file in post.files.iter_mut() {
        file.push('!');
    }
}

fn started(app: &mut App, name: &str, id: u64) {
    let p = group(app, name, id);
    p.state = 1;
    p.files.push(format!("{name}-{id}"));
}

fn finished(app: &mut App, name: &str, id: u64) {
    let p = group(app, name, id);
    p.state += 10;
    settle(p);
    app.log.push(format!("done {name} {id}"));
}

fn main() {
    let mut app = App { active: Vec::new(), log: Vec::new() };
    started(&mut app, "a", 1);
    started(&mut app, "b", 1);
    started(&mut app, "a", 2);
    started(&mut app, "a", 1);
    finished(&mut app, "a", 1);
    finished(&mut app, "c", 9);
    for s in &app.active {
        for p in &s.posts {
            println!("{} {} {} {:?}", s.name, p.id, p.state, p.files);
        }
    }
    println!("{:?}", app.log);
}
