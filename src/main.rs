use crate::{
    cruds::{add_employee, delete_employee, is_sorted, list_with_filter, update_employee},
    dbQuery::execute_command,
    employee::Search,
    statistic::{average_salary, count_employees, highest_lowest},
    storage::load_db,
};
mod cruds;
mod dbQuery;
mod employee;
mod parsing;
mod statistic;
mod storage;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut employees = load_db()?;
    // add_employee(
    //     &mut employees,
    //     String::from("MED"),
    //     33,
    //     String::from("ISI"),
    //     2500.0,
    // );
    // add_employee(
    //     &mut employees,
    //     String::from("Hamza"),
    //     21,
    //     String::from("ST"),
    //     2550.0,
    // );
    // update_employee(
    //     3,
    //     (
    //         Some(String::from("ISRA")),
    //         Some(8),
    //         Some(String::from("MEDCINE")),
    //         Some(5000.0),
    //     ),
    //     &mut employees,
    // );
    // let mut tmp = is_sorted(
    //     employees,
    //     employee::SortBy::Age,
    //     employee::SortedType::Descending,
    // );
    // list_with_filter(&tmp, Search::None);
    // println!("count: {}", count_employees(&tmp));
    // println!("Average: {}", average_salary(&tmp));
    // let (highest, lowest) = highest_lowest(&mut tmp);
    // if let Some(h) = highest {
    //     println!("{}", h);
    // } else {
    //     println!("Error");
    // }
    // if let Some(h) = lowest {
    //     println!("{}", h);
    // } else {
    //     println!("Error");
    // }
    let command = "list employees ,, name des";
    execute_command(command, &mut employees);

    Ok(())
}
