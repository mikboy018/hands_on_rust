use std::io::stdin;

#[derive(Debug)]
struct Visitor {
    name: String,
    //greeting: String,
    action: VisitorAction,
    age: i8
}

#[derive(Debug)]
enum VisitorAction {
    Accept,
    AcceptWithNote { note: String },
    Refuse,
    Probation,
}

impl Visitor {
    fn new(name: &str, action: VisitorAction, age: i8)-> Self{
    //fn new(name: &str, greeting: &str)->Self {
        /*Self { 
            name: name.to_lowercase(),
            greeting: greeting.to_lowercase(),
        }*/
        Self {
            name: name.to_lowercase(),
            action,
            age
        }
    }
    /*fn greet_visitor(&self) {
        println!("{}",self.greeting);
    }*/
    fn greet_visitor(&self){
        match &self.action {
            VisitorAction::Accept => println!("Welcome to the 🌳🏠, {}",self.name),
            VisitorAction::AcceptWithNote { note } => {
                println!("Welcome to the 🌳🏠, {}",self.name);
                println!("{}",note);
                if self.age < 21 {
                    println!("No 🍻 for {}",self.name);
                }
            },
            VisitorAction::Probation => println!("{} is now a probabtionary member",self.name),
            VisitorAction::Refuse => println!("{} is not allowed, here.",self.name),
        }
    }
}



fn what_is_your_name()->String {
    let mut your_name = String::new();
    stdin()
    .read_line(&mut your_name)
    .expect("Failed to read line 😣");
    your_name
    .trim()
    .to_lowercase()
}

fn main() {
    // Note "= []" makes an array (fixed-size), "= vec![]" makes a vector (variable-size) (make sure to use 'mut')
    let mut visitor_list = vec![
        /*Visitor::new("mike","🍻 Hello Mike 🍻"),
        Visitor::new("bert","⚡ Hello Bert ⚡"),
        Visitor::new("fred","🔥 Hello Fred 🔥"),*/
        Visitor::new("mike", VisitorAction::Accept, 39),
        Visitor::new("bert", VisitorAction::AcceptWithNote{
            note: String::from("give this guy a 🌮")
        }, 18),
        Visitor::new("fred", VisitorAction::Refuse, 30),
    ];
    //visitor_list.push(Visitor::new("bob","🍩🌮 Bob is here 🍩🌮"));
    loop{
        println!("Hello, what is your name?");
        let n = what_is_your_name();
        //let mut allowed_in = false;
        //let visitor_list = ["mike","bert","fred"];

        /*for visitor in visitor_list{
            if visitor == &n {
                allowed_in = true;
            }
        }*/

        // assign result of iterator function chain to `allowed_in`
        let allowed_in = visitor_list
            .iter()
            .find(|visitor| visitor.name == n); // runs a closure, if closure returns tree, find returns matching value
        

        /*if allowed_in {
            // Note below that {:?} would return debug info, showing '\n' if we hadn't 'Popped'/'Trimmed'
            // {#:?} pretty-prints, if using derive(Debug)
            println!("Welcome, {} to 🌳🏠",n);
        } else {
            println!("Go away {}, you aren't on the list.",n);
        }*/
        // Find returned an 'option', which is an enumeration of Some(type) or None
        match allowed_in {
            Some(visitor) => visitor.greet_visitor(),
            None => {//println!("You aren't on the list, {}",n),
                if n.is_empty() {
                    println!("Nothing entered, exiting.");
                    println!("Final list of visitors:");
                    println!("{:#?}",visitor_list);
                    break;
                } else {
                    println!("{} is not on the list.",n);
                    //visitor_list.push(Visitor::new(&n,"🍹 newcomer 🍹"));
                    visitor_list.push(Visitor::new(&n, VisitorAction::Probation, 0));
                }
            }
        }
    }
}
