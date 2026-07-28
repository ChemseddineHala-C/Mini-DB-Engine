use crate::employee::*;
use ordered_float::OrderedFloat;

// Insert an Employee
pub fn add_employee(
    employees: &mut Vec<Employee>,
    name: String,
    age: u8,
    department: String,
    salary: f64,
) {
    if let Some(_) = employees.iter().find(|x| {
        x.name == name && x.age == age && x.department == department && x.salary == salary
    }) {
        println!("====> Employee already exists");
    } else {
        let new_id: i32 = (employees.len() as i32) + 1;
        let new_employee: Employee = Employee {
            id: new_id,
            name,
            age,
            salary,
            department,
        };
        employees.push(new_employee);
    }
}

// Update an employee's information
pub fn update_employee(
    id: i32,
    updated_employee: (Option<String>, Option<u8>, Option<String>, Option<f64>),
    employees: &mut Vec<Employee>,
) {
    if let Some(index) = find_index_by_id(employees, id) {
        if let Some(employee) = employees.get_mut(index) {
            if let Some(name) = updated_employee.0 {
                employee.name = name;
            };
            if let Some(age) = updated_employee.1 {
                employee.age = age;
            };
            if let Some(department) = updated_employee.2 {
                employee.department = department;
            };
            if let Some(salary) = updated_employee.3 {
                employee.salary = salary;
            }
        }
    } else {
        println!("Employee not found")
    }
}

// Delete an employee
pub fn delete_employee(id: i32, employees: &mut Vec<Employee>) {
    if let Some(index) = find_index_by_id(employees, id) {
        let _ = employees.remove(index);
    } else {
        println!("Employee not found")
    }
}

// List employee with filter (by id, name, department) ... you can add for salary and age
fn list_with_filter(employees: Vec<Employee>, type_search: Search) -> Vec<Employee> {
    match type_search {
        Search::Age(operator, value) => match operator.as_str() {
            "=" => {
                let result = employees
                    .iter()
                    .filter(|x| x.age == value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            ">" => {
                let result = employees
                    .iter()
                    .filter(|x| x.age > value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            "<" => {
                let result = employees
                    .iter()
                    .filter(|x| x.age < value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            ">=" => {
                let result = employees
                    .iter()
                    .filter(|x| x.age >= value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            "<=" => {
                let result = employees
                    .iter()
                    .filter(|x| x.age <= value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            _ => employees,
        },
        Search::Salary(operator, value) => match operator.as_str() {
            "=" => {
                let result = employees
                    .iter()
                    .filter(|x| x.salary == value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            ">" => {
                let result = employees
                    .iter()
                    .filter(|x| x.salary > value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            "<" => {
                let result = employees
                    .iter()
                    .filter(|x| x.salary < value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            ">=" => {
                let result = employees
                    .iter()
                    .filter(|x| x.salary >= value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            "<=" => {
                let result = employees
                    .iter()
                    .filter(|x| x.salary <= value)
                    .cloned()
                    .collect::<Vec<Employee>>();
                result
            }
            _ => employees,
        },
        Search::Id(id) => {
            let result = employees
                .iter()
                .filter(|x| x.id == id)
                .cloned()
                .collect::<Vec<Employee>>();
            result
        }
        Search::Name(name) => {
            let result = employees
                .iter()
                .filter(|x| x.name == name)
                .cloned()
                .collect::<Vec<Employee>>();
            result
        }
        Search::Department(department) => {
            let result = employees
                .iter()
                .filter(|x| x.department == department)
                .cloned()
                .collect::<Vec<Employee>>();
            result
        }
        Search::All => employees,
    }
}

// Filters the employees by the given search criteria
pub fn filters(set_filer: Vec<Search>, employees: Vec<Employee>) -> Vec<Employee> {
    let mut result = employees;
    for element in set_filer {
        result = list_with_filter(result, element);
    }
    result
}

// Prints all employees to the console
pub fn list_all(employees: &Vec<Employee>) {
    print!("");
    println!(" ________________________________________________________________________ ");
    println!(
        "|{:^5}|{:^30}|{:^5}|{:^20}|{:^8}|",
        "ID", "NAME", "AGE", "DEPARTMENT", "SALARY"
    );
    println!("|_____|______________________________|_____|____________________|________|");
    for employee in employees.iter() {
        println!(
            "|{:05}|{:^30}|{:^5}|{:^20}|{:^8}|",
            employee.id,
            employee.name.to_uppercase(),
            employee.age,
            employee.department.to_uppercase(),
            employee.salary
        );
        println!("|_____|______________________________|_____|____________________|________|");
    }
    if employees.is_empty() {
        println!("|     |                              |     |                    |        |");
        println!("|_____|______________________________|_____|____________________|________|");
    }
    println!("");
}

// Sorts the employees by the given sort criteria
pub fn is_sorted(
    mut employees: Vec<Employee>,
    sort_1: SortBy,
    sort_2: SortedType,
) -> Vec<Employee> {
    match sort_1 {
        SortBy::Id => match sort_2 {
            SortedType::Ascending => {
                employees.sort_by_key(|x| x.id);
                employees
            }
            SortedType::Descending => {
                employees.sort_by_key(|x| x.id);
                employees.reverse();
                employees
            }
            SortedType::None => {
                employees.sort_by_key(|x| x.id);
                employees
            }
        },
        SortBy::Name => match sort_2 {
            SortedType::Ascending => {
                employees.sort_by_key(|x| x.name.clone());
                employees
            }
            SortedType::Descending => {
                employees.sort_by_key(|x| x.name.clone());
                employees.reverse();
                employees
            }
            SortedType::None => {
                employees.sort_by_key(|x| x.name.clone());
                employees
            }
        },
        SortBy::Age => match sort_2 {
            SortedType::Ascending => {
                employees.sort_by_key(|x| x.age);
                employees
            }
            SortedType::Descending => {
                employees.sort_by_key(|x| x.age);
                employees.reverse();
                employees
            }
            SortedType::None => {
                employees.sort_by_key(|x| x.age);
                employees
            }
        },
        SortBy::Department => match sort_2 {
            SortedType::Ascending => {
                employees.sort_by_key(|x| x.department.clone());
                employees
            }
            SortedType::Descending => {
                employees.sort_by_key(|x| x.department.clone());
                employees.reverse();
                employees
            }
            SortedType::None => {
                employees.sort_by_key(|x| x.department.clone());
                employees
            }
        },
        SortBy::Salary => match sort_2 {
            SortedType::Ascending => {
                employees.sort_by_key(|x| OrderedFloat(x.salary));
                employees
            }
            SortedType::Descending => {
                employees.sort_by_key(|x| OrderedFloat(x.salary));
                employees.reverse();
                employees
            }
            SortedType::None => {
                employees.sort_by_key(|x| OrderedFloat(x.salary));
                employees
            }
        },
        SortBy::None => employees,
    }
}

// find index by id
fn find_index_by_id(employees: &Vec<Employee>, target: i32) -> Option<usize> {
    employees.iter().position(|x| x.id == target)
}
