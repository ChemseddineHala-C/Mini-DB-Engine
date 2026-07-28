use crate::{
    db_query::execute_command,
    storage::{load_db, save_db},
};
use std::io;

pub fn interface_pro() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    println!(
        "###############################################################################################"
    );
    println!(
        "#                                                                                             #"
    );
    println!(
        "#      MINI-DB-ENGINE                                             CREATE BY: Chemseddine      #"
    );
    println!(
        "#                                                                                             #"
    );
    println!(
        "###############################################################################################"
    );
    let exit = loop {
        println!(">");
        input.clear();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line ..");
        println!(">");

        if input.trim().to_lowercase() == "exit" {
            break "Thanks for trying my Program";
        } else {
            let mut employees = load_db()?;
            execute_command(input.trim().to_lowercase().as_str(), &mut employees);
            let _ = save_db(employees);
        }
    };
    println!("{}", exit);
    println!(
        "###############################################################################################"
    );
    Ok(())
}
