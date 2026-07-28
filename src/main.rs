use crate::{
    // cruds::{add_employee, delete_employee, is_sorted, list_with_filter, update_employee},
    db_query::execute_command,
    // employee::Search,
    // statistic::{average_salary, count_employees, highest_lowest},
    storage::{load_db, save_db},
};
mod cruds;
mod db_query;
mod employee;
mod parsing;
mod statistic;
mod storage;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut employees = load_db()?;
    let command = "list employees ,,,<=|20,";
    execute_command(command, &mut employees);
    let _ = save_db(employees);

    Ok(())
}
