use crate::cruds::*;
use crate::employee::*;
use crate::parsing::*;
use crate::statistic::*;

pub fn execute_command(command: &str, employees: &mut Vec<Employee>) {
    let mut employees_tmp = employees.clone();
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
            let mut tmp = is_sorted(employees_tmp, sort_by, sorted_type);
            tmp = filters(search, tmp);
            list_all(&tmp);
        }
        Command::Count => println!(
            "====> The count of employees: {}",
            count_employees(employees)
        ),
        Command::Average => println!("====> Salary's average: {:.2}", average_salary(employees)),
        Command::HighestLowestSalary => {
            if let result = highest_lowest(&mut employees_tmp) {
                if let (Some(l), Some(h)) = result {
                    println!("====> The highest salary : {}", h);
                    println!("====> The lowest salary  : {}", l);
                }
            }
        }
        Command::None => println!("Command not found ..."),
    }
}
