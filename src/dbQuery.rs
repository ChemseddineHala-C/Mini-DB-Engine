use crate::cruds::*;
use crate::employee;
use crate::employee::*;
use crate::parsing::*;

pub fn execute_command(command: &str, employees: &mut Vec<Employee>) {
    let employees_tmp = employees.clone();
    let command_tmp: Vec<&str> = command.trim().split(" ").collect();
    match fetch_command(command_tmp) {
        Command::Insert(name, age, department, salary) => {
            add_employee(employees, name, age, department, salary)
        }
        Command::Update(id, name, age, department, salary) => {
            update_employee(id, (name, age, department, salary), employees)
        }
        Command::Delete(index) => delete_employee(index, employees),
        Command::List(search, sort_by, sorted_type) => {
            let tmp = is_sorted(employees_tmp, sort_by, sorted_type);
            list_with_filter(&tmp, search);
        }
        Command::None => println!("Command not found ..."),
    }
}
